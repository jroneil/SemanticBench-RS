# Chapter 11: Heading-aware document chunking

**Chapter type:** guided implementation study. The completed Phase 11 implementation is in this checkout. The detailed design, labeled experiment and limitations are in the [Phase 11 guide](../docs/11-heading-aware-chunking.md) and [Paper 02](../docs/whitepapers/02-document-structure-and-chunking-strategy.md).

## Learning objectives

- Explain why passage boundaries change retrieval.
- Compare fixed-token and heading-aware chunking.
- Explain token count, overlap and the 254-content-token limit.
- Run an executable chunking example and inspect its provenance.
- Interpret the controlled chunking results without treating them as universal.

## Prerequisites

Chapters 05–10, the cached model and a public directory collection. The public fixture is [`datasets/chunking`](../datasets/chunking/README.md).

## Starting implementation state

The synthetic demonstration uses fixed-token windows with 128 content tokens and 16 overlap. Phase 10 added a directory loader. The current checkout also contains the later heading default, cache and context features. This chapter studies the Phase 11 chunking implementation; later chapters cover persistence and context.

## Concepts

A document must be divided because the model has a bounded input window. The current model accepts 256 tokens including special tokens, so the maximum content budget is 254. Chunking is therefore not optional; the boundary policy is a design choice.

The synthetic demonstration keeps the established fixed-token 128-token/16-overlap behavior. The directory default is heading-aware 128 content tokens with zero overlap. Fixed 128/0 remains the Phase 10 comparison baseline. Overlap repeats tokens across windows; it may preserve information across a boundary but can create near-duplicate passages.

Heading-aware chunking parses Markdown structure with `pulldown-cmark`. It starts new sections at headings, keeps parent heading paths, and keeps paragraphs, lists, tables and fenced code blocks together where they fit. An oversized section falls back to deterministic line and token boundaries. Heading-aware overlap is applied only within a split section, preserving section identity and avoiding cross-section identifier contamination. The source text is not truncated or rewritten.

The passage record keeps the original text and provenance: relative path, section heading, parent heading path, one-based line range, content token count and chunking strategy. Later Phase 13 metadata can add a separate semantic or BM25 input and a tail-balanced flag without replacing the original passage.

## Architecture and files

- [`backend/src/chunking.rs`](../backend/src/chunking.rs) — fixed and heading-aware chunking, token limits, section metadata and token-offset optimization.
- [`backend/src/search.rs`](../backend/src/search.rs) — passage contracts used by semantic and lexical indexes.
- [`backend/src/api/mod.rs`](../backend/src/api/mod.rs) — active chunking configuration and passage metadata.
- [`backend/examples/chunking_demo.rs`](../backend/examples/chunking_demo.rs) — small fixed-window demonstration.
- [`backend/examples/chunking_whitepaper.rs`](../backend/examples/chunking_whitepaper.rs) — prints actual boundaries for a chosen file.
- [`backend/examples/evaluate_chunking.rs`](../backend/examples/evaluate_chunking.rs) — the controlled labeled comparison.

The dataset and labels are [`datasets/chunking/README.md`](../datasets/chunking/README.md) and [`datasets/chunking/queries.json`](../datasets/chunking/queries.json).

## Standalone examples

Two executable examples are useful here.

**Fixed-window mechanics.** [`chunking_demo.rs`](../backend/examples/chunking_demo.rs) demonstrates token-window splitting and overlap. It loads the cached model to obtain the tokenizer; it does not embed the fixture or persist an index. Run these commands from the repository root, and set the model cache before any command that loads the tokenizer:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
```

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example chunking_demo
```

Representative output:

```text
Original content tokens: 312
Original bytes: 1263; passages: 6
Passage 0: bytes [0, 208), content tokens 52, with special tokens 54, overlap bytes 0
...
Coverage: all 1263 original bytes covered without gaps
```

The long passage text is omitted here; the command prints it. The important facts are deterministic byte boundaries, token counts and gap-free coverage.

**Actual heading boundaries.** [`chunking_whitepaper.rs`](../backend/examples/chunking_whitepaper.rs) prints the real boundary records for a file.

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example chunking_whitepaper -- datasets/chunking/docs/operations/receiving.md
```

The output is JSON with start/end bytes, token counts, line ranges, section headings and parent paths. It uses the same `chunk_document` implementation as the directory indexer.

There is no separate minimal *heading-aware* API example that builds an index solely for this chapter; the whitepaper example plus the integrated directory application provide the executable path. Record that as an educational coverage gap, not a hidden feature.

## Explanation of the examples

The fixed-window example shows the mechanical relationship between content tokens, special tokens and overlap. The heading example shows why retrieval sees structural provenance. A heading-aware passage can retain a heading hierarchy that a fixed window would split across unrelated text.

The controlled benchmark holds the model, documents, queries and labels constant while varying chunking strategy, target tokens and overlap. It reports document-level and passage-level metrics, identifier behavior, duplicate-document counts, index cost and repeated latency. The benchmark artifact is [chapter-11-chunking.json](../benchmarks/chapter-11-chunking.json).

## Progressive walkthrough

1. Run `chunking_demo` and read the bytes, token counts and overlap fields.
2. Run `chunking_whitepaper` on one public procedure. Compare two passage boundaries.
3. Read the heading-aware chunker and its tests before running the benchmark.
4. On an isolated checkout, run the labeled comparison and inspect the artifact:

   ```sh
   cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
     --example evaluate_chunking
   ```

   This writes the committed `benchmarks/chapter-11-chunking.json` path. Do not overwrite historical evidence in the main working tree without restoring it.
5. Search the public collection with semantic, BM25 and hybrid methods. Consider whether the top passage contains a complete section or a fragment.

## Complete commands

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example chunking_demo
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example chunking_whitepaper -- datasets/chunking/docs/operations/receiving.md

# Current application with a directory and heading 128/0.
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=datasets/chunking/docs \
DATASET_NAME=chunking-directory-tutorial \
DOCUMENT_CHUNK_STRATEGY=heading \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=0 \
DIRECTORY_INDEX_DIR=/tmp/semanticbench-chunking-tutorial-cache \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

## Expected output

- `chunking_demo`: deterministic token counts and byte coverage; six passages for its fixture.
- `chunking_whitepaper`: JSON boundary records with `section_heading`, `heading_path`, `line_start`, `line_end`, `token_count` and original text.
- Directory `/api/info`: `chunking.strategy = "heading"`, `max_tokens = 128`, `overlap = 0` unless changed.
- The labeled benchmark writes per-query results and aggregate metrics.

## Integration

The chunker runs before semantic embedding, BM25 construction and identifier extraction. The semantic and BM25 indexes must contain the same passage membership and original text. Heading provenance is carried through the API and frontend. Phase 12 changes how the chunker is optimized; it preserves the same output. Phase 13 can add a separate contextual input without changing the original passage.

## Testing instructions

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test chunking
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test chunking_dataset
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test chunking_parity
```

