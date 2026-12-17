# Phase 11 — Heading-Aware Document Chunking and Retrieval Evaluation

> **Privacy and reproducibility (Phase 16A).** Private query text, source paths and identifiers in this historical acceptance record have been replaced with anonymous labels in the current tree. The measurements remain historical observations on an unavailable private collection, not reproducible public results. Private references remain in Git history; see the [history assessment](PHASE-16A-HISTORY-ASSESSMENT.md). For reproducible public experiments, use the [synthetic chunking collection](../datasets/chunking/README.md).


Status: Implemented and measured on 2026-12-15. Starting revision: `298077225cd0521357c43a51715dc601c09d16d4`.

Phase 11 makes directory document chunking configurable, adds a structure-aware Markdown strategy, preserves passage context in the API and UI, and records a controlled comparison of chunking configurations. The bundled synthetic demonstration mode remains unchanged.

## 1. Chunking in plain English

A document is split into smaller passages before embeddings are created and BM25 terms are indexed. Retrieval ranks passages, not entire documents. A good passage contains enough context to answer a question and does not mix unrelated material.

The Phase 10 fixed-token strategy cuts a document after a number of model tokens. It respects the model limit and keeps every part of the document, but a cut may land in the middle of a section, a list item, a table or a code block. The passage may then start with a sentence whose heading is in another passage, and the embedding or BM25 index may lose the connection between that sentence and its section.

Heading-aware chunking uses the Markdown structure to choose passage boundaries. It keeps headings, paragraphs, lists, tables and fenced code blocks together where they fit. When a section is too large it still has to be split, but the split prefers meaningful block and line boundaries before falling back to token boundaries. The section heading and its parent heading hierarchy remain in passage metadata.

Overlapping passages repeat a small tail of the previous passage at the start of the next one. This can preserve context across a split boundary, but it also increases passage count, index size and duplicate document matches in a top-five list. Overlap is an experiment, not an automatic improvement.

The complete implementation lives in `backend/src/chunking.rs`, with the directory integration in `backend/src/source.rs`, `backend/src/search.rs` and `backend/src/api/mod.rs`.

## 2. Baseline and scope

The frozen Phase 10 reference is the repository state at `298077225cd0521357c43a51715dc601c09d16d4`:

- Synthetic demonstration dataset: 48 documents and 48 passages, with 128 content tokens and 16-token overlap.
- private development collection directory collection: 1,126 documents and 16,612 passages with fixed-token 128-token chunks and zero overlap.
- Historical private development collection index build: approximately 11.4 minutes on the acceptance machine.
- Historical private development collection query latency: semantic 70.8–92.6 ms, BM25 0.84–1.26 ms, hybrid 78.0–100.2 ms.
- The six Phase 10 acceptance queries returned relevant hybrid top-five material for all six queries.

Those measurements are historical observations, not performance targets. Phase 11 preserves the synthetic corpus, its persisted indexes, its chunking configuration and its benchmark. Experimental directory chunking is never applied to the synthetic dataset.

Phase 11 does not add persistent directory indexes, incremental indexing, filesystem watching, multiple active collections, PDF/Word parsing, additional models or generative features. Persistent indexing and startup optimization are Phase 12 scope.

## 3. Configuration

Three directory-only environment variables select the chunking behavior:

| Variable | Default | Valid values | Meaning |
|---|---|---|---|
| `DOCUMENT_CHUNK_STRATEGY` | `heading` (the Phase 10 baseline uses `fixed`) | `fixed`, `heading` | Fixed token-window chunking or Markdown structure-aware chunking |
| `DOCUMENT_CHUNK_TOKENS` | `128` | 1–254 | Maximum content tokens in a passage |
| `DOCUMENT_CHUNK_OVERLAP` | `0` | Less than `DOCUMENT_CHUNK_TOKENS` | Maximum overlap tokens |

The synthetic demonstration mode ignores these variables and keeps its existing 128-token/16-overlap index. The directory configuration variables are validated before the backend starts. An invalid strategy, zero or oversized token budget, overlap equal to or larger than the budget, or non-numeric value fails startup without falling back to the synthetic collection.

The model input window is 256 tokens and the tokenizer adds two special tokens. The largest supported content budget is therefore **254 tokens**, not 256. The `heading` 256-token experiment was adjusted to 254 content tokens and is reported explicitly in the results.

`DOCUMENT_CHUNK_STRATEGY=fixed` with 128 tokens and zero overlap is the Phase 10 comparison baseline. It remains available for reproduction.

The example configuration is [`backend/document-source.example.env`](../backend/document-source.example.env). The backend reads process environment variables and does not load that file automatically.

## 4. Heading-aware chunking

The directory loader passes each document to `chunk_document`, which selects the configured strategy and validates the token budget.

### Markdown structure

