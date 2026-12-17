# Benchmark methodology

Status: retrieval protocol, the Phase 09 identifier-aware hybrid comparison, the Phase 11 chunking comparison, the Phase 12 persistence/startup protocol, the Phase 13 contextual enrichment/tail-balancing protocol and the Phase 14 incremental-indexing protocol are defined; Phase 14C reconciled the documentation without adding a new experiment; Chapter 4 records CPU embedding parity measurements, [Phase 09](09-identifier-aware-hybrid-retrieval.md) records measured hybrid results, [Phase 11](11-heading-aware-chunking.md) records the chunking evaluation, [Phase 12](12-persistent-directory-indexes-and-performance.md) records persistence measurements, [Phase 13](13-contextual-passage-enrichment.md) records the contextual-enrichment experiment and [Phase 14](14-incremental-document-indexing.md) records incremental-indexing results. The Phase 13 standalone research analysis is [Paper 04](whitepapers/04-contextual-passage-enrichment.md); the retrospective Phase 12 analysis is [Paper 03](whitepapers/03-index-persistence-and-performance.md), published after Paper 04; the Phase 14A analysis is [Paper 05](whitepapers/05-incremental-indexing.md).

## Corpus and judgments
Start with roughly 50–100 synthetic manufacturing documents and 20–30 labeled queries (targets, not required counts). Include exact identifiers, ordinary keyword questions, low-overlap paraphrases, multiple relevant documents and distractors. Review relevance labels independently of search output; freeze corpus and labels before evaluation. Keep any tuning queries separate from final evaluation. Use only publishable data. No-answer queries are reported separately, not included in recall/MRR denominators.

## Correctness before performance
Generate reference embeddings with pinned Python sentence-transformers, model revision and preprocessing settings. Compare Rust token IDs, masks, dimensions, finite values, normalized vector norms, cosine agreement and component errors. Chapter 4 uses stricter FP32 CPU gates: cosine agreement >= 0.99999, maximum absolute component error <= 0.0001, similarity-matrix difference <= 0.0001, and norm deviation <= 0.00001. Token IDs and masks must match exactly. Never relax tolerances silently. Test batch padding and truncation. Compare rankings with stable tie handling; inspect near ties separately.

## Retrieval protocol
Use identical document text and retrieval units for BM25 and semantic search. Record tokenizer/analyzer settings, model preprocessing, k and tie-breaking. Use stable document IDs. Do not compare raw scores across methods. Avoid tuning on final labels.

## Identifier-aware hybrid protocol
Phase 09 keeps the original corpus, semantic ranker, BM25 ranker and `queries.json` labels unchanged. Its separate scenario set is `datasets/manufacturing/chapter-09-queries.json`. Conceptual labels reuse the frozen exploratory judgments in `chapter-06-exploratory-queries.json`; identifier and negative labels were checked against the corpus before measurement.

- Extract identifier-shaped tokens as exact, case-insensitive, hyphenated references with token boundaries. Do not treat partial numbers or similar tokens as matches.
- Treat a recognized identifier as a hard constraint for hybrid retrieval. If a query has multiple identifiers, require all of them. Identifier-not-found is an explicit result, not an error and not a nearest-neighbor claim.
- Combine semantic and BM25 rankings with reciprocal rank fusion using `k=60`. Do not add raw cosine and BM25 values. Do not introduce tuned similarity thresholds without a separate validation set.
- Report identifier queries, mixed queries, conceptual queries, lexical queries, missing/boundary identifiers and unrelated queries separately. Queries without relevant labels are excluded from recall and MRR denominators; their behavior is reported separately.
- For identifier scenarios, record hybrid identifier-found status, top-1 relevant rate, and false exact-match claims on missing identifiers. Record whether each method returned any result for missing and unrelated queries.
- For latency, warm up once, repeat each query a fixed number of times, and report sample count plus median and p95. Include semantic inference in the semantic and hybrid measurements and state that BM25 does not use the model.

The reproducible implementation is `backend/examples/benchmark_hybrid.rs`, with output in `benchmarks/chapter-09-comparison.json`. Results remain specific to the small synthetic corpus and the recorded CPU environment.

## Chunking evaluation protocol
Phase 11 uses a separate small synthetic documentation collection under `datasets/chunking/`. It contains 10 Markdown documents and 29 labeled queries, with labels for both relevant documents and relevant heading sections. The collection is entirely fictional; it does not include the private development collection or other proprietary material. Labels cover conceptual, procedure, section-context, exact-identifier, mixed-identifier, nonexistent-identifier and unrelated queries. They were written before the experiments and are not changed after observing rankings.

