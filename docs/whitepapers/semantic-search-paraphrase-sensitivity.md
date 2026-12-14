# Numerical Parity Does Not Guarantee Retrieval Accuracy

## An exploratory study of local semantic document search using Rust, Candle and MiniLM

**Project:** SemanticBench-RS  
**Date:** December 14, 2026  
**Status:** Preliminary technical white paper — Chapters 4–5

## Abstract

Semantic search can retrieve documents using natural-language queries without a generative large language model or external inference service. This study examines a native Rust implementation of sentence-transformer inference and document retrieval using a synthetic manufacturing corpus. The implementation achieved close numerical agreement with a Python Sentence Transformers reference, including exact tokenization agreement and a maximum embedding component difference of approximately 2.12 × 10⁻⁷. However, two queries expressing a similar supplier-quality problem produced substantially different retrieval rankings. The most directly applicable supplier rejection procedure ranked first for one query and fell outside the top five for the other. These observations illustrate the distinction between implementation correctness and retrieval effectiveness, and motivate controlled comparisons of semantic, lexical and hybrid retrieval.

## 1. Background and objective

Manufacturing personnel may describe a problem in everyday language rather than using the formal terminology of a quality management system. A document search engine should ideally locate relevant procedures even when the operator does not know their titles or exact vocabulary.

SemanticBench-RS explores whether this capability can be delivered using a small pretrained embedding model running locally on a CPU. The system retrieves existing source passages rather than generating answers. No generative LLM, remote inference API, GPU or database server is required for the demonstrated implementation. The embedding model itself is a machine-learning model; this is not a system without AI in the broader sense.

The investigation addresses two separate questions:

1. Does the Rust inference implementation reproduce the Python reference numerically?
2. Does the resulting search engine retrieve the most relevant documents when users express similar intent using different words?

## 2. Experimental configuration

| Property | Configuration |
|---|---|
| Model | `sentence-transformers/all-MiniLM-L6-v2` |
| Pinned revision | `1110a243fdf4706b3f48f1d95db1a4f5529b4d41` |
| Rust inference | Candle 0.11.1, CPU, float32 |
| Python reference | Sentence Transformers 6.3.0, PyTorch 2.15.0+cpu |
| Environment | Linux x86_64, optimized Rust release build |
| Workstation | Dell Precision 5820 Tower |
| Corpus | 48 synthetic manufacturing documents |
| Indexed passages | 48 |
| Embedding dimensions | 384 |
| Retrieval | Exact linear scan using dot products of normalized embeddings |
| Index | Persistent JSON, 237,293 bytes |
| Returned results | Top five passages per query |

The model and dependencies were cached locally. Search commands were executed with `HF_HUB_OFFLINE=1`. The documents are fictional educational examples, not approved manufacturing procedures. The corpus contains one passage per document; these experiments do not establish long-document retrieval quality.

## 3. Inference verification

Chapter 4 compared nine reference inputs, covering ordinary sentences, duplicates, Unicode, empty input and truncation. The release-mode report recorded the following results.

| Metric | Acceptance criterion | Observed |
|---|---:|---:|
| Token IDs | Exact | Exact |
| Attention masks | Exact | Exact |
| Maximum embedding component difference | ≤ 1 × 10⁻⁴ | 2.1234 × 10⁻⁷ |
| Mean absolute component difference | Report only | 3.6218 × 10⁻⁸ |
| Root mean square error | Report only | 4.6877 × 10⁻⁸ |
| Maximum similarity matrix difference | ≤ 1 × 10⁻⁴ | 4.7684 × 10⁻⁷ |
| Minimum corresponding vector cosine | ≥ 0.99999 | 0.9999999999989302 |
| Maximum observed norm deviation | ≤ 1 × 10⁻⁵ | 8.9645 × 10⁻⁸ |

All reported release-mode gates passed. Across 3,456 embedding components, the largest difference was approximately 471 times smaller than the permitted maximum. This is strong evidence of numerical parity for the tested inputs, not a proof of equivalence for every possible input or platform. Debug-mode and full regression-suite evidence are outside the scope of this paper.

## 4. Retrieval experiments

Three interactive searches were performed against the same persistent index. The first illustrates successful retrieval; the second and third explore sensitivity to phrasing. Relevance interpretations below are qualitative engineering judgments, not independently validated relevance labels.

