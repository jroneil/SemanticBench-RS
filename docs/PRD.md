# SemanticBench-RS — Project requirements

> **Historical planning note (Phase 14C).** This is the original project-requirements document. The completed implementation is Chapters 01–14 and Phases 09–14. Current status, authoritative navigation and remaining work are in [README.md](../README.md), [tutorial/README.md](../tutorial/README.md) and [docs/IMPLEMENTATION.md](IMPLEMENTATION.md). The requirements below are preserved as the initial project scope; external publication, broader evaluation and the independent Phase 15 audit remain future work.

Status: Chapters 1–8 complete; local inference, retrieval, API and search interface are implemented. Formal evaluation remains planned.

## Purpose
Teach developers how to obtain Hugging Face models, execute embeddings locally in Rust with Candle, and evaluate retrieval against BM25. The public tutorial is the primary deliverable; the application is its reference implementation.

## Audience and outcomes
Developers familiar with APIs but new to ML inference should be able to reproduce embeddings, understand tokenization and pooling, compare retrieval methods, and interpret measured results.

## V1 scope
- One model: sentence-transformers/all-MiniLM-L6-v2, pinned to a verified revision.
- CPU inference, Python reference fixtures, Rust numerical parity tests.
- Small synthetic manufacturing corpus with labeled queries, including paraphrases, exact identifiers and irrelevant distractors.
- In-memory cosine retrieval and native Rust BM25 over identical retrieval units.
- Axum API and Next.js UI: search comparison, benchmark results, model information (at most three screens).
- Markdown tutorial, reproducible commands and measured results; public dataset and Docker Space as publication goals.

## Non-goals
No database, authentication, admin, uploads, RAG, chatbot, GPU requirement, production infrastructure or reusable framework. Additional models (BGE/E5, maximum three total) and public benchmark datasets are optional experiments after the core tutorial works.

## Acceptance
A fresh checkout can reproduce the reference fixtures, pass Rust parity tests, index the corpus, run both search methods and reproduce benchmark metrics using documented commands. UI results reflect backend output. Each chapter explains concepts, commands, expected output and verification. No invented measurements or claims of deployment.

## Scope control
Work one chapter at a time; stop for review. Prefer simple code over abstractions. A two-day prototype is a target, not a deadline. Changes to scope require owner approval.
