# Architecture

Status: Chapters 1–8 and the Phase 09 identifier-aware hybrid retrieval, Phase 10 configurable document directory, Phase 11 heading-aware chunking/evaluation, Phase 12 persistent directory indexes/startup optimization, Phase 13 contextual passage enrichment/tail balancing and Phase 14 incremental document indexing/computational reuse implementations are complete; broader evaluation remains planned.

For a conceptual introduction to how the neural component, deterministic retrieval and the surrounding application fit together, start with [Paper 00 — AI Where It Matters](whitepapers/00-ai-where-it-matters.md). It is a retrospective introduction written after Phase 14; it does not replace the architecture contract below.

Companion references: [configuration](CONFIGURATION.md), [API](API.md), [run-and-test](RUN-AND-TEST.md), [learning-path matrix](LEARNING-PATH-MATRIX.md) and the [Phase 14C reconciliation report](TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md). This is the current implementation contract; the historical Phase guides remain evidence records.

## Components
```mermaid
flowchart TD
  HF[Hugging Face Hub] --> ModelCache[(Local Hugging Face model artifact cache)]
  ModelCache --> Candle[Rust Candle inference]
  ModelCache -. tokenizer .-> Chunker
  Synthetic[Synthetic JSON dataset] --> Loader[Document source loader]
  Directory[Configured .md/.txt directory] --> Loader
  Loader --> Corpus[Active document collection]
  Corpus --> Chunker[Fixed-token or heading-aware chunker]
  Chunker --> Transform[Optional tail balancing<br/>and per-channel heading context]
  Transform --> Candle
  Transform --> BM25[Native Rust BM25]
  Transform --> Identifiers[Source-only identifier map]
  Candle -. persist .-> DirIndexCache[(Validated directory index cache)]
  BM25 -. persist .-> DirIndexCache
  DirIndexCache -. validated load .-> Vectors
  DirIndexCache -. validated load .-> BM25
  DirIndexCache -. validated load .-> Identifiers
  Candle --> Vectors[In-memory vectors]
  Vectors --> API[Axum API]
  BM25 --> API
  Vectors --> Hybrid[Hybrid RRF + identifier constraint]
  BM25 --> Hybrid
  Identifiers --> Hybrid
  Hybrid --> API
  API --> Proxy[Next.js same-origin proxy]
  Proxy --> UI[Next.js UI]
  Python[Python sentence-transformers] --> Fixtures[Reference fixtures]
  Fixtures --> Tests[Rust parity tests]
```

## Pipelines and lifecycles

**Neural inference boundary.** Input text → tokenizer (token IDs + attention mask) → Candle transformer forward pass → token states → mean pooling → L2 normalization → 384-dimensional vector. Only the transformer forward pass executes learned weights. Tokenization, masking, pooling and normalization are deterministic. The same pinned model serves document and query calls; see [Paper 00](whitepapers/00-ai-where-it-matters.md) and [Chapter 03](../tutorial/03-rust-candle-inference.md).

**Document preparation.** Source discovery and normalization → inclusion/exclusion → source fingerprint → fixed/heading-aware passage construction → optional tail balancing and per-channel context → semantic and BM25 inputs → document embeddings → BM25 index → validated persistent generation. Source text and provenance are retained.

**Semantic retrieval.** Query text → query embedding → cosine comparison against stored passage vectors → top-k semantic passages. The comparison does not execute the model again.

**BM25 retrieval.** Query text → lexical tokenization → BM25 over the same passage collection → top-k lexical passages. The lexical index is rebuilt from the collection when the source changes.

**Hybrid retrieval.** Semantic ranks and BM25 ranks → reciprocal rank fusion (`k = 60`) → exact identifier constraint over the source-only map → ranked hybrid passages. Exact identifier state remains visible even when semantic results remain.

