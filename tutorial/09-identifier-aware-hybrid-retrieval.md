# Chapter 9: Identifier-aware hybrid retrieval and evaluation

**Chapter type:** guided implementation study. The completed Phase 09 implementation is already in this checkout. This chapter teaches that implementation; it is not a from-scratch build tutorial. The detailed design and historical measurements are in the [Phase 09 guide](../docs/09-identifier-aware-hybrid-retrieval.md).

Run the commands in this chapter from the repository root unless a command says otherwise.

## Learning objectives

- Explain why a semantic score and a lexical score answer different questions.
- Explain reciprocal rank fusion (RRF) and the role of the exact-identifier constraint.
- Read the hybrid code and identify where each ranking method contributes.
- Reproduce the synthetic hybrid comparison and interpret its metrics.
- State the limits of an 18-query comparison.

## Prerequisites

Chapter 08, the completed synthetic indexes, the cached embedding model, and the ability to run the backend. No new model, database or frontend is required.

## Starting implementation state

The synthetic demonstration, semantic search and BM25 search from Chapters 05–07 are complete. The current application already contains the Phase 09 hybrid path, plus later directory, persistence and incremental features. For the historical Phase 09 code and evidence, use the Phase 09 implementation/evidence revisions recorded in the [Phase 09 guide](../docs/09-identifier-aware-hybrid-retrieval.md).

## Concepts

Semantic retrieval embeds passages and a query and compares vectors. BM25 uses term frequency, inverse document frequency and length normalization. Both return ranked lists, but their scores are not comparable: cosine similarity is a geometric comparison, while BM25 is a statistical lexical score. Hybrid retrieval therefore fuses ranks rather than adding raw scores.

SemanticBench-RS uses reciprocal rank fusion with `k = 60`. For a passage at rank `r` in one method, the contribution is `1 / (k + r)`. The contributions from semantic and BM25 are summed. A higher RRF score means the passage was ranked well by the contributing methods. The project does not tune `k` for the synthetic collection and does not claim that 60 is universally optimal.

A second mechanism handles exact references. The in-memory identifier map is built from document IDs, titles and original passage text. When a query contains recognized identifiers, the hybrid layer treats an exact source match as a hard eligibility constraint. An identifier-only query either finds exact matches or reports that the reference is absent. A query that contains an identifier and other words keeps the constraint while ranking the eligible passages.

Identifier recognition is intentionally narrow: ASCII alphanumeric segments, hyphen-separated, starting with an ASCII letter and containing a digit. `SPEC-482`, `spec-482` and `(SPEC-482)` are recognized; `SPEC-4820` and `SPEC-48` are different identifiers, not partial matches for `SPEC-482`; `éSPEC-482` and `SPEC-482é` are not recognized because adjacent Unicode alphanumeric characters form one invalid candidate. Ordinary lexical queries such as `vendor sent us bad parts` and conceptual queries such as `equipment giving incorrect readings` contain no identifier. Identifier-like text without a digit, such as `Out-of-Tolerance`, is ordinary text. A reference that exists only in heading context is visible to semantic/BM25 inputs but is not exact source evidence.

The distinction between a source identifier and a context-inherited identifier matters. A heading such as `RCV-204` can make a passage visible to BM25 or semantic search through enriched context, but the exact map reads source evidence. Contextual identifiers are not silently promoted to exact matches.

## Architecture and files

The relevant runtime files are:

- [`backend/src/hybrid.rs`](../backend/src/hybrid.rs) — identifier extraction, RRF and hybrid result structures.
- [`backend/src/search.rs`](../backend/src/search.rs) — semantic ranking and the semantic/BM25 passage contract.
- [`backend/src/bm25.rs`](../backend/src/bm25.rs) — BM25 scoring.
- [`backend/src/api/mod.rs`](../backend/src/api/mod.rs) — `/api/search/hybrid` and `/api/search/compare-all`.

The Phase 09 evidence and evaluation live in:

- [Phase 09 guide](../docs/09-identifier-aware-hybrid-retrieval.md)
- [Phase 09 benchmark artifact](../benchmarks/chapter-09-comparison.json)
- [Hybrid benchmark example](../backend/examples/benchmark_hybrid.rs)
- [Synthetic dataset](../datasets/manufacturing/README.md)

## Minimal example