### 4.1 Equipment giving incorrect readings

| Rank | Document | Cosine similarity |
|---:|---|---:|
| 1 | CAL-002 — Calibration Failure Procedure | 0.5777 |
| 2 | CAL-001 — Out-of-Tolerance Instrument Disposition | 0.5020 |
| 3 | CAL-004 — Thermometer Calibration | 0.3965 |
| 4 | MNT-003 — Conveyor Belt Alignment | 0.3924 |
| 5 | RCV-001 — Material Receiving Check | 0.3663 |

The first two results directly address unreliable measurement and calibration failure. In particular, CAL-001 uses the phrase “a gauge produces unreliable measurements,” illustrating retrieval despite different vocabulary. Lower-ranked results are less directly applicable.

### 4.2 How to handle defective incoming material

| Rank | Document | Cosine similarity |
|---:|---|---:|
| 1 | SUP-004 — Supplier Material Rejection | 0.5229 |
| 2 | NCR-004 — Rework Authorization | 0.4970 |
| 3 | CAPA-001 — Corrective Action Root Cause | 0.4504 |
| 4 | SUP-001 — Supplier Quality Review | 0.4323 |
| 5 | NCR-003 — Scrap Disposition | 0.4292 |

The top result instructs the reader to notify the supplier of rejected incoming material and provide the nonconformance identifier and affected lot numbers. The remaining results concern related quality workflows, although they are not necessarily the correct next action for a particular incident.

### 4.3 Vendor sent us bad parts

| Rank | Document | Cosine similarity |
|---:|---|---:|
| 1 | NCR-004 — Rework Authorization | 0.5115 |
| 2 | QIN-002 — Final Visual Inspection | 0.5094 |
| 3 | RCV-001 — Material Receiving Check | 0.4908 |
| 4 | RCV-004 — Damaged Delivery | 0.4689 |
| 5 | SUP-001 — Supplier Quality Review | 0.4579 |

This informal description of a similar supplier-quality problem produced a different ranking. SUP-004 was absent from the top five. Rework and final inspection were ranked above receiving and supplier-quality documents. Although these results are related to defective parts, the top result does not directly address supplier rejection.

## 5. Analysis: sensitivity to paraphrasing

| Document | Formal query rank | Informal query rank |
|---|---:|---:|
| SUP-004 | 1 | Outside top 5 |
| NCR-004 | 2 | 1 |
| CAPA-001 | 3 | Outside top 5 |
| SUP-001 | 4 | 5 |
| NCR-003 | 5 | Outside top 5 |
| QIN-002 | Outside top 5 | 2 |
| RCV-001 | Outside top 5 | 3 |
| RCV-004 | Outside top 5 | 4 |

Only two of the five returned document IDs overlap. The top-five set overlap is 40%, and the Jaccard similarity is 2/8 = 0.25. If SUP-004 is provisionally treated as the single target document, its hit@5 changes from 1 to 0. This is an illustrative target-specific measure, not a formal corpus-wide relevance metric.

The informal query also omits the explicit request for handling instructions. Therefore, the two queries are not strictly equivalent, and the experiment cannot isolate vocabulary changes from differences in expressed intent. It nevertheless demonstrates a practical risk: users describing similar operational problems can receive different document recommendations.

The observed behavior is not evidence of a Rust inference defect. The parity experiment and retrieval experiment measure different properties. The former establishes agreement with a reference implementation; the latter depends on the model, indexed text, query phrasing and ranking strategy. The experiments do not isolate which of these factors caused the observed ranking change.

Cosine similarity is not a probability of relevance. The score of 0.5115 for Rework Authorization does not mean a 51.15% likelihood of correctness. A high relative rank likewise does not establish that a procedure is authorized or applicable.

## 6. Preliminary performance observations

| Query | Model load (ms) | Query embedding (ms) | Ranking (ms) | Embedding + ranking (ms) |
|---|---:|---:|---:|---:|
| Equipment giving incorrect readings | 108.69 | 55.21 | 0.06 | 55.27 |
| How to handle defective incoming material | 132.95 | 78.90 | 0.06 | 78.96 |
| Vendor sent us bad parts | 139.06 | 81.72 | 0.07 | 81.79 |

A separate rebuild loaded the model in 121.67 ms and created the 48-passage index in 636.65 ms. The persisted index was 237,293 bytes. A build request against an existing index was rejected as designed, requiring an explicit rebuild.