**Persistent publication.** Source identity + compatibility → cache lookup → validation (pointer, manifest, checksums, formats, passages, provenance, embeddings, BM25) → candidate generation → integrity validation → live source reread → atomic current-pointer replacement. A failed replacement leaves the previous valid generation active. A build lock and temporary cleanup prevent concurrent construction.

**Incremental lifecycle.**

```mermaid
flowchart TD
  A[Current source] --> B[Fingerprints and schema-3 catalog]
  B --> C[Deterministic change plan]
  C --> D[Reuse unchanged passages and compatible embeddings]
  C --> E[Regenerate changed or added documents]
  C --> F[Remove deleted documents]
  D --> G[Current passage collection]
  E --> G
  G --> H[Reconstruct complete BM25]
  H --> I[Validate candidate]
  I --> J[Re-read live source snapshot]
  J -->|pass| K[Publish atomic current pointer]
  J -->|fail| L[Reject candidate; preserve previous valid pointer]
```

The exact visual comparison is in [Figure 00-5](whitepapers/charts/fig-00-5-reuse-and-incremental.svg). The source-only identifier map and the eligibility rules are unchanged; contextual identifiers are not exact matches. The current schema is 3; schema-2 indexes load but are not incremental reuse candidates.

**Two caches, two lifecycles.** The Hugging Face model artifact cache contains model configuration, tokenizer files and weights required to load the local neural network; hf-hub reads it and Candle never reads the directory index cache. The validated directory index cache contains document catalogs, passages, embeddings, lexical indexes, provenance and compatibility metadata for the active source. The source loader, chunker and persistence lifecycle write and validate it; loading it populates in-memory vectors, BM25 and the source-only identifier map. The two caches can be removed and versioned independently. A model cache miss affects inference availability; a directory cache miss affects only validated reuse of a prepared collection.

**API and frontend.** The browser talks to the Next.js same-origin proxy, which calls the Axum API. The documented Next.js scripts bind the local server to `127.0.0.1`; the backend defaults to `127.0.0.1:8080`. The application is unauthenticated. Loopback binding is the intended local boundary, not authentication, and a loopback backend alone does not protect an externally accessible frontend proxy. Directory sources may contain sensitive documents; persisted indexes contain source text and embeddings. The [API reference](API.md) lists health, info, search, comparison and document endpoints. The frontend separates the current index lifecycle from the last persisted operation and preserves source/context inspection.

## Design
Use hf-hub for pinned downloads, tokenizers for model input, Candle for CPU inference, and safetensors weights. Read the model card and configuration before selecting pooling, truncation and normalization. Load once at startup; perform blocking inference outside async executor threads. Keep the corpus and indexes immutable during a benchmark. Python is a development reference only, not a runtime dependency. Ollama is not required.

Semantic and BM25 stay independent and unchanged. Hybrid is a separate strategy: it uses the full semantic and BM25 rankings, combines their ranks with reciprocal rank fusion (`k=60`), and treats recognized identifiers as a hard eligibility constraint. The identifier map is built in memory at startup from document IDs, titles and passage text; it is not another persisted index. Identifier-only queries either find exact matches or report that the reference is absent. Mixed queries keep the identifier constraint while ranking eligible passages. The detailed design and measured results are in [Phase 09](09-identifier-aware-hybrid-retrieval.md).

`DOCUMENT_SOURCE` selects the active collection for a process. `synthetic` is the default and preserves the existing JSON corpus and persisted index files. `directory` loads `.md` and `.txt` files read-only from `DOCUMENT_ROOT`; it ignores the synthetic dataset and persisted semantic/BM25 index paths. Its first `auto` startup builds and persists a validated generation; a later process can load a compatible generation. `DATASET_NAME` names a directory collection, falling back to the root directory name. `DOCUMENT_EXCLUDE` adds comma-separated exclusion patterns. Hidden path components and symbolic links are skipped. Any invalid directory configuration fails startup without falling back to the synthetic collection. Only one collection is active per process, so indexes and results from different sources cannot be mixed. The detailed behavior and acceptance results are in [Phase 10](10-configurable-document-directory.md).