[`simple_hybrid.rs`](../backend/examples/simple_hybrid.rs) is a small, hand-checkable illustration that requires no model or benchmark. It supplies two ranked lists, computes the application's RRF formula (`RRF_K = 60`), and builds the real source-only `HybridIndex` over three tiny passages to distinguish fusion from exact-identifier eligibility.

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example simple_hybrid
```

Representative output:

```text
RRF k = 60
semantic order: A > B > C
lexical order:  B > A > D
item  semantic_rank  lexical_rank  RRF score
A                 1             2  0.032522475
B                 2             1  0.032522475
C                 3          none  0.015873016
D              none             3  0.015873016
fusion order: A > B > C > D
...
recognized identifiers: SPEC-482
query mode: identifier_only
exact identifier matches: A, B
missing identifier query SPEC-452 found: false
```

The source is short enough to check by hand: A and B each receive two contributions because they appear in both lists; C and D receive one each. A sorts before B and C before D by the deterministic rank tie-break. The example uses `RRF_K` and the real `HybridIndex`; the full application's `hybrid::search` computes the semantic and BM25 input ranks with the model and BM25 and applies the same source-only identifier map. The example supplies its lists and does not run the model, BM25 or the benchmark. The identifier filter is separate from the RRF score: fusion never creates a match, and context-only text is not source evidence.

## Complete benchmark

The complete standalone hybrid evaluation is [`backend/examples/benchmark_hybrid.rs`](../backend/examples/benchmark_hybrid.rs). It builds the synthetic semantic and BM25 indexes, runs the fixed query set and writes `benchmarks/chapter-09-comparison.json`.

> The example writes the committed benchmark path. Run it on an isolated working copy or restore the artifact afterward. Do not use this command to overwrite the historical evidence in the main checkout.

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example benchmark_hybrid
```

The benchmark is the larger evidence harness. It exercises the full model, semantic search, BM25, hybrid retrieval, labels, timings and the 18-query comparison; it is not the minimal hand-checkable example.

## Explanation of the example

The harness uses the same synthetic corpus, model, passage text and labels for semantic, BM25 and hybrid. The identifier outcomes are checked separately. The example's useful observations are the relative ranks and the identifier state, not a claim that one score scale is better than another.

Representative observed output from the current checkout:

```text
bm25:    recall@1 0.6818; recall@3 0.7727; recall@5 0.7727; MRR@10 0.7727
hybrid:  recall@1 0.8636; recall@3 0.8636; recall@5 0.9394; MRR@10 0.9318
semantic: recall@1 0.5909; recall@3 0.8485; recall@5 0.8485; MRR@10 0.7273
```

These are 18-query observations on the small synthetic collection. The Phase 09 guide records identifier accuracy and false-positive/false-negative behavior. The current harness does not prove that hybrid retrieval is always better.

## Progressive walkthrough

1. Read `RRF_K` and the fusion loop in `hybrid.rs`. The two contributions are added to the same passage; the score is not an average of raw semantic and BM25 scores.
2. Read `IdentifierInfo` and the identifier extraction path. Confirm that the query's identifiers and the map's source evidence determine the exact-match state.
3. Start the default application as described in the [root README](../README.md). Open the interface and choose **Compare all three**.
4. Search `SPEC-482`. The hybrid result should show the exact identifier badge while semantic and BM25 results remain visible.
5. Search `SPEC-452`. The hybrid column should report that the identifier is absent; semantic results should remain visible.
6. Compare the overlap summary and per-method ranks. A result can be relevant to semantic retrieval and absent from BM25; the hybrid RRF score reflects the ranks that exist.

The source-only identifier contract is visible in the API response's `identifier` object: mode, identifiers, found state and message. The UI displays it without hiding the semantic results.

## Complete commands

```sh
# Backend, with the cached model and synthetic indexes.
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench

# Search requests.
curl -sS http://127.0.0.1:8080/api/health
curl -sS -X POST http://127.0.0.1:8080/api/search/hybrid \
  -H 'content-type: application/json' \
  -d '{"query":"SPEC-482","top_k":5}' | jq .
curl -sS -X POST http://127.0.0.1:8080/api/search/compare-all \
  -H 'content-type: application/json' \
  -d '{"query":"vendor sent us bad parts","top_k":5}' | jq .
```

The API request body permits only `query` and `top_k`; the top-k range is 1–50 and the query limit is 2048 UTF-8 bytes. See the [API reference](../docs/API.md).

