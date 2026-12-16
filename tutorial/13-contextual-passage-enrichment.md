# Chapter 13: Contextual passage enrichment and tail balancing

**Chapter type:** guided implementation study. The completed Phase 13 implementation is in this checkout. The detailed configuration, experiment, costs and negative findings are in the [Phase 13 guide](../docs/13-contextual-passage-enrichment.md) and [Paper 04](../docs/whitepapers/04-contextual-passage-enrichment.md).

Run the commands in this chapter from the repository root unless a command says otherwise.

## Learning objectives

- Explain deterministic heading context and why semantic and BM25 inputs are separate.
- Explain pair-local tail balancing and its limits.
- Read the context-budget and source-only identifier contracts.
- Run the supplemental collection comparison and interpret trade-offs.
- Recognize that context can help some queries and hurt others.

## Prerequisites

Chapters 09–12, the cached model, the public supplemental dataset and the current backend. The public collection is [`datasets/contextual-enrichment`](../datasets/contextual-enrichment/README.md).

## Starting implementation state

Heading-aware chunking, persistent indexes and hybrid retrieval exist. Phase 13 changes optional retrieval inputs without changing the embedding model, BM25 parameters, RRF `k`, identifiers or source text. The synthetic demonstration and the Phase 11 directory default keep both transforms disabled.

## Concepts

Tail balancing moves only the boundary between the final two spans of one heading section when the final span is below a configurable minimum. It never merges sections or truncates source text. It requires heading-aware chunking; it is not a general postprocessor for a fixed window.

Semantic and BM25 context are computed independently from the document title and heading path. A semantic context might use title-plus-heading hierarchy while BM25 uses a shorter heading hierarchy. The selected prefix is budgeted in tokens and checked with the real tokenizer. The original passage remains `Passage.text`; the full semantic input, full BM25 input and diagnostic metadata are separate. The model sees the semantic input; BM25 indexes the BM25 input.

The identifier map continues to read document IDs, titles and original passage text. Heading context can make a reference visible to semantic or BM25 ranking, but it does not make it an exact source match. This is the context-only identifier distinction.

Context has costs. It increases embedding input tokens and persisted bytes, may increase BM25 length/frequency effects, and can increase duplicate-document occurrences. It does not preserve the same best configuration for semantic and hybrid retrieval. The directory default remains the Phase 11 baseline because the trade-offs are configuration- and query-dependent.

## Architecture and files

- [`backend/src/context.rs`](../backend/src/context.rs) — policies, token-budget validation, parsing and input assembly.
- [`backend/src/chunking.rs`](../backend/src/chunking.rs) — tail-balancing policy and heading-aware boundary logic.
- [`backend/src/source.rs`](../backend/src/source.rs) — directory environment settings and validation.
- [`backend/src/directory_index.rs`](../backend/src/directory_index.rs) — tail/context compatibility and schema metadata.
- [`backend/examples/evaluate_contextual_enrichment.rs`](../backend/examples/evaluate_contextual_enrichment.rs) — controlled A–F and secondary evaluation.

The public collection, labels and expected outputs are in [`datasets/contextual-enrichment`](../datasets/contextual-enrichment/README.md). The committed evidence is [chapter-13-contextual-enrichment.json](../benchmarks/chapter-13-contextual-enrichment.json), with the approved sanitized private acceptance in [benchmarks/chapter-13-raw/](../benchmarks/chapter-13-raw/README.md).

## Minimal context example

[`simple_contextual_enrichment.rs`](../backend/examples/simple_contextual_enrichment.rs) prints the original passage, heading hierarchy, semantic input, BM25 input, token-budget diagnostics and source-grounded identifier evidence for a small deterministic document. It uses the production passage builder and tokenizer but does not embed a passage or query.

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example simple_contextual_enrichment
```

Representative output:

```text
Context is deterministic heading metadata, not generative AI.
semantic policy: title-and-heading-hierarchy, budget 32 tokens
BM25 policy: heading-hierarchy, budget 16 tokens
...
passage: doc-valve-a-isolation:0
  original passage text: "### Close the valve\n\nClose the isolation valve before servicing Pump A.\n"
  heading path: ["Valve A isolation — VLV-310", "Close the valve"]
  semantic input: Some("Valve A isolation procedure > Valve A isolation — VLV-310 > Close the valve\n\n### Close the valve...")
  BM25 input: Some("Valve A isolation — VLV-310 > Close the valve\n\n### Close the valve...")
  source identifiers: []
  semantic-input identifiers: ["VLV-310"]
  BM25-input identifiers: ["VLV-310"]