The parser is `pulldown-cmark`, with table, task-list and strikethrough support enabled. The chunker recognizes:

- Document titles and ATX/Setext headings, including nested heading levels.
- Paragraphs.
- Ordered and unordered lists.
- Tables.
- Fenced and indented code blocks.
- Block quotes and other block-level Markdown.

Fixed chunking still uses the established tokenoid/token-window behavior. In both strategies, every returned chunk is a slice of the original document text; no synthetic summary, generated answer or new document text is inserted.

### Section construction

Top-level headings divide a document into sections. A section's heading path includes its H1 document title and every enclosing parent heading. Headings that contain no body are not emitted as standalone passages, but their heading text remains in the hierarchy of descendant sections.

The heading and the first body block of a section are treated as one piece. This prevents a heading from becoming a passage by itself when the following paragraph is large. Remaining paragraphs, lists, tables and code blocks are packed in source order while they fit.

If a section or block still exceeds the token budget, it is split deterministically. The split prefers line and block boundaries and falls back to the same token-boundary and retokenization checks used by the fixed chunker. A section is never silently truncated.

### Overlap semantics

For fixed-token mode, overlap is applied across the token stream, as in Phase 10.

For heading-aware mode, overlap is applied only when a logical section is split into more than one passage. It does not cross a heading boundary. This keeps section metadata accurate and prevents an identifier from one section appearing in a passage labeled as another section. The evaluation checks this explicitly.

### Plain-text fallback

For `.txt` documents the parser does not interpret Markdown headings. The document is treated as a sequence of blank-line-delimited paragraphs and chunked deterministically with the configured token budget and section metadata containing no Markdown heading path. This fallback is covered by tests.

## 5. Passage metadata and API

The passage representation was extended with optional context:

- Stable document ID, passage ID, ordinal and document title (existing fields).
- Relative source path.
- Section heading.
- Parent heading hierarchy.
- One-based source line start and end.
- Content token count.
- Chunking strategy (`fixed` or `heading`).

Synthetic passages have no directory context metadata, so existing synthetic APIs and indexes remain unchanged. Directory passages carry the metadata in the in-memory semantic index and expose it through search results as `passage_metadata`.

`GET /api/info` now includes:

```json
{
  "chunking": {
    "strategy": "heading",
    "max_tokens": 128,
    "overlap": 0
  }
}
```

Search result cards can show the section breadcrumb, source line range and token count for directory passages. The existing active-collection information, relative paths, document browser, Markdown safety controls and retrieval comparison interface are preserved.

Absolute filesystem paths are not exposed by the API; the source path is the loader's normalized relative path.

Two integration-edge fixes from Phase 10 remain in place:

- Token-boundary retokenization reduces the boundary instead of failing or truncating a passage.
- BM25 represents searchless passages as zero-length lexical entries while preserving semantic and source-document alignment. The synthetic BM25 path retains its original behavior.

## 6. Labeled evaluation dataset

`datasets/chunking/` contains a shareable, entirely fictional Larkspur Works documentation collection:

- 10 Markdown documents.
- Nested headings, paragraphs, lists, tables, fenced code blocks and exact identifiers.
- Similar but unrelated procedures, such as receipt reversal versus supplier return, and restoring a database versus a restore drill.
- Long sections that require multiple passages.
- 29 queries with document-level and section-level relevance judgments.

Category counts:

| Category | Queries |
|---|---:|
| Conceptual | 4 |
| Procedure | 6 |
| Section context | 5 |
| Exact identifier | 6 |
| Mixed identifier | 4 |
| Nonexistent identifier | 2 |
| Unrelated | 2 |

The labels were written from the documents and fixed before the experiments. The dataset README and query file are in `datasets/chunking/README.md` and `datasets/chunking/queries.json`.

The automatic dataset-integrity test verifies that every query ID is unique, every labeled document and heading path exists, every identifier expectation matches the query text, and all seven categories are present.

## 7. Controlled experiments and metrics

All experiments use the same model (`sentence-transformers/all-MiniLM-L6-v2`, pinned revision), the same 10 documents, the same 29 queries, the same label set and the same semantic, BM25 and hybrid retrieval algorithms. Only the chunking configuration changes.

The required configurations were:

| Strategy | Requested target tokens | Overlap | Run label |
|---|---:|---:|---|
| Fixed | 128 | 0 | `fixed-128-0` (Phase 10 baseline) |
| Fixed | 128 | 16 | `fixed-128-16` |
| Heading-aware | 128 | 0 | `heading-128-0` |
| Heading-aware | 128 | 16 | `heading-128-16` |
| Heading-aware | 256 | 32 | `heading-254-32` (adjusted to 254 content tokens) |

The 256-token request was reduced to 254 because 256 content tokens plus the two model special tokens would exceed the 256-token input window. The adjustment is recorded in the report's `configuration.note`.