## Expected output

- `/api/health` returns the three readiness booleans and `status: "ok"`.
- Hybrid search returns semantic and BM25 component ranks, an RRF score, `identifier_match`, and the identifier object.
- The missing-identifier query keeps semantic results visible and reports the absence in the hybrid column.
- The benchmark prints the three recall/MRR summaries and writes a report.

## Integration

Hybrid retrieval is used by `/api/search/hybrid` and `/api/search/compare-all`. The comparison workspace uses the exact identifier state to show or hide the hybrid column's exact-match badge. Later phases add directory configuration, persistence and incremental indexing; those changes do not alter the RRF algorithm, the identifier map's source-only contract or the ranking parameters.

## Testing instructions

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test hybrid
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test api
```

The hybrid unit tests cover identifier extraction and ranking behavior. The API tests cover the real endpoints, including the missing-identifier path. The comparison metrics are recorded in the Phase 09 artifact; the tests do not replace the labeled evaluation.

## Troubleshooting

- **No exact match for a visible reference.** Check whether the reference is in the original source passage or only in heading context. The exact map is source-only.
- **Semantic results disappear in the hybrid column.** They are still present in the separate semantic response; the hybrid constraint is intentionally hard.
- **The benchmark example does not run offline.** Ensure `HF_HOME` points at the cached model and `HF_HUB_OFFLINE=1` is set. The first model download requires network access. `simple_hybrid` needs no model or network.
- **A Unicode-adjacent reference is not recognized.** `éSPEC-482` and `SPEC-482é` are one invalid candidate under the preserved ASCII identifier policy; use an ASCII boundary or an ordinary lexical query. This is documented behavior, not a hidden normalization rule.
- **A context-only reference is not an exact match.** The exact map reads document IDs, titles and original passage text. Heading context is not source evidence.
- **A query is rejected.** Check that `top_k` is 1–50, the query is not empty, and the request contains only allowed fields.

## Experimental observations

The Phase 09 comparison changed the identification of exact evidence, not the underlying embedding model. The small query set is dominated by the synthetic corpus. The Phase 09 guide reports the measured trade-off and does not present the RRF parameters as tuned. A negative identifier case is useful, but it is not a general evaluation of entity extraction.

## Known limitations

- 18 synthetic queries are not a representative retrieval benchmark.
- The identifier extractor recognizes configured patterns; it is not a general-purpose entity recognizer.
- The identifier map is source-only; a reference that appears only in generated context is not an exact match.
- Hybrid does not guarantee better results for every query or collection.
- The minimal example supplies its own ranked lists; it is a teaching aid, not the full model/BM25 application path or the benchmark harness.

## Reader exercises

1. Run the hybrid benchmark on an isolated copy and compare its summary with the committed Phase 09 artifact.
2. Search `SPEC-482` and `SPEC-452` in the application. Explain the difference in the identifier object.
3. Inspect a result's semantic rank, BM25 rank and RRF score. Recompute the RRF contribution by hand.
4. Change a query's wording while keeping the identifier. Does the eligible set change?
5. Identify a query where semantic and BM25 disagree. Which evidence would help a user interpret the hybrid result?

## Related AI development prompt

[Phase 09 prompt](../prompts/09-identifier-aware-hybrid-retrieval.md) — present as restored content supplied by the product owner. The independent Phase 15 audit at `b16060d` found the committed file empty (SB-AUD-002). Historical provenance of the restored text is not independently verified; this chapter does not claim it is an authenticated original.

## Related white papers

- [Paper 00 — AI Where It Matters](../docs/whitepapers/00-ai-where-it-matters.md)
- [Paper 02 — Document Structure and Chunking Strategy](../docs/whitepapers/02-document-structure-and-chunking-strategy.md) — includes the Phase 09 comparison as background.

## Summary

Hybrid retrieval combines semantic and lexical ranks and makes exact identifiers a hard constraint. It is a deterministic layer around two fallible retrieval methods. The current implementation preserves the source-only identifier contract and the `k=60` RRF parameters.

## Next

[Chapter 10 — Configurable local document directories](10-configurable-document-directory.md)

## Chapter navigation

**Previous:** [Chapter 8 — Next.js search interface](08-nextjs-search-interface.md) · **Tutorial index:** [tutorial/README.md](README.md) · **Next:** [Chapter 10 — Configurable local document directories](10-configurable-document-directory.md)