The same embedding model, documents, queries, relevance judgments and semantic/BM25/hybrid implementations are used for every configuration. The tested configurations are fixed 128/0 (Phase 10 baseline), fixed 128/16, heading-aware 128/0, heading-aware 128/16 and heading-aware 254/32. The requested 256-token target is reduced to 254 content tokens because the 256-token model input limit includes two special tokens; the adjustment is recorded in the benchmark output.

Record:

- Document-level and section-level Recall@1, Recall@3, Recall@5 and MRR@10.
- Hybrid identifier accuracy, false positives, false negatives, missing extractions, unexpected detections and identifier-bearing results outside labeled sections.
- Duplicate source-document occurrences within the top five.
- Passage count, average passage tokens and bytes, estimated passage payload and serialized semantic-index size.
- Index construction duration and warm latency from repeated measurements.

Queries with no relevant documents (nonexistent identifiers and unrelated questions) are excluded from recall/MRR denominators and evaluated separately for identifier behavior and retrieval output. The reproducible command is `cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example evaluate_chunking`. Output is `benchmarks/chapter-11-chunking.json` and the full per-query top-ten results are retained there.

## Persistence and startup protocol
The retrospective research analysis of this protocol is [Paper 03](whitepapers/03-index-persistence-and-performance.md). Phase 12 separates index construction from persisted-index loading. Cold means an empty cache with `DIRECTORY_INDEX_MODE=auto`; warm means a validated compatible cache with `cache-only`. Cold and warm runs must use the same source, model, chunking configuration and hardware. Record the source fingerprint, index identity, lifecycle mode, cache-probe compatibility, index validation and counts before comparing timings.

- Report process-spawn-to-ready time for cold and warm server startups, repeated where practical, with the number of samples, median, minimum and maximum.
- Separate source loading, model loading, passage generation, embedding, semantic/BM25/hybrid construction and persistence in a library-stage breakdown. The process-level total and the stage breakdown answer different questions; do not present one as the other.
- Measure peak memory during construction and loading and resident memory after readiness, and record the measurement mechanism. Do not infer memory from timing.
- Record cache disk bytes for the selected bundle and distinguish allocated filesystem size from reported bundle bytes.
- Stale and corrupt scenarios must use a live source that changed or a persisted file that failed validation. Confirm that `cache-only` refuses to build and that `auto` rebuilds, and that a failed replacement preserves the last valid pointer.
- Compare semantic, BM25 and hybrid rankings, scores where appropriate, passage identifiers, source provenance and identifier outcomes before and after persistence. Do not treat matching a single top result as proof of parity.
- Chunking optimization comparisons must use identical source and configuration on both sides. Report passage count, wall time, tokenizer work and memory where available, and verify output parity independently.
- Keep the public labeled collection results separate from any private, read-only real-world acceptance. Private observations report counts, identities, timings, memory, footprint, aggregate parity signatures and pass/fail checks only; they do not publish document text, filenames, relative paths or complete query observations.

The reproducible implementation is `backend/examples/evaluate_persistence.rs`, with the cross-process demonstration in `backend/examples/persistence_demo.rs` and the committed evidence in `benchmarks/chapter-12-persistence.json`. Results remain specific to the recorded CPU, model, source and configuration.

## Contextual enrichment and tail-balancing protocol
Phase 13 holds the source, model, retrieval algorithms, BM25 parameters and RRF configuration constant while changing only optional passage-boundary balancing and deterministic heading context. The primary configurations are A (baseline), B (tail balancing), C (semantic context), D (BM25 context), E (both contexts) and F (combined). A separate secondary comparison tests current-heading, full-hierarchy and title-plus-hierarchy policies. All primary configurations start from heading-aware 128/0.

The harness must:

