# Benchmark methodology

Status: retrieval protocol proposed; Chapter 4 records CPU embedding parity measurements.

## Corpus and judgments
Start with roughly 50–100 synthetic manufacturing documents and 20–30 labeled queries (targets, not required counts). Include exact identifiers, ordinary keyword questions, low-overlap paraphrases, multiple relevant documents and distractors. Review relevance labels independently of search output; freeze corpus and labels before evaluation. Keep any tuning queries separate from final evaluation. Use only publishable data. No-answer queries are reported separately, not included in recall/MRR denominators.

## Correctness before performance
Generate reference embeddings with pinned Python sentence-transformers, model revision and preprocessing settings. Compare Rust token IDs, masks, dimensions, finite values, normalized vector norms, cosine agreement and component errors. Chapter 4 uses stricter FP32 CPU gates: cosine agreement >= 0.99999, maximum absolute component error <= 0.0001, similarity-matrix difference <= 0.0001, and norm deviation <= 0.00001. Token IDs and masks must match exactly. Never relax tolerances silently. Test batch padding and truncation. Compare rankings with stable tie handling; inspect near ties separately.

## Retrieval protocol
Use identical document text and retrieval units for BM25 and semantic search. Record tokenizer/analyzer settings, model preprocessing, k and tie-breaking. Use stable document IDs. Do not compare raw scores across methods. Avoid tuning on final labels.

## Metrics
- Recall@k: relevant documents retrieved in top k divided by total labeled relevant documents; macro-average over answerable queries. Report k=5 and 10.
- MRR@10: mean reciprocal rank of first relevant result within top 10; zero when absent.
- Indexing time: report model loading separately from document embedding/index construction.
- Query latency: warm-up first, then repeat a fixed query set; report median and p95, sample count and whether embedding is included (it should be for end-to-end semantic latency).

## Reproducibility
Record CPU, OS, thread settings, software versions, model revision, corpus hash, run command and date. Use same hardware and comparable conditions. Save raw per-query results and summary JSON under benchmarks. Report cold startup separately. Avoid performance claims from unmeasured examples.

## Interpretation
Report wins and failures for both methods by query category. Synthetic data is small and potentially biased; results do not establish production accuracy or general model superiority. A public BEIR subset is an optional later validation, subject to licensing. GPU and memory measurements are out of core scope.