No generated parent-heading context is prepended to the embedding input. The heading and parent hierarchy are stored as passage metadata, and any heading lines in the passage text are source text. The token budget is therefore enforced against the model's 256-token input window with the two tokenizer special tokens, with 254 as the maximum content budget.

The harness runs the semantic, BM25 and hybrid methods for every query and configuration. It records:

- Document-level Recall@1, Recall@3, Recall@5 and MRR@10.
- Passage-level Recall@1, Recall@3, Recall@5 and MRR@10, using section-level labels.
- Hybrid exact-identifier detection accuracy, false positives, false negatives, missing extractions, unexpected detections, identifier-mismatch results and identifier results outside labeled sections.
- Duplicate source-document occurrences within the top five.
- Passage count and average passage size.
- In-memory index-build duration and estimated passage payload size.
- Warm query latency from five repeated measurements per query after a warm-up call, across all 29 queries.

The harness is `backend/examples/evaluate_chunking.rs`. Its full JSON output includes per-query top-ten results, scores and labels.

## 8. Results

The complete machine-readable results are in [`benchmarks/chapter-11-chunking.json`](../benchmarks/chapter-11-chunking.json).

### Collection size, build cost and footprint

| Configuration | Passages | Average tokens | Index build | Estimated passage payload | Serialized semantic index |
|---|---:|---:|---:|---:|---:|
| `fixed-128-0` | 57 | 101.4 | 3,204 ms | 129,128 bytes | 322,744 bytes |
| `fixed-128-16` | 71 | 94.2 | 3,574 ms | 158,861 bytes | 400,051 bytes |
| `heading-128-0` | 69 | 83.1 | 3,628 ms | 150,295 bytes | 384,640 bytes |
| `heading-128-16` | 73 | 84.6 | 3,936 ms | 159,530 bytes | 407,527 bytes |
| `heading-254-32` | 48 | 121.4 | 4,648 ms | 113,564 bytes | 276,944 bytes |

These are measurements on the small labeled collection. The payload estimate is the sum of passage text bytes, 384 float32 embedding values per passage and serialized passage metadata. It is not a full process-memory measurement.

### Document-level relevance

There are 25 answerable document queries. The other four queries are identified-but-absent or unrelated queries and are excluded from document and passage recall.

| Configuration | Semantic R@1 / R@5 | BM25 R@1 / R@5 | Hybrid R@1 / R@5 |
|---|---:|---:|---:|
| `fixed-128-0` | 1.000 / 1.000 | 0.960 / 1.000 | 1.000 / 1.000 |
| `fixed-128-16` | 1.000 / 1.000 | 0.960 / 1.000 | 1.000 / 1.000 |
| `heading-128-0` | 1.000 / 1.000 | 0.960 / 1.000 | 1.000 / 1.000 |
| `heading-128-16` | 1.000 / 1.000 | 1.000 / 1.000 | 1.000 / 1.000 |
| `heading-254-32` | 0.920 / 1.000 | 0.920 / 1.000 | 1.000 / 1.000 |

Document-level recall is nearly saturated on this small collection, so it does not distinguish most configurations well.

### Passage-level relevance

| Configuration | Semantic R@1 / R@5 / MRR | BM25 R@1 / R@5 / MRR | Hybrid R@1 / R@5 / MRR |
|---|---:|---:|---:|
| `fixed-128-0` | 0.500 / 0.860 / 0.713 | 0.350 / 0.830 / 0.585 | 0.430 / 0.790 / 0.660 |
| `fixed-128-16` | 0.260 / 0.730 / 0.496 | 0.150 / 0.730 / 0.451 | 0.190 / 0.570 / 0.424 |
| `heading-128-0` | 0.910 / 0.980 / 0.973 | 0.820 / 0.970 / 0.903 | 0.870 / 0.980 / 0.960 |
| `heading-128-16` | 0.870 / 0.980 / 0.953 | 0.860 / 0.970 / 0.930 | 0.870 / 0.970 / 0.960 |
| `heading-254-32` | 0.830 / 0.980 / 0.923 | 0.820 / 0.970 / 0.903 | 0.870 / 0.970 / 0.960 |

`heading-128-0` produced the strongest overall passage-level result. The largest visible category gains were in section-context and exact-identifier questions:

- Semantic exact-identifier passage R@1 rose from 0.500 with `fixed-128-0` to 1.000 with `heading-128-0`; hybrid rose from 0.500 to 1.000.
- Section-context semantic R@1 rose from 0.400 to 1.000; BM25 rose from 0.200 to 1.000.
- `fixed-128-16` reduced exact-identifier passage R@1 to 0.000 for semantic, BM25 and hybrid, showing that arbitrary token overlap can separate an identifier from its labeled section.