The tests cover fixed and heading windows, token limits, overlap, headings, provenance and output parity. The dataset test checks the public fixture. The parity test compares the production chunker with the committed Phase 11 snapshot.

## Experimental observations

On the 10-document, 29-query public collection, heading-aware 128/0 raised passage Recall@1 from 0.500 to 0.910 for semantic retrieval, 0.350 to 0.820 for BM25 and 0.430 to 0.870 for hybrid. Hybrid MRR@10 rose from 0.660 to 0.960. The study also found a fixed-token boundary interaction and an overlap cascade producing near-duplicate passages. Overlap did not improve the controlled collection.

The labels are aligned with section headings, which may favor heading-aware chunking. The result supports measuring boundaries and provenance, not treating heading-aware chunking as universally superior. The Phase 11 paper records the real-world acceptance and regressions.

## Troubleshooting

- **The model or tokenizer does not load.** Set `HF_HOME` to the cached pinned model and use `HF_HUB_OFFLINE=1` only with a populated cache. The first model download needs network access; see [RUN-AND-TEST](../docs/RUN-AND-TEST.md#b-first-time-setup).
- **Directory startup fails or reads the wrong source.** Set `DOCUMENT_SOURCE=directory`, `DOCUMENT_ROOT` and `DATASET_NAME` in the shell that runs the command. Relative roots resolve against the backend process working directory. A missing root is an error, not a synthetic fallback.
- **Changing chunking does not reuse the old cache.** `DOCUMENT_CHUNK_STRATEGY`, `DOCUMENT_CHUNK_TOKENS`, `DOCUMENT_CHUNK_OVERLAP` and the algorithm version are part of compatibility. Use a new temporary cache or let `auto` build a new entry; `cache-only` refuses an incompatible entry.
- **Heading-aware output looks different from fixed output.** That is the comparison: heading boundaries preserve section identity and provenance, while fixed windows can cross headings. The labels align with section structure and are not a universal quality claim.
- **The commands need a different port.** Use an unused port consistently; the normal 8080/3000 application is described in [RUN-AND-TEST](../docs/RUN-AND-TEST.md#c-running-the-application).

## Known limitations

- The public collection is small and its labels are not independently cross-annotated.
- Heading-aware structure depends on Markdown; plain text cannot provide the same hierarchy.
- Very short trailing passages can occur; Phase 13 tail balancing is optional.
- Overlap can duplicate content and does not automatically improve retrieval.
- The heading default is a project choice, not a universal recommendation.

## Reader exercises

1. Inspect a passage that contains a list or table. Did the boundary preserve it?
2. Compare fixed 128/0 and heading 128/0 on one query. Which passage would a human find useful first?
3. Explain why a section can be split even when its total tokens exceed the budget.
4. Find the fixed-token overlap boundary in the demo and estimate the duplicate content.
5. Propose a new labeled query that would challenge the heading-aware advantage.

## Related AI development prompts

- [Phase 11 implementation prompt](../prompts/11-heading-aware-chunking.md)
- [Phase 11A research prompt](../prompts/11a-chunking-strategy-whitepaper.md)

## Related white papers

- [Paper 02 — Document Structure and Chunking Strategy](../docs/whitepapers/02-document-structure-and-chunking-strategy.md)
- [Paper 00 — AI Where It Matters](../docs/whitepapers/00-ai-where-it-matters.md)

## Summary

Chunking determines what the model can see and what the retrieval layer can return. The project supports fixed and heading-aware strategies; the directory default is heading 128/0 and the synthetic demonstration keeps fixed 128/16. The choice is measured, not assumed.

## Next

[Chapter 12 — Persistent directory indexes and performance](12-persistent-directory-indexes-and-performance.md)

## Chapter navigation

**Previous:** [Chapter 10 — Configurable local document directories](10-configurable-document-directory.md) · **Tutorial index:** [tutorial/README.md](README.md) · **Next:** [Chapter 12 — Persistent directory indexes and performance](12-persistent-directory-indexes-and-performance.md)
