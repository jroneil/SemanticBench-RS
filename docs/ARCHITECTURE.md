# Architecture

Status: Chapters 1–8 and the Phase 09 identifier-aware hybrid retrieval, Phase 10 configurable document directory and Phase 11 heading-aware chunking/evaluation implementation are complete; broader evaluation remains planned.

## Components
```mermaid
flowchart TD
  HF[Hugging Face Hub] --> Cache[Local model cache]
  Cache --> Candle[Rust Candle inference]
  Synthetic[Synthetic JSON dataset] --> Loader[Document source loader]
  Directory[Configured .md/.txt directory] --> Loader
  Loader --> Corpus[Active document collection]
  Corpus --> Chunker[Fixed-token or heading-aware chunker]
  Chunker --> Candle
  Chunker --> BM25[Native Rust BM25]
  Chunker --> Identifiers[Identifier map]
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

## Design
Use hf-hub for pinned downloads, tokenizers for model input, Candle for CPU inference, and safetensors weights. Read the model card and configuration before selecting pooling, truncation and normalization. Load once at startup; perform blocking inference outside async executor threads. Keep the corpus and indexes immutable during a benchmark. Python is a development reference only, not a runtime dependency. Ollama is not required.

Semantic and BM25 stay independent and unchanged. Hybrid is a separate strategy: it uses the full semantic and BM25 rankings, combines their ranks with reciprocal rank fusion (`k=60`), and treats recognized identifiers as a hard eligibility constraint. The identifier map is built in memory at startup from document IDs, titles and passage text; it is not another persisted index. Identifier-only queries either find exact matches or report that the reference is absent. Mixed queries keep the identifier constraint while ranking eligible passages. The detailed design and measured results are in [Phase 09](09-identifier-aware-hybrid-retrieval.md).

`DOCUMENT_SOURCE` selects the active collection for a process. `synthetic` is the default and preserves the existing JSON corpus and persisted index files. `directory` loads `.md` and `.txt` files read-only from `DOCUMENT_ROOT`; it ignores the synthetic dataset and persisted semantic/BM25 index paths and rebuilds all three indexes in memory at startup. `DATASET_NAME` names a directory collection, falling back to the root directory name. `DOCUMENT_EXCLUDE` adds comma-separated exclusion patterns. Hidden path components and symbolic links are skipped. Any invalid directory configuration fails startup without falling back to the synthetic collection. Only one collection is active per process, so indexes and results from different sources cannot be mixed. The detailed behavior and acceptance results are in [Phase 10](10-configurable-document-directory.md).

Directory chunking is selected with `DOCUMENT_CHUNK_STRATEGY` (`fixed` or `heading`; the Phase 11 directory default is `heading`), `DOCUMENT_CHUNK_TOKENS` (default 128) and `DOCUMENT_CHUNK_OVERLAP` (default 0). The synthetic dataset ignores these variables and keeps its original 128-token/16-overlap index. Fixed-token 128/0 is the Phase 10 baseline. Heading-aware chunking parses Markdown block structure with `pulldown-cmark`, starts new sections at headings, preserves parent heading paths and keeps paragraphs, lists, tables and fenced code blocks together where they fit. Oversized sections fall back to deterministic line and token boundaries without silent truncation. Heading-aware overlap is applied only within a split section, preserving section identity and avoiding cross-section identifier contamination. The model input window is 256 tokens including two special tokens, so 254 is the largest supported content budget. The detailed design, configuration, results and recommendation are in [Phase 11](11-heading-aware-chunking.md).

## Data contracts
Corpus records: stable id, title, text and optional source metadata. Directory documents add filename, normalized relative path, extension, byte size and content hash. Directory passages add optional section context: relative path, section heading, parent heading path, one-based source line range, content token count and chunking strategy. Query records: id, text, relevant document ids, section-level labels, category and identifier expectations. Results include document id, rank, raw score, elapsed time, retrieval method and, for directory documents, relative source path plus optional passage context. Hybrid results add the RRF score, component ranks and exact-identifier information; the ranking scores of different methods are not directly comparable. `/api/info` reports the active collection name, source type, supported file types, readiness, model, chunking configuration and index-build duration where available. Absolute filesystem paths are not returned by the API. Benchmark output records model revision, corpus hash, parameters, environment and metrics. BM25 and cosine scores are not directly comparable.

## API
- GET /api/health — readiness
- GET /api/info — model, collection, source type, readiness and index metadata
- POST /api/search/semantic, /api/search/bm25, /api/search/compare — ranked results
- POST /api/search/hybrid — RRF retrieval with exact identifier constraints
- POST /api/search/compare-all — semantic, BM25 and hybrid results
- GET /api/documents and /api/documents/{id} — source documents of the active collection

Offline benchmark examples exist at `backend/examples/benchmark_hybrid.rs` and `backend/examples/evaluate_chunking.rs`; a benchmark HTTP endpoint remains planned. The small labeled chunking collection lives under `datasets/chunking/` with its own README and query judgments.

Validate input length and k; return clear errors. Use same-origin proxy for the UI where practical. The default public demo uses the bundled synthetic data. Directory mode is an explicitly configured local source; the browser cannot choose directories or browse arbitrary files, and API responses expose only normalized relative source paths. No secrets in source.

## Repository boundaries
`backend/`, `frontend/`, `reference-python/`, `datasets/`, `benchmarks/`, `docs/`, `tutorial/` are siblings; the existing Next.js app is in `frontend/semanticbench-ui/`. Keep engineering decisions in docs and reader-facing explanations in tutorial. Use Docker only after local execution is verified.