context-only identifier observed: VLV-310
exact hybrid source evidence contains VLV-310: false
```

The prefix is assembled from the document title and heading path, not generated by an LLM. The original source passage remains unchanged. `VLV-310` is visible only in context, so it can affect semantic/BM25 ranking but is not exact source evidence for the hybrid identifier constraint. Context budgets are enforced with the real tokenizer; this example does not evaluate retrieval quality.

## Complete benchmark

[`evaluate_contextual_enrichment.rs`](../backend/examples/evaluate_contextual_enrichment.rs) is the complete standalone evaluation. It runs configurations A (baseline), B (tail only), C (semantic context), D (BM25 context), E (both contexts) and F (combined), plus a secondary policy comparison. It uses the public collections, validates labels before indexing and writes an explicit output path.

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_contextual_enrichment -- \
  --output /tmp/chapter-13-contextual-enrichment.json
```

The benchmark is the full A–F evidence harness. The minimal example above isolates one passage and the input separation for teaching; the integrated application is the executable example for trying one configuration interactively. Do not distribute the raw private evidence or add private source text to a custom run.

## Explanation of the example

The harness holds the model, documents, queries and labels constant while changing only the passage-boundary and context settings. It builds isolated persistent indexes and records document-level and passage-level recall/MRR, procedural completeness, identifier evidence, duplicate counts, token and byte costs, and query-level results. The public artifact preserves both improvements and regressions.

Representative public observations from Paper 04:

- Configuration F raised semantic passage MRR from 0.714 to 0.789, BM25 from 0.798 to 0.899 and hybrid from 0.724 to 0.842 on the eight-document, 33-query supplemental collection.
- Configurations C and E reached a higher semantic MRR of 0.804, showing that the best semantic and hybrid configurations need not match.
- F raised hybrid top-five procedural completeness from 0.800 to 1.000.
- Context increased duplicate-document occurrences and embedding input tokens.
- A sanitized private acceptance improved some cases but had an unresolved stock-count regression.

These are specific measurements, not a universal recommendation. The public collection is small and the labels are not independently cross-annotated.

## Progressive walkthrough

1. Read the A–F definitions in the Phase 13 guide. Note that every configuration starts from heading-aware 128/0.
2. Run the public evaluation to a temporary output. Inspect `primary_experiments`, `secondary_experiments`, the procedural completeness fields and the duplicate/cost fields.
3. Start the backend with one configuration, for example semantic title/hierarchy context at a 48-token budget:

   ```sh
   DOCUMENT_SOURCE=directory \
   DOCUMENT_ROOT=datasets/contextual-enrichment/docs \
   DATASET_NAME=contextual-enrichment-v1 \
   DOCUMENT_CHUNK_STRATEGY=heading \
   DOCUMENT_CHUNK_TOKENS=128 \
   DOCUMENT_CHUNK_OVERLAP=0 \
   DOCUMENT_TAIL_BALANCING=true \
   DOCUMENT_MINIMUM_TAIL_TOKENS=32 \
   DOCUMENT_SEMANTIC_CONTEXT=title-and-heading-hierarchy \
   DOCUMENT_SEMANTIC_CONTEXT_TOKENS=48 \
   DOCUMENT_BM25_CONTEXT=current-heading \
   DOCUMENT_BM25_CONTEXT_TOKENS=32 \
   DIRECTORY_INDEX_DIR=/tmp/semanticbench-context-tutorial-cache \
   cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
   ```

4. Inspect a result's `passage_text` and `passage_metadata`. The original passage text and the semantic/BM25 inputs are separate.
5. Search for a context-only identifier. Compare exact hybrid behavior with semantic/BM25 visibility.
6. Return to the disabled defaults (`DOCUMENT_TAIL_BALANCING=false`, both contexts `none`) and verify the baseline.

## Complete commands

```sh
curl -sS http://127.0.0.1:8080/api/info | jq '{chunking,tail_balancing,context_enrichment,context_statistics,passage_transform_version}'
curl -sS -X POST http://127.0.0.1:8080/api/search/compare-all \
  -H 'content-type: application/json' \
  -d '{"query":"Which approval is required for receipt RCV-204?","top_k":5}' | jq .
```

The [API reference](../docs/API.md) lists the response fields. Use the cache directory and source names from your own temporary configuration; do not use private paths in examples.

## Expected output

