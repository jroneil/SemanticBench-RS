# Larkspur Works chunking evaluation collection

This directory contains a small, entirely fictional documentation collection and
29 labeled retrieval queries. It exists to compare fixed-token and heading-aware
document chunking under the same embedding model, retrieval algorithms and
relevance judgments.

Larkspur Works is not a real company. No proprietary ForgeLogicWorks,
ProcessLedger, PetBowlLogic or other real-world documentation is included.

## Layout

```text
datasets/chunking/
├── README.md
├── queries.json
└── docs/
    ├── configuration/work-centers.md
    ├── operations/backup-restore.md
    ├── operations/receiving.md
    ├── operations/returns-and-credits.md
    ├── operations/stock-counts.md
    ├── quality/calibration.md
    ├── quality/inspection-failures.md
    ├── reporting/dashboard-metrics.md
    ├── security/authorization.md
    └── troubleshooting/labels-and-scanners.md
```

The Markdown files deliberately include nested headings, lists, tables, fenced
code blocks, exact identifiers, long sections and similar but unrelated
procedures. The plain-text fallback and source-location behavior are covered by
the Rust tests rather than by this query set.

## Queries and labels

`queries.json` contains 29 queries:

| Category | Count | Purpose |
| --- | ---: | --- |
| Conceptual | 4 | Questions answered by explanatory sections |
| Procedure | 6 | Questions answered by multi-step procedures |
| Section context | 5 | Questions whose answer depends on a named section |
| Exact identifier | 6 | Identifier-only searches |
| Mixed identifier | 4 | Identifier constraints plus natural language |
| Nonexistent identifier | 2 | Negative identifier checks |
| Unrelated | 2 | Queries with no relevant document in the collection |

Each query records:

- `relevant_document_ids` for document-level relevance.
- `relevant_sections` as `{ document_id, heading_path }` for passage-level
  relevance.
- `identifier_expectation` (`present`, `absent` or `none`) and the expected
  `identifiers`.

The document IDs in the labels are the path-derived IDs produced by the
directory loader. They are deterministic for this checkout. Relevance
judgments were written during Phase 11 by reviewing the documents and were
fixed before the chunking experiments were run; they are not adjusted based on
rankings or timings. They are not an independently cross-annotated human gold
standard.

The section-level labels use the exact heading path, including the document H1.
For example, the rework approval row is labeled as:

```json
{
  "document_id": "doc-quality-inspection-failures-md-26bb3a2c76dc4eee",
  "heading_path": [
    "Inspection Failures and CAPA",
    "Inspection failure response",
    "Disposition options"
  ]
}
```

## Reproducing the experiment

From the repository root with the pinned model cached:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_chunking -- /tmp/chapter-11-chunking.json
```

The harness validates all labels before building any index, then runs the same
five configurations over the same 10 documents and 29 queries. It records
document-level and passage-level recall/MRR, identifier detection, duplicate
document counts in the top five, passage statistics, index build time,
estimated index payload and repeated warm query latency.

To write the committed result instead, omit the output path argument (the
default is `benchmarks/chapter-11-chunking.json`) or pass that path explicitly.

The complete method, results and recommendation are in
[docs/11-heading-aware-chunking.md](../../docs/11-heading-aware-chunking.md).