Overlap did not improve the measured passage-level metrics on this dataset. It increased passage counts and duplicate document matches. This is a limitation of the current tiny collection, but it is evidence against enabling overlap by default without further evaluation.

### Duplicate documents and identifiers

| Configuration | Duplicate mean S / B / H | Hybrid identifier accuracy | False positives | False negatives | Identifier-bearing hybrid results outside labeled sections |
|---|---:|---:|---:|---:|---:|
| `fixed-128-0` | 2.62 / 1.62 / 1.72 | 1.000 | 0 | 0 | 5 |
| `fixed-128-16` | 3.00 / 1.86 / 1.93 | 1.000 | 0 | 0 | 10 |
| `heading-128-0` | 2.52 / 1.52 / 1.76 | 1.000 | 0 | 0 | 0 |
| `heading-128-16` | 2.55 / 1.55 / 1.83 | 1.000 | 0 | 0 | 0 |
| `heading-254-32` | 2.24 / 1.41 / 1.48 | 1.000 | 0 | 0 | 0 |

All configurations detected identifiers correctly on the 12 expected-present or expected-absent queries, with no false positives, false negatives, unexpected detections or identifier-mismatch results. However, fixed-token passages sometimes carried an identifier while their section metadata pointed outside the labeled section. Heading-aware metadata avoided that ambiguity, and overlap made the fixed-token ambiguity worse. This supports applying overlap inside sections rather than across heading boundaries.

### Warm query latency

Each method was called five times per query after a warm-up call. Values below are median / p95 across 145 samples per method for the 29 queries.

| Configuration | Semantic ms | BM25 ms | Hybrid ms |
|---|---:|---:|---:|
| `fixed-128-0` | 68.54 / 81.59 | 0.01 / 0.02 | 70.77 / 82.02 |
| `fixed-128-16` | 70.73 / 83.85 | 0.01 / 0.02 | 70.58 / 83.28 |
| `heading-128-0` | 67.66 / 82.77 | 0.01 / 0.02 | 68.91 / 82.20 |
| `heading-128-16` | 69.07 / 82.54 | 0.01 / 0.03 | 71.07 / 83.98 |
| `heading-254-32` | 69.48 / 81.73 | 0.01 / 0.02 | 70.39 / 82.03 |

The query latency is dominated by local CPU inference rather than chunking. The larger collection size of a heading-aware index is absorbed into the embedding and ranking work for this small dataset. Absolute timings vary by machine and run; repeated executions of the same harness produced different absolute medians while retrieval metrics, passage counts and relative configuration ordering stayed stable. The table above is the committed clean run.

### Recommendation

The measured recommendation is **heading-aware chunking, 128 content tokens, zero overlap**:

- It has the best overall passage-level recall and MRR across semantic, BM25 and hybrid retrieval.
- It preserves document-level retrieval quality.
- It avoids the misleading section context produced by fixed-token overlap.
- Its index cost on the small labeled collection is only modestly above the fixed baseline, though heading-aware chunking is computationally more expensive than fixed-token chunking before embedding.

The Phase 10 fixed 128/0 configuration remains available with `DOCUMENT_CHUNK_STRATEGY=fixed` for reproducing the baseline. The directory-mode default is now the recommended heading-aware configuration; the synthetic demonstration dataset remains on its original fixed 128/16 index. Overlap should not be enabled by default based on these results.

## 9. Frontend

The Next.js interface keeps the existing search, comparison and document-browser design. It now displays:

- The active chunking strategy, token budget and overlap in **About this lab**.
- Section heading/parent hierarchy and source line range on result cards for directory passages.
- The existing relative source path, title, score, retrieval method and complete-document view.

The interface does not provide a browser-based chunking editor. Chunking is configured on the backend; the browser only displays the active configuration and passage context. Markdown rendering remains restricted by `skipHtml` and the safe URL transform.

## 10. Real-world private development collection acceptance

The existing read-only private development collection documentation tree was available on the acceptance machine. The selected Phase 11 candidate (`heading`, 128 content tokens, zero overlap) was indexed once in memory and queried through `/api/search/compare-all`. The Phase 10 baseline was the historical `fixed` 128/0 acceptance run recorded in [Phase 10](10-configurable-document-directory.md).

The Phase 11 code still produces exactly **16,612 passages** for the same tree with `DOCUMENT_CHUNK_STRATEGY=fixed` and 128/0, matching the Phase 10 count. The heading candidate produced **19,369 passages**.

| Observation | Phase 10 baseline (`fixed` 128/0, historical) | Phase 11 candidate (`heading` 128/0) |
|---|---:|---:|
| Documents | 1,126 | 1,126 |
| Passages | 16,612 | 19,369 |
| Unsupported file entries skipped | 414 | 414 |
| Discovery | 129.37 ms | 138.87 ms |
| In-memory index build | 682,763.78 ms | 1,132,825.14 ms |
| Startup total (excluding discovery) | 682,872.32 ms | 1,132,930.97 ms |