- `/api/info` reports the active tail/context settings, context statistics and passage-transform version.
- A result's `passage_metadata` can contain `semantic_input`, `bm25_input`, context diagnostics and `tail_balanced`.
- Changing a context or tail setting changes the compatibility identity and creates a different cache entry.
- The benchmark writes per-configuration and per-query results, including negative findings.

## Integration

Context is a deterministic transformation before embedding and BM25. The original source passage and identifier map remain unchanged. The cache identity includes the context/tail settings, so a different configuration does not silently load the old vectors. The frontend exposes the active settings and retrieval-context inspection. The default remains disabled for both transforms.

## Testing instructions

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test contextual_enrichment
```

The tests cover disabled parity with Phase 11, short-tail rebalancing, naturally short sections, source content and line ranges, separate semantic/BM25 metadata, budget enforcement, source-grounded identifiers, context-only identifier visibility and compatibility invalidation. The full test suite also covers the configured API and source settings.

## Experimental observations

The controlled A–F comparison is the primary evidence. The secondary policy comparison shows that title-plus-hierarchy is not automatically equivalent to full hierarchy. The sanitized private acceptance is exploratory, unlabeled and limited to six query categories. Its stock-count direct-source row was corrected from `2→2` to `2→null` against the raw evidence during Phase 13A; the negative finding is stronger than the original guide wording.

## Troubleshooting

- **The context example cannot load the tokenizer.** Set `HF_HOME` to the cached pinned model and use `HF_HUB_OFFLINE=1` with a populated cache. The example does not embed; it loads the tokenizer for the demonstration.
- **The wrong directory is read.** Export `DOCUMENT_SOURCE`, `DOCUMENT_ROOT`, `DATASET_NAME` and a temporary `DIRECTORY_INDEX_DIR` in the shell that starts the integrated application. A missing root fails rather than falling back to synthetic data.
- **Changing context or tail balancing invalidates the cache.** Those settings are part of compatibility; the old cache is not reused. Start `auto`/`rebuild` with a new temporary cache or read `last_index_operation.fallback_reason`; `cache-only` refuses.
- **A context-only identifier is not exact.** Heading context can affect semantic and BM25 ranking, but the hybrid identifier map reads only document ID, title and original passage text. `VLV-310` in a heading is not an exact match unless it also occurs in that source evidence.
- **Semantic and BM25 results differ after context.** Context policies and budgets are independent, and the two retrieval methods rank different signals. Compare ranks and costs, not raw score magnitudes.
- **The benchmark is slow or the model is offline.** The full A–F harness loads the model and builds several temporary indexes; the minimal example is much smaller. Use [RUN-AND-TEST](../docs/RUN-AND-TEST.md#j-troubleshooting) for environment details.

## Known limitations

- Small public collection and authored labels.
- Context can increase cost, duplicate results and length normalization effects.
- The best configuration differs by method and query set.
- The private acceptance is not a public reproduction or a labeled benchmark.
- Tail balancing requires heading-aware chunking and never merges sections.
- No generative answer evaluation; context enriches retrieval inputs, not answers.

## Reader exercises

1. Compare two configurations with the same tail setting but different semantic context policies.
2. Find a query where F improves over A and a query where it regresses.
3. Explain why a context-only identifier is not an exact hybrid match.
4. Measure the token/byte change for one document under semantic context.
5. Propose a query type where full hierarchy might be better than title-plus-hierarchy.

## Related AI development prompts

- [Phase 13 implementation prompt](../prompts/13-contextual-passage-enrichment.md)
- [Phase 13A research prompt](../prompts/13a-contextual-passage-enrichment-whitepaper.md)

## Related white papers

- [Paper 04 — Beyond Token Boundaries](../docs/whitepapers/04-contextual-passage-enrichment.md)
- [Paper 00 — AI Where It Matters](../docs/whitepapers/00-ai-where-it-matters.md)

## Summary

Context and tail balancing are optional deterministic changes to what the model and BM25 see. They can improve particular retrieval cases but are not universally beneficial. The project keeps the original passage, separates semantic and lexical inputs, preserves source-only identifier grounding and leaves the defaults disabled.

## Next

[Chapter 14 — Incremental document indexing and computational reuse](14-incremental-document-indexing.md)

## Chapter navigation

**Previous:** [Chapter 12 — Persistent directory indexes and performance](12-persistent-directory-indexes-and-performance.md) · **Tutorial index:** [tutorial/README.md](README.md) · **Next:** [Chapter 14 — Incremental document indexing](14-incremental-document-indexing.md)
