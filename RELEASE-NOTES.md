# SemanticBench-RS — initial public release notes (draft)

**Status:** Draft for product-owner review. **No release version has been assigned**; the repository has no established release-versioning convention. This file is not a public announcement. The current tree has been sanitized for Phase 16A, but historical commits still retain prior private references. Publication is blocked pending the owner history decision and the remaining license/owner checks in [RELEASE-CHECKLIST.md](RELEASE-CHECKLIST.md) and [Phase 16A release readiness](docs/PHASE-16A-RELEASE-READINESS.md).

## Educational objectives

SemanticBench-RS teaches how a local AI retrieval system is assembled from understandable parts: Hugging Face model cards and tokenizers, Python reference embeddings, Rust/Candle CPU inference, numerical parity, semantic search, BM25, reciprocal-rank fusion, exact identifiers, chunking, deterministic context, persistent indexes and incremental indexing. It is a tutorial-first reference implementation for developers who know programming but may be new to machine learning.

## Implemented capabilities

- One pinned public embedding model: `sentence-transformers/all-MiniLM-L6-v2`, revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`, 384 dimensions, CPU float32.
- Local semantic search, native Rust BM25 and hybrid RRF retrieval with exact-identifier handling.
- Python/Sentence Transformers reference and Rust/Candle parity fixtures and tests.
- Synthetic manufacturing and public document-directory workflows; heading-aware and fixed chunking; deterministic heading context; optional tail balancing.
- Persistent schema-3 directory indexes, cache-only loading, full rebuild, incremental updates and source/compatibility validation.
- Minimal Axum HTTP API and a Next.js search/comparison interface, explicitly bound to loopback.
- Reproducible benchmarks, white papers, prompts, Phase guides, screenshots and scripts for arithmetic/lifecycle checks.
- No model training or fine-tuning. The runtime uses a pretrained encoder; Python is a development reference, not a runtime service.

## Supported workflows

Follow the [README quick start](README.md#quick-start), the [tutorial](tutorial/README.md), [RUN-AND-TEST](docs/RUN-AND-TEST.md), and the [learning-path matrix](docs/LEARNING-PATH-MATRIX.md). Representative workflows:

1. Build the Rust backend, download the pinned model, build the synthetic indexes and start the loopback app.
2. Create the optional Python reference environment and compare Python/Rust vectors and similarity.
3. Run semantic, BM25, hybrid and exact-identifier queries; compare methods in the interface.
4. Build/inspect/cache-only/rebuild a public directory index in two clean shells.
5. Run the Rust, Python, frontend and documentation checks in the repository guides.

## Technology stack

Rust 1.100.0 (Candle 0.11.1, Axum 0.8.9, Tokio 1.54.2, pinned tokenizers/HF libraries), Python 3.14.4 with Sentence Transformers 6.3.0/Torch 2.15.0+cpu, Next.js 16.5.1/React 19.3.1/TypeScript 5.9.3/Node 24.18.0, Git 2.53.0; local CPU execution. Exact versions and lockfiles are in the repository. Other environments were not verified.

## Verification results

Phase 16 verified a clean-room clone, a fresh isolated model download and the documented build/start workflows. Final distinct automated checks: **85 Rust tests**, **4 Python tests**, **12 frontend fixture/unit tests** and **2 real-backend integration tests** (103 total; repeated clean-room and browser runs are not counted again). Formatting, Clippy, frontend typecheck/lint/build and the preserved audit scripts passed. Dependency audits after the targeted `serde_json` 1.0.157 patch: `cargo audit` 0 vulnerabilities (2 unmaintained transitive warnings), `npm audit` 0, Python installed-venv fallback 0 across 47 packages. See [verification results](docs/PHASE-16-VERIFICATION-RESULTS.md) and [clean-install verification](docs/PHASE-16-CLEAN-INSTALL-VERIFICATION.md).

## Known limitations

- The default application is local, **unauthenticated** and loopback-only. Directory collections and persisted indexes may contain sensitive source text/embeddings. It is not production-secure or an unrestricted network service.
- Chapters 09–14 are guided implementation studies, not from-scratch build chapters. There is no `chapter-07` or `chapter-09`–`chapter-14` tag and no numbered Paper 01; Chapter 07 names its historical commit.
- The optional BGE-small/E5-small models are future work, not implemented runtime choices. No GPU, distributed indexing, watcher, external vector database, ANN, RAG, fine-tuning or model training is implemented.
- Synthetically authored labels and small collections limit general retrieval claims. Historical timings are hardware-dependent; no historical measurement was replaced. Private acceptance is not fully reproducible from public inputs.
- The restored Phase 09 prompt is product-owner-supplied content whose historical provenance is not independently verified. The exact-identifier Unicode policy is deliberately conservative.
- **Publication privacy:** the current tree is sanitized, but historical commits still contain prior private references (P1). The repository is already public. The owner must decide on history remediation or acceptance. See [Phase 16A privacy remediation](docs/PHASE-16A-PRIVACY-REMEDIATION.md) and [history assessment](docs/PHASE-16A-HISTORY-ASSESSMENT.md).
- License/attribution details require owner/legal confirmation; see [third-party notices](THIRD_PARTY_NOTICES.md).

## Getting started

Start with [Paper 00 — AI Where It Matters](docs/whitepapers/00-ai-where-it-matters.md) for concepts, [Chapter 01](tutorial/01-hugging-face.md) for the build sequence, or the root [Quick start](README.md#quick-start) to run the app. The [prompt index](prompts/README.md) documents the human/AI development history. The [audit](docs/audit/README.md) and [Phase 16 records](docs/PHASE-16-PUBLICATION-READINESS.md) preserve the independent review and publication-preparation evidence.

## Future learning opportunities

Public collections with independent relevance judgments; optional models with compatible re-embedding policies; finer-grained reuse and adaptive rebuilds; cache eviction/quota/reader leases; cross-platform and process-level timing studies; and stronger publication/privacy review. These are research/education opportunities, not claims about the current system.
