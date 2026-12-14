# Architecture

Status: Chapters 1–8 implemented; formal evaluation remains planned.

## Components
```mermaid
flowchart TD
  HF[Hugging Face Hub] --> Cache[Local model cache]
  Cache --> Candle[Rust Candle inference]
  Corpus[Local JSON corpus] --> Candle
  Corpus --> BM25[Native Rust BM25]
  Candle --> Vectors[In-memory vectors]
  Vectors --> API[Axum API]
  BM25 --> API
  API --> Proxy[Next.js same-origin proxy]
  Proxy --> UI[Next.js UI]
  Python[Python sentence-transformers] --> Fixtures[Reference fixtures]
  Fixtures --> Tests[Rust parity tests]
```

## Design
Use hf-hub for pinned downloads, tokenizers for model input, Candle for CPU inference, and safetensors weights. Read the model card and configuration before selecting pooling, truncation and normalization. Load once at startup; perform blocking inference outside async executor threads. Keep the corpus and indexes immutable during a benchmark. Python is a development reference only, not a runtime dependency. Ollama is not required.

## Data contracts
Corpus records: stable id, title, text. Query records: id, text, relevant document ids, category. Results: document id, rank, raw score, elapsed time and retrieval method. Benchmark output records model revision, corpus hash, parameters, environment and metrics. BM25 and cosine scores are not directly comparable.

## API
- GET /api/health — readiness
- GET /api/info — model and dataset metadata
- POST /api/search/semantic, /api/search/bm25, /api/search/compare — ranked results
- GET /api/documents and /api/documents/{id} — bundled source documents

A benchmark endpoint remains planned for a later chapter.

Validate input length and k; return clear errors. Use same-origin proxy for the UI where practical. Public demo uses only bundled synthetic data; do not expose local files or accept arbitrary model downloads. No secrets in source.

## Repository boundaries
`backend/`, `frontend/`, `reference-python/`, `datasets/`, `benchmarks/`, `docs/`, `tutorial/` are siblings; the existing Next.js app is in `frontend/semanticbench-ui/`. Keep engineering decisions in docs and reader-facing explanations in tutorial. Use Docker only after local execution is verified.
