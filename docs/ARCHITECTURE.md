# Architecture

Status: Chapters 1–8 and the Phase 09 identifier-aware hybrid retrieval and Phase 10 configurable document directory implemented; broader evaluation remains planned.

## Components
```mermaid
flowchart TD
  HF[Hugging Face Hub] --> Cache[Local model cache]
  Cache --> Candle[Rust Candle inference]
  Synthetic[Synthetic JSON dataset] --> Loader[Document source loader]
  Directory[Configured .md/.txt directory] --> Loader
  Loader --> Corpus[Active document collection]
  Corpus --> Candle
  Corpus --> BM25[Native Rust BM25]
  Corpus --> Identifiers[Identifier map]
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

## Data contracts
Corpus records: stable id, title, text and optional source metadata. Directory documents add filename, normalized relative path, extension, byte size and content hash. Query records: id, text, relevant document ids, category. Results include document id, rank, raw score, elapsed time, retrieval method and, for directory documents, relative source path. Hybrid results add the RRF score, component ranks and exact-identifier information; the ranking scores of different methods are not directly comparable. `/api/info` reports the active collection name, source type, supported file types, readiness, model and index-build duration where available. Absolute filesystem paths are not returned by the API. Benchmark output records model revision, corpus hash, parameters, environment and metrics. BM25 and cosine scores are not directly comparable.

## API
- GET /api/health — readiness
- GET /api/info — model, collection, source type, readiness and index metadata
- POST /api/search/semantic, /api/search/bm25, /api/search/compare — ranked results
- POST /api/search/hybrid — RRF retrieval with exact identifier constraints
- POST /api/search/compare-all — semantic, BM25 and hybrid results
- GET /api/documents and /api/documents/{id} — source documents of the active collection

An offline benchmark example exists at `backend/examples/benchmark_hybrid.rs`; a benchmark HTTP endpoint remains planned.

Validate input length and k; return clear errors. Use same-origin proxy for the UI where practical. The default public demo uses the bundled synthetic data. Directory mode is an explicitly configured local source; the browser cannot choose directories or browse arbitrary files, and API responses expose only normalized relative source paths. No secrets in source.

## Repository boundaries
`backend/`, `frontend/`, `reference-python/`, `datasets/`, `benchmarks/`, `docs/`, `tutorial/` are siblings; the existing Next.js app is in `frontend/semanticbench-ui/`. Keep engineering decisions in docs and reader-facing explanations in tutorial. Use Docker only after local execution is verified.