- label queries before candidate rankings and use stable source document IDs and heading paths, never historical passage IDs, for relevance;
- build and reload isolated persistent indexes, verify metadata/embedding/BM25 and query parity, and record the source fingerprint, index ID and exact configuration;
- retain actual per-query top results, aggregate metrics, query-level gains/regressions, duplicate-document counts and unique relevant-document counts;
- report separate document and passage recall@1/@3/@5 and MRR@10 for semantic, BM25 and hybrid, plus exact-identifier accuracy and false-positive/false-negative behavior;
- keep procedural completeness separate from Recall/MRR and define it with authored inclusive source spans;
- distinguish identifiers in source passages from identifiers inherited through context, report context-only identifier results and keep exact hybrid matching source-grounded;
- record passage-length distributions, prefix lengths, total embedding input tokens, BM25 term/frequency and length-normalization changes, truncation/omission counts, storage, build/embedding/index times, warm startup and query latency;
- report the Phase 11 baseline reproduction, including any known serialized representation difference, and keep timing and non-timing findings separate;
- use an optional sanitized private evidence file for a read-only real-world acceptance, with no private source text, filenames, relative paths, absolute paths or query text in the committed evidence;
- preserve the baseline default unless the evidence and trade-offs justify a change.

The reproducible implementation is `backend/examples/evaluate_contextual_enrichment.rs`, with committed evidence in `benchmarks/chapter-13-contextual-enrichment.json`. The supplemental public collection is `datasets/contextual-enrichment/`. Results are specific to the recorded CPU, model, source and selected 48-token prefix budget. The research write-up, including the semantic-versus-hybrid trade-off, costs, negative real-world findings and limitations, is [Paper 04: Beyond Token Boundaries](whitepapers/04-contextual-passage-enrichment.md).

## Incremental indexing protocol
Phase 14 holds the source, model, chunking and enrichment configuration constant while changing document membership/content and the previous cache state. The controlled scenarios are S0 no change, S1 add, S2 modify, S3 delete, S4 rename, S5 mixed, S6–S11 percentage modifications on the deterministic 100-document generated collection, S12 incompatible processing configuration and S13 corrupt/incomplete previous index. C1 repeats S2 under the Phase 13 contextual/tail configuration.

For each scenario:

- use an isolated current source copy and an isolated copy of the base schema-3 cache;
- measure the complete rebuild with an empty cache and the incremental request with the base cache;
- record actual document and passage counts, actual changed fraction, change classification and embedding/passage reuse;
- reconstruct BM25 in both paths and measure lexical work separately;
- compare semantic, BM25, hybrid and exact-identifier results, plus source/passage/provenance/semantic-input/BM25-input/context equality;
- validate that unsafe previous states (incompatible configuration or corrupt candidate) force a complete rebuild and that the fallback reason is observable;
- preserve source changes during processing as a rejected candidate and the previous pointer;
- report storage for complete and incremental entries, including the retained old source-identity entry.

The clean tested artifact is `benchmarks/chapter-14-incremental-indexing.json` at implementation revision `400dd96a938a706e64b30d5742788acdba23451f`; the harness is `backend/examples/evaluate_incremental_indexing.rs`. S0 and S2 use three repeated library runs; other scenarios use one. The Phase 14 harness measures library stages, not process startup; Phase 12's process harness is the separate process-readiness reference. The OS page cache was not dropped. The measured S11 (100% modified) crossover is an observation for this small generated collection and this machine, not an adaptive policy. The public dataset is `datasets/incremental-indexing/`; no private acceptance was rerun for Phase 14.

## Benchmark artifact register

The repository preserves historical measurements as committed artifacts. The register identifies the scope and the authoritative write-up; the artifact and the relevant guide/paper contain the full configuration, tested revision, commands and limitations. Do not rerun an expensive experiment merely to refresh a date, and do not overwrite a historical artifact in the main checkout.