Directory chunking is selected with `DOCUMENT_CHUNK_STRATEGY` (`fixed` or `heading`; the Phase 11 directory default is `heading`), `DOCUMENT_CHUNK_TOKENS` (default 128) and `DOCUMENT_CHUNK_OVERLAP` (default 0). The synthetic dataset ignores these variables and keeps its original 128-token/16-overlap index. Fixed-token 128/0 is the Phase 10 baseline. Heading-aware chunking parses Markdown block structure with `pulldown-cmark`, starts new sections at headings, preserves parent heading paths and keeps paragraphs, lists, tables and fenced code blocks together where they fit. Oversized sections fall back to deterministic line and token boundaries without silent truncation. Heading-aware overlap is applied only within a split section, preserving section identity and avoiding cross-section identifier contamination. The model input window is 256 tokens including two special tokens, so 254 is the largest supported content budget. The detailed design, configuration, results and recommendation are in [Phase 11](11-heading-aware-chunking.md).

Directory persistence is selected with `DIRECTORY_INDEX_DIR` (default `<backend>/indexes/directory`) and `DIRECTORY_INDEX_MODE` (`auto`, `rebuild`, `incremental` or `cache-only`). Each cache entry is identified by the SHA-256 of a compatibility object that includes the source fingerprint, model and tokenizer identity, semantic format, chunking configuration and algorithm version, BM25 configuration and bundle schema. Runtime settings such as port, concurrency, cache path and startup mode are excluded. A source fingerprint is a SHA-256 over the dataset name, inclusion rules, normalization, sorted documents, paths, content digests and sizes; the source root itself is excluded. A valid cache is loaded only after the pointer, manifest digest, file checksums, formats, document and passage references, passage provenance, embeddings and BM25 statistics validate. The cache stores documents, passages and BM25 as JSON and embeddings as a versioned little-endian binary; an immutable generation is published by replacing a small current pointer, and the previous valid generation remains active if a replacement fails. A build lock and temporary-directory cleanup prevent concurrent construction. The Phase 12 implementation keys one complete bundle by the full compatibility identity. Phase 14 adds document-level incremental reuse of unchanged compatible passages and embeddings while always reconstructing BM25 from the current passage collection; partial semantic-only or BM25-only reuse is still not implemented. The format, validation, lifecycle and benchmark are in [Phase 12](12-persistent-directory-indexes-and-performance.md).

Heading-aware chunking was optimized without changing its output. Section token offsets, a guarded fast window-fit path, bounded tokenization for oversized pieces and cached final window counts reduce repeated tokenizer work. The production path is unprofiled; a profile is used only by the benchmark. Output parity is checked against the Phase 11 snapshot and the private digest. The semantic, BM25 and hybrid ranking algorithms are unchanged.

Phase 13 keeps the embedding, BM25 and hybrid ranking algorithms unchanged but
allows optional deterministic retrieval inputs. Tail balancing can move the
boundary between the final two spans of one heading section when the final span
is below a configurable minimum; it never merges sections or truncates source
text. Semantic and BM25 context are computed independently from the document
title and heading path, with a prefix budget and a complete-input check using
the real tokenizer. The original passage stays `Passage.text`; the full
semantic and BM25 inputs and context diagnostics are separate metadata. The
identifier map continues to use only the document ID, title and original
passage text. Both transforms default to disabled. Schema/semantic format 2
and the tail/context fields in `IndexCompatibility` force a different cache
entry when those settings change. The design, measurements, costs and
limitations are in [Phase 13](13-contextual-passage-enrichment.md).

