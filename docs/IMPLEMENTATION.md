# Implementation roadmap

Status: Chapters 01–14 and Phases 09–14 are implemented. The independent Phase 15 audit (Codex), Phase 15A approved remediation (DeepSeek) and independent Phase 15B verification concluded; all six findings are closed. Phase 16 publication preparation and Phase 16A current-tree privacy remediation are complete; publication remains subject to product-owner approval and the historical private-reference decision. Broader evaluation and external publication remain future work; no external publication or certification is claimed. The Phase 16 privacy review records a High publication blocker pending product-owner/legal decisions. Publication itself is not authorized by this preparation.

| Chapter | Work | Verification |
|---|---|---|
| 01 Hugging Face | Hub, model cards, revisions, licenses and artifacts; select MiniLM | Complete: [chapter](../tutorial/01-hugging-face.md) |
| 02 Python reference | Isolated environment; fixtures for short, padded, batched and truncated inputs | Complete: [chapter](../tutorial/02-python-reference.md) |
| 03 Rust Candle | Local model/tokenizer load and CPU inference | Complete: [chapter](../tutorial/03-rust-candle-inference.md) |
| 04 Embedding correctness | Reference preprocessing, pooling and normalization parity | Complete: [chapter](../tutorial/04-embedding-correctness-and-parity.md) |
| 05 Semantic search | Synthetic corpus; embeddings and cosine ranking | Complete: [chapter](../tutorial/05-semantic-document-search.md) |
| 06 BM25 | Native Rust BM25 and comparison | Complete: [chapter](../tutorial/06-bm25-keyword-search.md) |
| 07 Axum API | Health, model, documents and search endpoints | Complete: [chapter](../tutorial/07-axum-rest-api.md) |
| 08 Next.js | Minimal search comparison and document browser | Complete: [chapter](../tutorial/08-nextjs-search-interface.md) |
| 09 Hybrid retrieval | RRF and exact identifier constraints | Complete: [chapter 09](../tutorial/09-identifier-aware-hybrid-retrieval.md) and [Phase 09 guide](09-identifier-aware-hybrid-retrieval.md) |
| 10 Directory source | Read-only Markdown/text directories, inclusion and provenance | Complete: [chapter 10](../tutorial/10-configurable-document-directory.md) and [Phase 10 guide](10-configurable-document-directory.md) |
| 11 Chunking | Fixed and heading-aware chunking/evaluation | Complete: [chapter 11](../tutorial/11-heading-aware-chunking.md) and [Phase 11 guide](11-heading-aware-chunking.md) |
| 12 Persistence | Fingerprints, compatibility, validated cache generations | Complete: [chapter 12](../tutorial/12-persistent-directory-indexes-and-performance.md) and [Phase 12 guide](12-persistent-directory-indexes-and-performance.md) |
| 13 Context | Tail balancing and deterministic semantic/BM25 context | Complete: [chapter 13](../tutorial/13-contextual-passage-enrichment.md) and [Phase 13 guide](13-contextual-passage-enrichment.md) |
| 14 Incremental indexing | Catalog, change planning, safe reuse, BM25 reconstruction, source revalidation | Complete: [chapter 14](../tutorial/14-incremental-document-indexing.md) and [Phase 14 guide](14-incremental-document-indexing.md) |

Chapters 01–08 are the progressive build sequence and have historical Git checkpoints except Chapter 07. Chapters 09–14 are **guided implementation studies** of the completed phases; they are not from-scratch build tutorials. The detailed Phase guides remain the reference for architecture, measurements, limitations and historical evidence.

The original project plan had a Chapter 10 “Publishing” goal. It was not implemented as a numbered tutorial chapter; Chapter 10 is the configurable directory chapter. External publication (for example, a Hugging Face Space) remains a separate future deliverable, not a completed capability. No external deployment is claimed.

Phase 14C reconciled the tutorial landing page, root README, prompt index, white-paper status, configuration/API references, architecture links, benchmark register and [reconciliation report](TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md). Phase 15A added the minimal hybrid, directory and context examples, clarified identifier boundaries and the local frontend security boundary, repaired the Phase 12/14 command instructions, and recorded [the Phase 15A dispositions](audit/PHASE-15A-FINDING-DISPOSITIONS.md), [verification](audit/PHASE-15A-VERIFICATION-RESULTS.md) and [closeout](audit/PHASE-15A-REMEDIATION-CLOSEOUT.md). The [learning-path matrix](LEARNING-PATH-MATRIX.md) links chapters, phases, prompts, examples, datasets, benchmarks and papers. Phase 14C did not change application behavior, model inference, retrieval, persistence, incremental indexing, default configurations or historical benchmark artifacts.

## Remaining work and future work

- Product-owner-approved public source publication and any external release. Phase 16 preparation and Phase 16A current-tree privacy remediation are complete; publication is still an owner decision, including the historical private-reference question.
- A committed numbered Paper 01 (the preliminary paraphrase study is currently unnumbered). Paper 05 (Phase 14A) is committed.
- Broader labeled evaluation and independent relevance judgments.
- Additional supported models with explicit compatibility/re-embedding policy.
- Cache eviction, quotas, reader leases and more cross-platform publication guarantees.
- Process-level incremental timing and broader hardware coverage.
- External publication/deployment review.

These are not hidden implemented features. The [root README](../README.md), [tutorial index](../tutorial/README.md) and [Phase 14C report](TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md) describe the current scope and gaps. Paper 05 is the Phase 14A incremental-indexing study. The current audit and remediation records are in [docs/audit](audit/README.md).

## Chapter workflow (historical operating rule)

Explain the new concept first. Implement only the requested scope. Run relevant tests and commands. Update the matching tutorial chapter with actual examples, outputs and troubleshooting. Record remaining limitations and stop. Commit or tag only with owner authorization. Never mark a planned result as measured.

## Initial setup (historical operating rule)

Inspect `AGENTS.md`, `README.md` and `LICENSE` before changing anything. Verify installed Rust, Python and Node versions. Pin dependencies when introduced; do not scaffold components that the current phase does not need. Start with Chapter 01, not the frontend.

## Completion boundary (historical note)

The core single-model tutorial and its documented Phase 09–14 implementations are complete. Extra models, GPU, Ollama, BEIR and other optional follow-on experiments remain outside the completed core. Hybrid retrieval is now implemented; the original note that it was optional describes the initial plan, not the current product.

## Audit boundary

This roadmap is a documentation record. The independent Phase 15 audit, Phase 15B verification, Phase 16 publication preparation and Phase 16A current-tree privacy remediation are recorded in [docs/audit](audit/README.md), [Phase 16A release readiness](PHASE-16A-RELEASE-READINESS.md) and [Phase 16A history assessment](PHASE-16A-HISTORY-ASSESSMENT.md). The historical Phase 14C handoff remains in [TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md](TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md#10-phase-15-audit-handoff).
