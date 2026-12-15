# Implementation roadmap

Status: Chapters 1–8 complete; Phase 09 identifier-aware hybrid retrieval, Phase 10 configurable document directories, Phase 11 heading-aware chunking/evaluation, Phase 12 persistent directory indexes/startup optimization, Phase 13 contextual passage enrichment/tail balancing and Phase 14 incremental document indexing/computational reuse implemented; broader evaluation and chapter 10 planned. Complete one chapter at a time and stop for owner review.

| Chapter | Work | Verification |
|---|---|---|
| 01 Hugging Face | Explain Hub, model cards, revisions, licenses and artifacts; select MiniLM | Complete: [chapter and verified revision](../tutorial/01-hugging-face.md) |
| 02 Python reference | Create isolated environment; generate fixtures for short, padded, batched and truncated inputs | Complete: [chapter and fixture](../tutorial/02-python-reference.md) |
| 03 Rust Candle | Load model and tokenizer; run CPU inference | Complete: [chapter and CPU checks](../tutorial/03-rust-candle-inference.md) |
| 04 Embedding correctness | Match reference preprocessing, pooling and normalization | Complete: [numerical parity checks](../tutorial/04-embedding-correctness-and-parity.md) |
| 05 Semantic search | Create synthetic corpus; embed and rank with cosine | Complete: [local search and tests](../tutorial/05-semantic-document-search.md) |
| 06 BM25 | Index the same passage text with native BM25 | Complete: [chapter and comparison](../tutorial/06-bm25-keyword-search.md) |
| 07 Axum API | Expose health, model, documents and both search methods | Complete: [HTTP API and tests](../tutorial/07-axum-rest-api.md) |
| 08 Next.js | Build minimal search comparison and document browser | Complete: [frontend and browser tests](../tutorial/08-nextjs-search-interface.md) |
| 09 Identifier-aware hybrid retrieval | Add exact identifier constraints and RRF hybrid ranking; compare semantic, BM25 and hybrid | Implemented: [Phase 09 guide and measured comparison](../docs/09-identifier-aware-hybrid-retrieval.md); broader evaluation remains planned |
| 10 Publishing | Review licenses, README, tutorial, dataset and Docker Space | Fresh checkout walkthrough; owner approves publication |

Phase 10 (configurable document directory) is implemented outside the numbered tutorial chapters; see [the Phase 10 guide](10-configurable-document-directory.md). The planned Chapter 10 publishing work is unchanged.

Phase 11 (heading-aware document chunking and retrieval evaluation) is implemented outside the numbered tutorial chapters; see [the Phase 11 guide](11-heading-aware-chunking.md). The planned Chapter 10 publishing work and broader evaluation remain unchanged.

Phase 12 (persistent directory indexes and performance optimization) is implemented outside the numbered tutorial chapters; see [the Phase 12 guide](12-persistent-directory-indexes-and-performance.md). Directory indexes are keyed by a deterministic source fingerprint and full compatibility identity, validated before reuse, published as immutable generations and exposed through `/api/info`, the frontend and cache-inspection commands. Heading-aware chunking uses guarded token-offset fast paths with output parity tests. The synthetic demonstration, Phase 11 chunking default and earlier benchmark artifacts remain preserved. The planned Chapter 10 publishing work and broader evaluation remain unchanged.

Phase 13 (contextual passage enrichment and tail balancing) is implemented
outside the numbered tutorial chapters; see [the Phase 13 guide](13-contextual-passage-enrichment.md).
It adds a separate labeled supplemental collection, a six-configuration public
evaluation with a secondary context-policy comparison, optional pair-local
tail balancing, independent deterministic semantic/BM25 heading contexts with a
token budget, procedural source-span annotations, context-only identifier
diagnostics, frontend retrieval-context inspection and schema-2 cache
compatibility. Both transforms default to disabled. The synthetic
demonstration, Phase 11 directory default, historical artifacts and earlier
retrieval algorithms remain preserved. The planned Chapter 10 publishing work
and broader evaluation remain unchanged.

Phase 14 (incremental document indexing and computational reuse) is implemented
outside the numbered tutorial chapters; see [the Phase 14 guide](14-incremental-document-indexing.md).
It adds deterministic document identity/change plans, conservative rename
handling, schema-3 document catalogs and build-operation metadata, safe reuse of
unchanged passages and compatible embeddings, full BM25 reconstruction, source
snapshot revalidation, explicit `incremental` and read-only `index plan` modes,
API/frontend operation metadata, a standalone example, a public evaluation
dataset, a benchmark harness and automated correctness/fallback tests. The
synthetic demonstration, Phase 12 schema-2 loading, Phase 13 defaults, retrieval
algorithms and historical artifacts remain preserved. No Phase 14A white paper
or Phase 15 work was started.

## Chapter workflow
Explain the new concept first. Implement only the current chapter. Run relevant tests and commands. Update the matching tutorial chapter with actual examples, outputs and troubleshooting. Record remaining limitations and stop. Commit or tag only with owner authorization. Never mark a planned result as measured.

## Initial setup
Inspect existing AGENTS.md, README.md and LICENSE before changing anything. Verify installed Rust, Python and Node versions. Pin dependencies when introduced; do not scaffold all components upfront. Start with chapter 01, not the frontend.

## Completion boundary
Stop after the core single-model tutorial is reproducible. Extra models, GPU, Ollama, hybrid retrieval and BEIR are optional follow-up experiments, not blockers.
