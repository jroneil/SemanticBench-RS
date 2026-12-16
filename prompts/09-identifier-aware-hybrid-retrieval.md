# Phase 09 — Identifier-Aware Hybrid Retrieval

## Objective

Extend SemanticBench with a third retrieval strategy that combines semantic similarity, lexical matching, and exact identifier recognition.

The purpose is to demonstrate how different retrieval strategies address different classes of queries and reduce misleading results without concealing the limitations of embedding-based retrieval.

## 1. Preserve the Existing Baseline

- Preserve existing semantic search and BM25 behavior.
- Do not replace or modify the original ranking algorithms.
- Preserve existing benchmark results for comparison.
- Review the current architecture and documentation before implementation.

## 2. Implement Identifier-Aware Retrieval

Identify structured manufacturing references, including:

- Specification numbers: SPEC-482
- Part numbers: PX-482
- Equipment identifiers: G-204
- Document identifiers: CAL-002
- Compound references: CAL-SPEC-17

Implement case-insensitive exact identifier matching with appropriate token boundaries.

Do not confuse similar identifiers or partial numeric matches.

For identifier-only queries, distinguish between an exact match and an identifier not found in the indexed collection.

For mixed natural-language queries containing identifiers, preserve the identifier constraint while evaluating semantic relevance.

## 3. Implement Hybrid Retrieval

Introduce a separate hybrid retrieval strategy combining:

- Semantic similarity.
- BM25 lexical relevance.
- Exact identifier matching.

Evaluate Reciprocal Rank Fusion (RRF) as the initial ranking approach rather than directly combining incompatible raw scores.

Document the ranking strategy and its limitations.

Do not introduce arbitrary similarity thresholds without supporting benchmark evidence.

## 4. Extend the Next.js Interface

Add the following search options:

- Semantic
- BM25
- Hybrid
- Compare all three

Display:

- Ranked documents and passages.
- Retrieval method.
- Exact identifier match indicators.
- Ranking scores.
- Execution times.
- Result overlap.
- Explicit identifier-not-found messages where applicable.

Keep the original semantic results visible even when hybrid retrieval rejects an identifier mismatch.

Maintain the existing visual design.

## 5. Establish Benchmark Scenarios

Create repeatable tests covering:

| Query | Expected behavior |
|---|---|
| SPEC-482 | Exact specification match |
| SPEC-452 | Verify absence and report no exact match if absent |
| PX-482 | Exact part match |
| CAL-SPEC-17 | Exact compound identifier match |
| spec-482 | Case-insensitive identifier match |
| vendor sent us bad parts | Conceptual retrieval |
| equipment giving incorrect readings | Conceptual retrieval |
| calibration failure | Lexical and semantic retrieval |
| inspection requirements for SPEC-482 | Mixed identifier and conceptual retrieval |
| how to cook pasta | Unrelated-query behavior |

Verify expected results against the actual dataset before establishing benchmark ground truth.

Include negative tests for partial identifiers, similar numbers, and nonexistent references.

## 6. Measure and Compare

Evaluate all three retrieval strategies using:

- Recall@1, Recall@3 and Recall@5.
- Mean Reciprocal Rank.
- Exact identifier retrieval accuracy.
- False-positive retrieval for nonexistent identifiers.
- Query execution latency.

Separate identifier queries, conceptual queries, mixed queries, and unrelated queries in the reported results.

Do not assume hybrid retrieval will outperform semantic retrieval in every category.

## 7. Documentation

Create or update:

- `docs/09-identifier-aware-hybrid-retrieval.md`
- Hybrid retrieval architecture documentation.
- Benchmark methodology and results.
- README startup and testing instructions.

Provide complete executable instructions for:

- Starting the Rust backend.
- Configuring the Next.js `.env.local` file.
- Starting the frontend.
- Executing automated tests.
- Running benchmark comparisons.
- Manually reproducing the SPEC-452 and SPEC-482 experiments.

Explain the distinction between searching for meaning and searching for identity.

## 8. Acceptance Criteria

- Existing semantic and BM25 behavior remains unchanged.
- Hybrid retrieval operates as an independent strategy.
- Exact identifiers are correctly distinguished from similar identifiers.
- Nonexistent identifier queries do not produce misleading exact-match claims.
- All three strategies can be compared through the frontend.
- Automated tests and benchmarks are reproducible.
- Documentation contains actual measured results rather than assumed improvements.

## 9. Scope Restrictions

Do not introduce:

- LLM-generated answers.
- External inference APIs.
- Vector database infrastructure.
- Model fine-tuning.
- Unnecessary architectural complexity.

Keep inference local and CPU-compatible.

## 10. Closeout

Run relevant Rust and frontend tests, formatting, linting, and benchmarks.

Report:

- Files changed.
- Architectural decisions.
- Test results.
- Benchmark comparison.
- Observed improvements and regressions.
- Remaining limitations.
- Recommended next research phase.

Commit the completed implementation and documentation.
