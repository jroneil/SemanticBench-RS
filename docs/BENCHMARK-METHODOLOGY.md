# Benchmark methodology

Status: retrieval protocol and the Phase 09 identifier-aware hybrid comparison are defined; Chapter 4 records CPU embedding parity measurements and [Phase 09](09-identifier-aware-hybrid-retrieval.md) records measured hybrid results.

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

## Directory-source acceptance
The synthetic dataset and its frozen labels remain the benchmark source. Directory mode is a separate, configurable local collection and is not given synthetic benchmark ground truth automatically. A read-only acceptance run against an available project documentation directory may inspect returned source paths and passages qualitatively, but it must not copy the source documents into this repository or present the result as labeled retrieval accuracy. The exact directory, model cache, document/passage counts, startup index-build duration and query observations belong in [Phase 10](10-configurable-document-directory.md). Configuration and filesystem failures are reported explicitly and never fall back to the synthetic collection.

## Metrics
- Recall@k: relevant documents retrieved in top k divided by total labeled relevant documents; macro-average over answerable queries. Report k=5 and 10.
- MRR@10: mean reciprocal rank of first relevant result within top 10; zero when absent.
- Indexing time: report model loading separately from document embedding/index construction.
- Query latency: warm-up first, then repeat a fixed query set; report median and p95, sample count and whether embedding is included (it should be for end-to-end semantic latency).

## Reproducibility
Record CPU, OS, thread settings, software versions, model revision, corpus hash, run command and date. Use same hardware and comparable conditions. Save raw per-query results and summary JSON under benchmarks. Report cold startup separately. Avoid performance claims from unmeasured examples.

## Interpretation
Report wins and failures for every method by query category. A hybrid strategy is allowed to lose on conceptual queries even when it improves identifier retrieval. Synthetic data is small and potentially biased; results do not establish production accuracy or general model superiority. A public BEIR subset is an optional later validation, subject to licensing. GPU and memory measurements are out of core scope.