| Artifact | Experiment | Dataset/scope | Evidence/guide | Notes |
|---|---|---|---|---|
| [parity-report.json](../benchmarks/parity-report.json) | Python/Rust embedding parity | Reference fixture inputs | [Chapter 04](../tutorial/04-embedding-correctness-and-parity.md), [preliminary study](whitepapers/semantic-search-paraphrase-sensitivity.md) | Numerical agreement, not retrieval quality |
| [parity-report-release.json](../benchmarks/parity-report-release.json) | Release parity snapshot | Reference fixture inputs | [Chapter 04](../tutorial/04-embedding-correctness-and-parity.md) | Versioned companion; do not use as a retrieval benchmark |
| [chapter-05-observations.json](../benchmarks/chapter-05-observations.json) | Early semantic-search observations | Synthetic manufacturing | [Chapter 05](../tutorial/05-semantic-document-search.md) | Historical observations; no independent labels |
| [chapter-06-observations.json](../benchmarks/chapter-06-observations.json) | Early BM25 comparison | Synthetic manufacturing | [Chapter 06](../tutorial/06-bm25-keyword-search.md) | Historical observations |
| [chapter-07-observations.json](../benchmarks/chapter-07-observations.json) | API/search observations | Synthetic manufacturing | [Chapter 07](../tutorial/07-axum-rest-api.md) | Historical interface run |
| [chapter-08-observations.json](../benchmarks/chapter-08-observations.json) | Frontend integration observations | Synthetic manufacturing | [Chapter 08](../tutorial/08-nextjs-search-interface.md) | UI/overlap observations, not a new relevance experiment |
| [chapter-09-comparison.json](../benchmarks/chapter-09-comparison.json) | Hybrid comparison | 18 synthetic queries | [Phase 09 guide](09-identifier-aware-hybrid-retrieval.md) | Small sample; exact identifier behavior; RRF `k=60` |
| — | No dedicated Phase 10 benchmark | Public directory collection | [Phase 10 guide](10-configurable-document-directory.md) | Directory foundation; Phase 11/12 cover the pipeline |
| [chapter-11-chunking.json](../benchmarks/chapter-11-chunking.json) | Five chunking configurations | Public 10-document, 29-query collection | [Phase 11 guide](11-heading-aware-chunking.md), [Paper 02](whitepapers/02-document-structure-and-chunking-strategy.md) | Labels align with section headings; small sample |
| [chapter-12-persistence.json](../benchmarks/chapter-12-persistence.json), [raw evidence](../benchmarks/chapter-12-raw/README.md) | Cold/warm persistence and startup | Public and sanitized private | [Phase 12 guide](12-persistent-directory-indexes-and-performance.md), [Paper 03](whitepapers/03-index-persistence-and-performance.md) | Process readiness includes model/source validation; not pure embedding time |
| [chapter-13-contextual-enrichment.json](../benchmarks/chapter-13-contextual-enrichment.json), [raw acceptance](../benchmarks/chapter-13-raw/README.md) | A–F tail/context evaluation | Public supplemental and sanitized private | [Phase 13 guide](13-contextual-passage-enrichment.md), [Paper 04](whitepapers/04-contextual-passage-enrichment.md) | Context costs, duplicates and private regression are part of the result |
| [chapter-14-incremental-indexing.json](../benchmarks/chapter-14-incremental-indexing.json) | Incremental indexing and full-rebuild parity | 20-document public and 100-document generated | [Phase 14 guide](14-incremental-document-indexing.md), [Chapter 14](../tutorial/14-incremental-document-indexing.md), [Paper 05](whitepapers/05-incremental-indexing.md) | Library stages, not process startup; S11 is near parity and its ordering reversed in the Phase 14A verification rerun; no adaptive policy |

The [Phase 14C reconciliation report](TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md) records which commands/examples were reverified in that documentation pass. No Phase 14C benchmark artifact was created; no historical artifact was intentionally replaced. Examples that write the committed benchmark path must be run in isolation or restored after verification.

## Directory-source acceptance
The synthetic dataset and its frozen labels remain the benchmark source. Directory mode is a separate, configurable local collection and is not given synthetic benchmark ground truth automatically. A read-only acceptance run against an available project documentation directory may inspect returned source paths and passages qualitatively, but it must not copy the source documents into this repository or present the result as labeled retrieval accuracy. The exact directory, model cache, document/passage counts, startup index-build duration and query observations belong in [Phase 10](10-configurable-document-directory.md). Configuration and filesystem failures are reported explicitly and never fall back to the synthetic collection.

## Metrics
- Recall@k: relevant documents retrieved in top k divided by total labeled relevant documents; macro-average over answerable queries. Report k=5 and 10.
- MRR@10: mean reciprocal rank of first relevant result within top 10; zero when absent.
- Indexing time: report model loading separately from document embedding/index construction.
- Query latency: warm-up first, then repeat a fixed query set; report median and p95, sample count and whether embedding is included (it should be for end-to-end semantic latency).

## Reproducibility
Record CPU, OS, thread settings, software versions, model revision, corpus hash, run command and date. Use same hardware and comparable conditions. Save raw per-query results and summary JSON under benchmarks. Report cold startup separately. For Phase 12, record the source fingerprint, index identity, cache mode, Git revision, memory measurement method, disk footprint and raw repeated samples. Avoid performance claims from unmeasured examples.

## Interpretation
Report wins and failures for every method by query category. A hybrid strategy is allowed to lose on conceptual queries even when it improves identifier retrieval. Synthetic data is small and potentially biased; results do not establish production accuracy or general model superiority. A public BEIR subset is an optional later validation, subject to licensing. GPU and memory measurements are out of core scope.