The measured ranking operation was much faster than query embedding for this small corpus. Keeping the model and index resident in a future service could avoid repeated startup costs. The sums above exclude index loading, validation, process startup, request handling and other overhead; they are not measured service response times. These single-run observations do not establish throughput, latency distributions or scaling behavior.

## 7. Proposed next experiments

The following are hypotheses and proposed work, not implemented or demonstrated improvements:

- **Lexical baseline (BM25):** Compare exact terminology, identifiers and part-number retrieval against semantic search using the same corpus.
- **Hybrid retrieval:** Evaluate rank fusion of lexical and semantic results. Neither method is assumed to win universally.
- **Metadata enrichment:** Compare passage-only embeddings with title-plus-passage embeddings and controlled domain terminology enrichment.
- **Alternative models:** Compare MiniLM with suitable BGE or E5 variants under their documented input conventions and equivalent evaluation conditions.
- **Paraphrase robustness:** Create multiple independently labeled phrasings of the same operational intent, including informal language and explicit requests for action.
- **No-answer behavior:** Evaluate unrelated and ambiguous queries rather than assuming the nearest document is relevant.

Freeze the existing corpus and relevance labels for baseline comparisons. Add new queries in a versioned evaluation set, assign relevance before inspecting rankings where possible, and keep tuning queries separate from held-out evaluation queries. Measure Recall@k, MRR and, if graded relevance labels are available, nDCG. Report results by query category as well as aggregate metrics. Record model loading, indexing, warm query latency and ranking separately, using repeated runs and larger corpora.

## 8. Operational implications

Local semantic retrieval could help operators locate work instructions, calibration procedures, nonconformance records and supplier-quality documents without knowing formal document titles. A locally hosted implementation also avoids sending queries and document text to an external inference service.

However, retrieval is not authorization or procedural decision-making. A production manufacturing system would need document revision and release controls, access enforcement, traceable source references and appropriate handling of ambiguous or irrelevant results. A returned rework procedure must not be interpreted as permission to rework rejected material. The user should be able to inspect the actual approved source document and its applicability.

## 9. Limitations

This is an exploratory study using 48 short synthetic documents, three interactive queries, one embedding model and one workstation. No formal relevance assessment, repeated timing study, large-corpus evaluation or comparative BM25 experiment has been completed for these observations. The query pair is similar but not strictly intent-equivalent. The results cannot establish production accuracy, comparative model superiority or statistical significance. The paper records the observed top-five results only; the exact rank of omitted documents is unknown.

## 10. Conclusion

SemanticBench-RS demonstrates that a small pretrained model can support useful local document retrieval through native Rust inference, without a generative LLM or remote inference service. The release-mode parity evidence provides a strong foundation for trusting the implementation on the tested inputs. The retrieval experiments reveal a separate challenge: numerically correct embeddings can still produce materially different rankings for similar user problems.

The next engineering task is therefore not simply to optimize inference, but to evaluate retrieval quality systematically. Preserving unsuccessful searches alongside successful ones makes the project a more useful reproducible study of search behavior.

## Evidence and reproduction

Project repository: https://github.com/jroneil/SemanticBench-RS

Relevant repository materials:

- `tutorial/05-semantic-document-search.md`
- `backend/examples/semantic_search.rs`
- `backend/src/search.rs`
- `datasets/manufacturing/documents.json`
- `datasets/manufacturing/queries.json`
- `benchmarks/chapter-05-observations.json` (earlier tutorial observations, distinct from the interactive measurements in this paper)
- Chapter 4 release parity report (`parity-release.json`, supplied for this study; repository location not verified)
- Interactive terminal outputs supplied on December 14, 2026 (source of the three query rankings and rebuild timing in this paper)

From the repository root, after caching the pinned model and building the release example:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
HF_HUB_OFFLINE=1 cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example semantic_search -- rebuild

for query in \
  'equipment giving incorrect readings' \
  'how to handle defective incoming material' \
  'vendor sent us bad parts'; do
  HF_HUB_OFFLINE=1 backend/target/release/examples/semantic_search \
    search "$query" --top-k 5
done
```

The rebuild command explicitly replaces the generated index. Results may vary with model, corpus, implementation or platform changes. Preserve the exact experimental configuration when comparing runs.
