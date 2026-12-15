# Incremental indexing evaluation dataset

This directory contains a frozen, public, fictional manufacturing document
collection for Phase 14 incremental-indexing experiments. It is independent of
the earlier synthetic, chunking, contextual-enrichment and private collections.

## Contents

- `source/` — 20 frozen Markdown documents with nested heading hierarchies,
  repeated headings, short trailing passages, exact technical identifiers,
  shared terminology, similar procedures and deliberate duplicate content under
  distinct document identities.
- `expected-catalog.json` — expected per-document identities, SHA-256 content
  fingerprints, source metadata and passage counts for the established baseline
  configuration: heading-aware chunking, 128 tokens, overlap 0, tail balancing
  disabled, semantic and BM25 context disabled.
- `expected-passages.json` — expected per-document passage membership and
  provenance metadata for the same baseline. Full passage text remains in the
  source documents.
- `mutations.json` — deterministic mutation definitions and expected change
  classifications for S0–S5, non-source scenarios S12/S13, and the percentage
  plan for the generated 100-document collection.
- `queries.json` — eight frozen queries with expected relevant document IDs,
  exact identifiers and representative source spans.
- `generate_100.py` — creates the deterministic 100-document collection used
  by the percentage scenarios. It writes 100 unique short fictional procedures
  with their own paths and identifiers. It must write to a temporary target,
  never into `source/`.

## Baseline configuration and identities

The checked-in expected catalog is for:

- dataset ID `incremental-indexing-v1`;
- heading-aware chunking, 128 tokens, overlap 0;
- tail balancing disabled;
- semantic and BM25 context disabled;
- CPU `sentence-transformers/all-MiniLM-L6-v2`, revision
  `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`;
- Cargo/Rust toolchain and Candle/Tokenizers versions recorded by the Phase 14
  benchmark artifact.

The 20 documents produced 63 heading-128/0 passages in the baseline index.
The expected source fingerprint and index ID are recorded in
`expected-catalog.json`. `quality/calibration.md` and
`quality/calibration-copy.md` intentionally have identical text but distinct
paths, document IDs and provenance. That duplicate content is a negative test
for unsafe rename inference: the planner must use conservative delete-and-add
when the content hash occurs more than once.

## Mutation scenarios

Apply every mutation to an isolated temporary copy of `source/`. Do not modify
the committed baseline.

| Scenario | Source change | Expected classification |
|---|---|---|
| S0 | None | 20 unchanged |
| S1 | Add `operations/incremental-added.md` | 20 unchanged, 1 added |
| S2 | Append a revision to `operations/receiving.md` | 19 unchanged, 1 modified |
| S3 | Delete `quality/calibration-copy.md` | 19 unchanged, 1 deleted |
| S4 | Rename `maintenance/pump-inspection.md` to `maintenance/pump-inspection-procedure.md` | 19 unchanged, 1 renamed |
| S5 | S2 + S1 + S3 + S4 | 17 unchanged, 1 added, 1 modified, 1 deleted, 1 renamed |
| S12 | Change chunking, tail-balancing or semantic/BM25 context configuration | Incompatible; complete rebuild, no embedding reuse |
| S13 | Corrupt or truncate a previous schema-3 index | Invalid; complete rebuild, no embedding reuse |

S1–S5 are defined with exact file paths and replacement content in
`mutations.json`; the file also records expected document IDs and source
hashes. S12 is a compatibility-metadata test, not a model download or model
change. S13 is a failure-path test.

The generated 100-document collection (100 unique short procedures) is used
for S6–S11:

| Scenario | Requested changed fraction | Actual modified documents |
|---|---:|---:|
| S6 | 1% | 1 of 100 |
| S7 | 5% | 5 of 100 |
| S8 | 10% | 10 of 100 |
| S9 | 25% | 25 of 100 |
| S10 | 50% | 50 of 100 |
| S11 | 100% | 100 of 100 |

The benchmark reports both the requested fraction and the actual percentage.
The generated collection is a deterministic workload for measuring embedding
reuse, BM25 reconstruction and rebuild cost, not a new quality benchmark. The
20-document source collection remains the fixture for duplicate content and
conservative rename detection.

## Queries and labels

`queries.json` contains exact-identifier, conceptual and procedural queries.
The labels were frozen before Phase 14 measurements. They identify expected
source documents and source spans, not passage-level relevance grades. They are
used for retrieval parity and to exercise the exact identifier path; Phase 14
does not tune retrieval algorithms or change the labels.

## Reproducing the fixtures

From the repository root:

```bash
python3 datasets/incremental-indexing/generate_100.py /tmp/phase14-100-docs
```

The Phase 14 guide and `backend/examples/evaluate_incremental_indexing.rs`
describe the controlled benchmark. The benchmark uses temporary source copies
and the current schema-3 code; the source directory in this repository remains
unchanged. The Phase 12 and Phase 13 historical datasets are preserved.
