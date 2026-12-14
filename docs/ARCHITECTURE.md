# Architecture

Status: Chapters 1–8 and the Phase 09 identifier-aware hybrid retrieval strategy implemented; broader evaluation remains planned.

## Components
```mermaid
flowchart TD
  HF[Hugging Face Hub] --> Cache[Local model cache]
  Cache --> Candle[Rust Candle inference]
  Corpus[Local JSON corpus] --> Candle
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

## Data contracts
Corpus records: stable id, title, text. Query records: id, text, relevant document ids, category. Results: document id, rank, raw score, elapsed time and retrieval method. Hybrid results add the RRF score, component ranks and exact-identifier information; the ranking scores of different methods are not directly comparable. Benchmark output records model revision, corpus hash, parameters, environment and metrics. BM25 and cosine scores are not directly comparable.

## API
- GET /api/health — readiness
- GET /api/info — model and dataset metadata
- POST /api/search/semantic, /api/search/bm25, /api/search/compare — ranked results
- POST /api/search/hybrid — RRF retrieval with exact identifier constraints
- POST /api/search/compare-all — semantic, BM25 and hybrid results
- GET /api/documents and /api/documents/{id} — bundled source documents

An offline benchmark example exists at `backend/examples/benchmark_hybrid.rs`; a benchmark HTTP endpoint remains planned.

Validate input length and k; return clear errors. Use same-origin proxy for the UI where practical. Public demo uses only bundled synthetic data; do not expose local files or accept arbitrary model downloads. No secrets in source.

## Repository boundaries
`backend/`, `frontend/`, `reference-python/`, `datasets/`, `benchmarks/`, `docs/`, `tutorial/` are siblings; the existing Next.js app is in `frontend/semanticbench-ui/`. Keep engineering decisions in docs and reader-facing explanations in tutorial. Use Docker only after local execution is verified.