The candidate startup line reported `chunking: heading; max tokens: 128; overlap: 0`. The full-tree candidate build was the single selected-candidate acceptance build and was executed while other local verification work was active, so the full-build duration is an observed acceptance cost rather than a controlled speed benchmark. A separate chunking-only measurement on the same tree measured 10,563.3 ms for fixed 128/0 and 232,810.4 ms for heading 128/0 before embedding, isolating the extra chunking work. Persistent indexing and startup optimization are Phase 12 work.

### Query observations

Six anonymized historical private-collection queries were compared qualitatively. The historical baseline and the candidate both returned relevant material within the top five, but the top-ranked source and section shifted.

| Query | Phase 10 hybrid top-ranked source | Phase 11 hybrid top-ranked section/source | Assessment |
|---|---|---|---|
| PRIVATE-Q001 | `<private-collection>/PRIVATE-SOURCE-001` | `<private-collection>/PRIVATE-SOURCE-007`, **PRIVATE-SECTION-001** | The candidate top passage was a 13-token tail containing one non-procedural fragment; the complete private procedure was candidate rank 2. Top-rank procedural context regressed, while the top five remained relevant. |
| PRIVATE-Q002 | `<private-collection>/PRIVATE-SOURCE-002` | `<private-collection>/PRIVATE-SOURCE-008`, **PRIVATE-SECTION-002** | The candidate top passage discussed a technical lifecycle; the baseline direct technical passage was absent from the candidate hybrid top five. Mixed result at the top rank; another private source remained at rank 2. |
| PRIVATE-Q003 | `<private-collection>/PRIVATE-SOURCE-003` | `<private-collection>/PRIVATE-SOURCE-009`, **PRIVATE-SECTION-003** | Improvement in explanatory context: the candidate top passage described access roles and scope checks. The earlier private source dropped out of the top five. |
| PRIVATE-Q004 | `<private-collection>/PRIVATE-SOURCE-004` | `<private-collection>/PRIVATE-SOURCE-010`, **PRIVATE-SECTION-004** | The direct private procedure moved to candidate rank 2; a private audit-style source became rank 1. This is a top-rank relevance regression, with additional technical context. |
| PRIVATE-Q005 | `<private-collection>/PRIVATE-SOURCE-005` | `<private-collection>/PRIVATE-SOURCE-005`, **PRIVATE-SECTION-005** | The top source was preserved and now carried its section heading and line range. A second private recovery source remained in the top five at rank 3. |
| PRIVATE-Q006 | `<private-collection>/PRIVATE-SOURCE-006` | `<private-collection>/PRIVATE-SOURCE-012`, **PRIVATE-SECTION-006** | The candidate top passage directly listed private readiness blockers; the previous private summary remained at rank 3. This is an improvement for the question. |

Overall, heading-aware chunking improved section provenance and often surfaced more focused context, but top-rank usefulness was mixed. Some queries produced very short trailing passages or promoted private audit-style sources over private procedures. Those are real limitations of the current boundary-only strategy, not hidden by the aggregate recall metrics.

Identifier and isolation checks on the same collection:

- `PRIVATE-ID-001` reported `identifier.mode=identifier_only`, `found=true`, and returned passages from `<private-collection>/PRIVATE-SOURCE-011`.
- `CAL-002` reported `found=false`, returned no hybrid results, and produced the explicit message `No exact identifier match for CAL-002 in the indexed collection.` The synthetic collection was not loaded.
- No absolute filesystem paths appeared in `/api/info` or the captured search responses.

A temporary production frontend was pointed at the candidate backend. It showed `private-docs · local directory · 1126 documents · 19369 passages`, hid the synthetic example buttons, and displayed `heading · 128 tokens · overlap 0` in **About this lab**. A compare-all search rendered 15 cards, all 15 with passage context; the first card displayed its heading path and `L17–L18 · 13 tokens`. Opening the result displayed **COMPLETE SOURCE DOCUMENT** and the safe source view.

These are single-session, qualitative observations on an unlabeled private collection; formal private-collection benchmarking remains Phase 13. Query latency observations from the same run are recorded below for completeness:

| Measurement | Phase 10 baseline range / median | Phase 11 candidate range / median |
|---|---:|---:|
| Semantic total | 70.76–92.58 / 80.14 ms | 66.23–78.80 / 71.64 ms |
| BM25 total | 0.84–1.26 / 1.11 ms | 0.63–1.39 / 1.13 ms |
| Hybrid total | 78.00–100.23 / 90.41 ms | 81.94–99.82 / 92.17 ms |
| Compare-all total | 152.70–197.24 / 170.44 ms | 151.95–174.50 / 168.41 ms |