Phase 14 adds document-level incremental indexing behind the explicit
`DIRECTORY_INDEX_MODE=incremental` mode and a read-only `index plan` command.
Schema-3 entries add a SHA-256 document catalog and a persisted build-operation
record. The planner classifies unchanged, added, modified, deleted, renamed and
ambiguous documents, reuses unchanged compatible passages and embeddings,
regenerates changed documents, reconstructs complete BM25, validates the
candidate and rereads the source snapshot before publication. Schema-2 indexes
remain readable but cannot be incremental reuse candidates. The synthetic
demonstration, retrieval algorithms and Phase 12/13 defaults remain unchanged.
Implementation, validation, limitations and measured results are in
[Phase 14](14-incremental-document-indexing.md).

## Data contracts
Corpus records: stable id, title, text and optional source metadata. Directory documents add filename, normalized relative path, extension, byte size and content hash. Directory passages add optional section context: relative path, section heading, parent heading path, one-based source line range, content token count and chunking strategy. Phase 13 adds optional `semantic_input`, `bm25_input`, context diagnostics and a tail-balanced flag while keeping the original passage text. Schema 3 adds a `document_catalog.json` with per-document identity, path, title, fingerprint and passage count, plus manifest `build_operation` metadata; it does not duplicate source text or vectors. Query records: id, text, relevant document ids, section-level labels, category and identifier expectations; the supplemental collection also has optional procedural required spans. Results include document id, rank, raw score, elapsed time, retrieval method and, for directory documents, relative source path plus optional passage context. Hybrid results add the RRF score, component ranks and exact-identifier information; the ranking scores of different methods are not directly comparable. `/api/info` reports the active collection name, source type, supported file types, readiness, model, chunking configuration, index-build duration where available, the active tail/context configuration, context statistics and an `index_lifecycle` record with schema version, initialization mode, cache-probe compatibility, validation, identity, build timestamp, initialization time and disk footprint, plus `last_index_operation` metadata for the persisted build (which is distinct from current runtime state). Absolute filesystem paths are not returned by the API. Benchmark output records model revision, corpus hash, parameters, environment and metrics. BM25 and cosine scores are not directly comparable.

## API
- GET /api/health — readiness
- GET /api/info — model, collection, source type, readiness, tail/context configuration, context statistics, index lifecycle metadata and last build operation
- POST /api/search/semantic, /api/search/bm25, /api/search/compare — ranked results
- POST /api/search/hybrid — RRF retrieval with exact identifier constraints
- POST /api/search/compare-all — semantic, BM25 and hybrid results
- GET /api/documents and /api/documents/{id} — source documents of the active collection

Offline benchmark examples exist at `backend/examples/benchmark_hybrid.rs`, `backend/examples/evaluate_chunking.rs`, `backend/examples/evaluate_persistence.rs`, `backend/examples/evaluate_contextual_enrichment.rs` and `backend/examples/evaluate_incremental_indexing.rs`; a benchmark HTTP endpoint remains planned. The persistence demonstration is `backend/examples/persistence_demo.rs`; the Phase 14 educational example is `backend/examples/simple_incremental_index.rs`. The small labeled chunking and persistence collections live under `datasets/chunking/`; the separate Phase 13 supplemental collection lives under `datasets/contextual-enrichment/`; the Phase 14 incremental dataset lives under `datasets/incremental-indexing/`. Each has its own README and query judgments. The directory CLI is `semanticbench [serve|index plan|index inspect|index rebuild|index remove]`; the plan and cache commands do not require a running server.

Validate input length and k; return clear errors. Use same-origin proxy for the UI where practical. The default public demo uses the bundled synthetic data. Directory mode is an explicitly configured local source; the browser cannot choose directories or browse arbitrary files, and API responses expose only normalized relative source paths. No secrets in source.

## Repository boundaries
`backend/`, `frontend/`, `reference-python/`, `datasets/`, `benchmarks/`, `docs/`, `tutorial/` are siblings; the existing Next.js app is in `frontend/semanticbench-ui/`. Keep engineering decisions in docs and reader-facing explanations in tutorial. Use Docker only after local execution is verified.
