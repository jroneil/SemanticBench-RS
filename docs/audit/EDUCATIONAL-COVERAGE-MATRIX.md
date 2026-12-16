# Educational coverage matrix

This matrix summarizes each chapter and paper against the audited revision. The review combines chapter/source inspection with the verification record; it does not claim every tutorial command was executed from scratch. The [project learning-path matrix](../LEARNING-PATH-MATRIX.md) supplies direct links to each prompt, example, implementation, dataset and artifact. Chapter-specific verification commands are in each chapter. Chapters 01–08 are presented as the progressive build; 09–14 are guided studies of the integrated implementation.

| Chapter | Objective and prior knowledge | Example / implementation / evidence | Review observation |
|---|---|---|---|
| 01 | Hub, model cards and embeddings; software development | Model-card exercise; Paper 00 | Conceptual entry point; no executable example is claimed. |
| 02 | Python reference; Python environment | `simple.py`, `reference.py`, reference fixture | Reference tests and fresh fixture passed locally with cached dependencies/model. |
| 03 | Candle inference; tokenization and Rust basics | `simple`, `reference`; `backend/src/lib.rs` | Source reviewed for CPU inference; historical standalone exercise not independently rebuilt here. |
| 04 | Numerical parity; embeddings and tolerances | `parity`, parity reports and tests | Cached Python regeneration and Rust fixture parity passed; correctness is not relevance. |
| 05 | Cosine ranking; normalized vectors | `simple_search`, `semantic_search`; chapter-05 observations | Ranking source inspected; historical experiment not reproduced. |
| 06 | BM25 lexical ranking; corpus statistics | `simple_bm25`, `bm25_search`; chapter-06 observations | Independent two-passage hand calculation passed. |
| 07 | Axum request/response; retrieval | `simple_api`, `backend/src/api`, chapter-07 observations | Isolated integration tests passed; chapter text not fully audited line by line. |
| 08 | UI comparison; API and React | frontend, Playwright; chapter-08 observations | Fixture and real backend browser tests passed in isolated checkout. |
| 09 | Identifier-aware RRF; semantic and lexical search | `benchmark_hybrid`, phase guide, chapter-09 artifact | The prompt at audited HEAD is empty (the current user-modified working copy is preserved); no minimal standalone hybrid example. |
| 10 | Directory source and provenance; filesystem basics | integrated application, phase guide | No minimal standalone directory example; isolated directory lifecycle was exercised. |
| 11 | Heading-aware windows and overlap; token budgets | `chunking_demo`, chapter-11 artifact, Paper 02 | Representative MRR recalculated from historical ranked results. |
| 12 | Persistence, compatibility and timing; directory indexing | `persistence_demo`, chapter-12 artifact, Paper 03 | Cold/warm ratio checked against recorded medians; private experiment not rerun. |
| 13 | Tail balancing and deterministic context; chunking | `evaluate_contextual_enrichment`, chapter-13 artifact, Paper 04 | Selected MRR values independently recalculated; private acceptance not rerun. |
| 14 | Incremental reuse; persistence and fingerprints | `simple_incremental_index`, chapter-14 artifact, Paper 05 | Example ran; small independent mutation comparison passed; not every lifecycle case reviewed. |

| Paper | Objective / required knowledge | Prompt, evidence and verification | Educational gap or remaining review |
|---|---|---|---|
| 00 | Neural versus deterministic boundaries; embeddings | Prompt 14b; code and referenced artifacts | Core model boundary inspected; Architecture boundary checked; diagrams regenerated, but all cited sources were not individually checked. |
| 02 | Chunking and retrieval quality; relevance metrics | Prompt 11a; chapter-11 artifact | Selected aggregate and raw MRR calculations checked; other tables remain. |
| 03 | Persistence and timing; caches and startup | Prompt 12a (retrospective); chapter-12 artifact | Selected public ratio checked; private evidence not independently accessible. |
| 04 | Context enrichment tradeoffs; heading chunking | Prompt 13a; chapter-13 artifact | Selected query-level MRR recomputed; Selected raw metrics checked and figures regenerated; other numerical claims not independently recalculated. |
| 05 | Incremental reuse and cost; indexing lifecycle | Prompt 14a; chapter-14 artifact | S6/S11 arithmetic checked; crossover rerun and all figures not independently reproduced. |
| Unnumbered preliminary study | Numerical parity versus relevance; embeddings | Parity and chapter-05 observations | Gap in numbering is documented; this is not Paper 01. Exploratory claims rely on the committed examples rather than independent judgments. |

The preserved prompt index distinguishes execution order from reading order, records the 00a→14b alias, places retrospective Phase 12A after Phase 13A and Phase 14A after 14C, and discloses missing chapter tags. The absence of the Phase 09 prompt cannot be repaired as history. A separate clearly labeled exercise is an owner decision. The historical sequence is understandable without an AI assistant, though missing tags require using commits and later studies require the integrated implementation. Chapters 05–07 and 11–13 would benefit from more explicit troubleshooting, while Chapter 12 has a reproducible shell-environment defect (SB-AUD-006). The supplied Phase 09 prompt working-tree change is not treated as authenticated historical evidence.


## Chapter-specific reviewer notes

- **01:** Introduces model cards, licenses and embeddings clearly; a live model-card exercise depends on external access.
- **02:** Distinguishes reference vectors from learned model development; the reference is a numerical oracle, not a production dependency. More explicit exercises would support self-study.
- **03:** Provides a readable minimal inference walkthrough and explains the reusable embedder; dependency versions and local model cache are important prerequisites.
- **04:** Explains tolerances and parity, but readers must not infer relevance from vector agreement; the study makes that distinction.
- **05:** Explains indexing and similarity with runnable examples; the extended chapter relies on current implementation and would benefit from concise troubleshooting.
- **06:** Gives a hand-checkable BM25 example and explains lexical ranking. Comparative conclusions remain confined to the authored corpus.
- **07:** Covers Axum contracts and testing; its brief API study benefits from the current API reference as behavior evolved after the chapter.
- **08:** Explains same-origin proxy and interface behavior; its local-server instructions must be read with the exposure finding SB-AUD-003.
- **09:** Gives RRF and identifier constraints, but the preserved historical prompt at the audited revision is empty and the benchmark is heavier than a minimal standalone hybrid demonstration.
- **10:** Explains directory provenance and source safety; no small dedicated directory example exists.
- **11:** Explains token limits, structure and overlap, and cites a controlled experiment; its labels align with headings and must not be read as universal proof.
- **12:** Explains identity, validation and warm starts, but its separate-terminal command block omits required environment variables (SB-AUD-006).
- **13:** Separates original passages from contextual inputs and reports regression/costs; the executable example is a full benchmark rather than a minimal focused context demo.
- **14:** Explains document reuse, conservative fallback and complete-rebuild comparison; its implementation study relies on earlier persistence and chunking concepts.

The [verification record](AUDIT-VERIFICATION-RESULTS.md) identifies which examples, tests and calculations actually ran. The individual chapter pages contain their own prerequisites, commands and tests; the [learning-path matrix](../LEARNING-PATH-MATRIX.md) supplies exact implementation, prompt and evidence links.