The six query timings are single-run observations after a warm-up, not a controlled latency benchmark. The historical baseline and candidate were measured in separate sessions; query latency is dominated by CPU inference.

## 11. Reproducing the work

### Default demonstration mode

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
unset DOCUMENT_SOURCE DOCUMENT_ROOT DATASET_NAME DOCUMENT_EXCLUDE
unset DOCUMENT_CHUNK_STRATEGY DOCUMENT_CHUNK_TOKENS DOCUMENT_CHUNK_OVERLAP
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

The default remains the 48-document synthetic demonstration collection. The directory chunking variables do not affect it.

### Directory mode with the recommended configuration

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=/path/to/project/docs \
DATASET_NAME=my-project-docs \
DOCUMENT_CHUNK_STRATEGY=heading \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=0 \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

To reproduce the Phase 10 baseline, change the strategy to `fixed` and keep 128/0. Startup logs discovery and indexing progress, the active collection, `chunking: heading; max tokens: 128; overlap: 0`, and the index build time. The port is not opened until the indexes are ready.

The same startup mechanism selects any supported combination. For the historical Phase 10 baseline:

```sh
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=/path/to/project/docs \
DATASET_NAME=my-project-docs \
DOCUMENT_CHUNK_STRATEGY=fixed \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=0 \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

For a heading-aware overlap experiment:

```sh
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=/path/to/project/docs \
DATASET_NAME=my-project-docs \
DOCUMENT_CHUNK_STRATEGY=heading \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=16 \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

`DOCUMENT_CHUNK_TOKENS=256` is rejected because the model has a 256-token input window including two special tokens; use 254 or less. Overlap must be strictly less than the token budget. Strategy names are case-insensitive.

### Frontend `.env.local` and startup

```sh
cd frontend/semanticbench-ui
cat > .env.local <<'EOF'
BACKEND_URL=http://127.0.0.1:8080
EOF
npm run dev
```

Open <http://localhost:3000>. The backend is API-only and serves no page at its root. `BACKEND_URL` is a Next.js server-side setting; it is not a browser-exposed variable.

### Verify readiness and inspect the active chunking

```sh
curl -sS http://127.0.0.1:8080/api/health
curl -sS http://127.0.0.1:8080/api/info
```

`/api/info` reports `collection_name`, `source_type`, `supported_file_types`, document and passage counts, `index_ready`, `index_build_ms`, and the active `chunking` object. The UI shows the same strategy and token budget in **About this lab**.

### Search local documentation

Use the browser search form or:

```sh
curl -sS -X POST http://127.0.0.1:8080/api/search/compare-all \
  -H 'content-type: application/json' \
  -d '{"query":"receiving inspection","top_k":5}'
```

Directory search results include `passage_metadata` with the section path and source location. Open a result title or use **Documents** to view the complete source. Markdown source is displayed without raw HTML or scripts.

### Automated tests

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo test --release --manifest-path backend/Cargo.toml --locked --offline
cargo fmt --manifest-path backend/Cargo.toml --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings
```

From `frontend/semanticbench-ui`:

```sh
npm run typecheck
npm run lint
npm run build
npm run test:fixtures
```

See [RUN-AND-TEST](RUN-AND-TEST.md) for the integration-test ports and the complete test matrix.

### Run the chunking evaluation

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_chunking -- /tmp/chapter-11-chunking.json
```

The committed report can be regenerated with:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_chunking
```

The harness validates labels before building indexes. Do not change the query labels after seeing rankings; if the labels need correction, record the reason and rerun every configuration.

### Explore a public collection or your own documents

The labels `PRIVATE-Q001`–`PRIVATE-Q006`, `PRIVATE-ID-001` and the source placeholders in Section 10 identify historical evidence; they are not query text or paths. The original private acceptance cannot be reproduced from this repository. The following separate demonstration uses the fictional [chunking collection](../datasets/chunking/README.md), and does not reproduce those historical measurements.

From the repository root, with the pinned model cached, start the backend in a separate terminal:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT="$PWD/datasets/chunking/docs" \
DATASET_NAME=chunking-demo \
DOCUMENT_CHUNK_STRATEGY=heading \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=0 \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

Once `/api/health` reports readiness, run these public queries (requires `python3` and `jq`):

```sh
for q in "receiving inspection" "CAL-880" "CAL-999"
do
  body=$(python3 -c 'import json,sys; print(json.dumps({"query": sys.argv[1], "top_k": 5}))' "$q")
  curl -sS -X POST http://127.0.0.1:8080/api/search/compare-all \
    -H 'content-type: application/json' -d "$body" |
    jq -r --arg q "$q" '[
      $q,
      (.hybrid.identifier.found | tostring),
      ([.hybrid.results[] |
        ((.passage_metadata.relative_path // .relative_path // "") + " :: " +
         (.passage_metadata.section_heading // ""))] | join(" | "))
    ] | @tsv'
done
```

`CAL-880` is present in the public collection; `CAL-999` is its labeled absent identifier. Inspect the returned passages and identifier status; rankings and timings can vary. To explore your own collection, set `DOCUMENT_ROOT` to its directory, substitute questions relevant to its contents, choose an identifier actually present in the indexed files, and check that a deliberately absent identifier does not occur anywhere in that collection. Keep private documents and results out of this repository. For a controlled public comparison, use the evaluation harness above and its fixed labels; changing queries or collections cannot reproduce the historical private acceptance.

To compare chunking strategies on your chosen collection, run a separate backend with `DOCUMENT_CHUNK_STRATEGY=fixed` and compare results. The historical Phase 10 observations are in [the Phase 10 guide](10-configurable-document-directory.md).

## 12. Automated test coverage

At the Phase 11 verification the Rust suite contained 42 tests; the Phase 15B/16 suite has 85. Phase 11 added:

- Six chunking tests covering nested headings, heading hierarchy, oversized sections, long paragraphs, lists, tables, fenced code blocks, plain-text fallback, token limits, source locations, deterministic overlap, Unicode, exact identifiers, invalid configuration, semantic/BM25 alignment, stable passage identifiers and hybrid compatibility.
- A dataset-integrity test for query IDs, categories, document references, heading-path labels and identifier expectations.
- An API-level heading-strategy test verifying `chunking` info and `passage_metadata` for semantic and hybrid results.
- Source-configuration tests for valid and invalid chunking variables and synthetic-mode isolation.

Existing Phase 10 tests, synthetic ranking tests, startup acceptance tests, directory loader tests and hybrid tests remain. At Phase 11 the frontend fixture/unit suite had 11 tests; the current Phase 15B/16 suite has 12, including passage-context display and active-chunking information.

## 13. Limitations and Phase 12 scope

- The labeled collection is small and synthetic. The labels were authored during this task by inspecting the documents and were fixed before measurement; they were not independently cross-annotated. Its numbers are evidence for a local design decision, not general retrieval accuracy.
- Document-level metrics are nearly saturated and should not be read as a large quality difference.
- Heading-aware chunking creates more passages than the fixed baseline at 128/0 and requires more chunking work before embedding. On the large private development collection tree, the Phase 11 measurement showed a clear indexing-cost increase. Persistent indexes, caching and startup optimization are Phase 12 scope.
- The heading-aware chunker does not add generated parent-heading text to the embedding input. Source heading lines remain in the passage text and the full heading path is stored as metadata. Evaluating context-injected embeddings is a future experiment.
- Overlap is applied within a section for heading-aware mode. This preserves section identity and prevents cross-section identifier contamination, but it is not the same overlap behavior as fixed-token mode. The evaluation records the difference.
- The small labeled collection has no plain-text document; plain-text fallback is covered by unit tests rather than by labeled retrieval experiments.
- The existing model, CPU inference, one active collection and Markdown/plain-text-only loader boundaries remain.

Phase 12 should focus on:

1. Persisted directory indexes keyed by source fingerprint, model revision and exact chunking configuration (strategy, token budget, overlap and heading behavior).
2. Cache invalidation and provenance checks so a stale or differently chunked index cannot be reused.
3. Heading-aware chunker performance and startup progress for large trees.
4. A repeatable measurement of cold versus warm directory startup, memory and disk footprint.
5. Optional experiments with parent-heading context in the embedding input, using the same labeled evaluation discipline.

Passage quality evaluation on larger, independently labeled real documentation remains future work; Phase 11's synthetic labeled collection is the reproducible starting point.

## 14. Closeout report

- **Starting revision:** `298077225cd0521357c43a51715dc601c09d16d4`.
- **Ending revision:** the Phase 11 commit containing this guide, the implementation and the evaluation artifacts; the hash is reported in the session closeout.
- **Files created:** `backend/src/chunking.rs`; `backend/examples/evaluate_chunking.rs`; `backend/tests/chunking.rs`; `backend/tests/chunking_dataset.rs`; `datasets/chunking/` (README, `queries.json` and 10 fictional Markdown documents); `benchmarks/chapter-11-chunking.json`; `docs/11-heading-aware-chunking.md`; and the Phase 11 prompt file `prompts/11-heading-aware-chunking.md`.
- **Files modified:** backend Cargo manifest and lockfile; backend library, source configuration, search, hybrid, API and main modules; existing API/BM25/hybrid/search tests; `backend/document-source.example.env`; frontend API types, search workspace, styles and fixture tests; README, architecture, implementation, benchmark-methodology, run-and-test, Phase 09/Phase 10 guides, tutorial index and Chapter 8 note; integration-regenerated screenshots and synthetic observation timings.
- **Architectural decisions:** fixed and heading-aware directory strategies share one validation and token-limit path; `pulldown-cmark` supplies Markdown block structure; top-level headings define sections and preserve parent paths; heading and first body block form one piece; heading-only sections are skipped as passages but retained in hierarchy; oversized sections fall back to line/token boundaries without truncation; heading-aware overlap is confined to a split section; passage metadata is optional so synthetic persisted indexes remain loadable; the embedding input does not receive generated heading prefixes; the directory default is heading-aware 128/0 after evaluation, while synthetic remains fixed 128/16 and Phase 10 fixed 128/0 remains configurable.
- **Configuration decisions:** `DOCUMENT_CHUNK_STRATEGY` (default `heading`), `DOCUMENT_CHUNK_TOKENS` (default 128, maximum 254) and `DOCUMENT_CHUNK_OVERLAP` (default 0) are validated at startup; invalid values fail without fallback; synthetic mode ignores all three; 256 content tokens is unsupported because of the two special-token input slots.
- **Tests:** 42 Rust tests passed; `cargo fmt --check` and Clippy with `-D warnings` passed; frontend typecheck, lint and production build passed; 11 fixture/unit tests passed; 2 real-backend integration tests passed. The harness measured exact identifier accuracy 1.000 in all 12 expected-present/absent cases, with no false positives, false negatives or unexpected identifier detections.
- **Benchmark summary:** `heading-128-0` produced 69 passages and the best overall passage-level results: semantic R@1/R@5/MRR 0.910/0.980/0.973, BM25 0.820/0.970/0.903, hybrid 0.870/0.980/0.960. Document-level R@1/R@5 was 1.000/1.000 for semantic and hybrid and 0.960/1.000 for BM25. All configurations had 1.000 identifier accuracy with zero false positives and zero false negatives. Fixed 128/16 produced 0.000 exact-identifier passage R@1 and more duplicate/misleading identifier context, so overlap was not recommended by default.
- **Passage counts by configuration:** fixed 128/0: 57; fixed 128/16: 71; heading 128/0: 69; heading 128/16: 73; heading 254/32: 48.
- **Retrieval quality by configuration:** see the passage-level and document-level tables in Section 8. The full per-query top-ten results are in `benchmarks/chapter-11-chunking.json`.
- **Index build and latency:** on the labeled collection, index build ranged from 3,204 ms (fixed 128/0) to 4,648 ms (heading 254/32). The committed clean run's warm semantic medians ranged from 67.66 to 70.73 ms, hybrid medians from 68.91 to 71.07 ms and BM25 medians around 0.01 ms. Real-world acceptance used a single historical baseline and one selected candidate build.
- **Real-world acceptance:** the candidate indexed 1,126 documents and 19,369 passages in 1,132,825.14 ms; the historical fixed baseline indexed 16,612 passages in 682,763.78 ms. The candidate top five contained relevant material for all six queries. Section context improved for several queries, including a better production-readiness top result and clearer authentication and restore explanations, but top-rank directness regressed for some how-to queries because of short trailing passages and technical-audit ranking. `PRIVATE-ID-001` was found; `CAL-002` was absent with no hybrid results. The frontend showed the active collection, heading 128/0, passage context and the complete document view.
- **Observed improvements:** much stronger section-level recall/MRR across all retrieval methods; preserved document-level retrieval; useful section breadcrumbs and source locations; no cross-section identifier contamination; improved explanations for auth, restore and production-readiness queries in the acceptance sample.
- **Observed regressions and risks:** heading-aware chunks can leave very short tail passages; some real-world user-procedure queries rank a technical or audit passage above the direct how-to passage; heading-aware indexing is slower and creates more passages; document-level metrics are saturated and do not prove broad generalization.
- **Recommended default directory chunking:** heading-aware, 128 content tokens, zero overlap. This is now the directory-mode default. The synthetic demonstration remains on its preserved fixed 128/16 configuration.
- **Remaining limitations:** small synthetic labels authored during this task without independent cross-annotation; no labeled plain-text evaluation; no persisted directory index or incremental update; one active collection; one embedding model; no generated heading prefix in the embedding input; overlap does not improve this dataset's metrics; full real-world retrieval quality remains unlabeled and Phase 13 scope.
- **Recommended Phase 12 scope:** persist directory semantic/BM25/identifier indexes keyed by source fingerprint, model revision and exact chunking configuration; validate staleness and provenance; optimize heading-aware chunker performance and progress reporting; measure cold/warm startup, memory and disk footprint; investigate tail balancing and optional parent-heading context in the embedding input using the same frozen evaluation discipline.
