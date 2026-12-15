# Contextual enrichment and tail-balancing evaluation collection

This directory contains a supplemental, entirely fictional documentation
collection and 33 authored retrieval queries for Phase 13. It is separate from
the Phase 11 `datasets/chunking/` collection, whose documents and relevance
labels are preserved unchanged.

Larkspur Works is a fictional company. No proprietary ForgeLogicWorks,
ProcessLedger, PetBowlLogic or other real-world documentation is included.

## Purpose

The collection tests whether optional passage-boundary balancing and heading
context change retrieval under the same embedding model, BM25 implementation,
hybrid RRF configuration and query set. It deliberately includes cases that
could favor context, cases where context could add noise, naturally short
sections, long sections with short tails, repeated terminology, identifiers in
different positions and difficult negative queries.

## Layout

```text
datasets/contextual-enrichment/
├── README.md
├── queries.json
└── docs/
    ├── equipment/presses.md
    ├── equipment/pumps.md
    ├── equipment/valves.md
    ├── operations/backup-restore.md
    ├── operations/inspection.md
    ├── operations/receiving.md
    ├── reference/authorization.md
    └── safety/lockout.md
```

The eight Markdown documents intentionally include:

- nested H1/H2/H3 heading hierarchies;
- identical body text under different headings (`Press A/B changeover`,
  `Valve A/B isolation`, `Pump A/B gasket inspection`, and `Before/After
  maintenance`);
- similar procedures for different equipment;
- long sections whose final passage is very short;
- naturally short sections that are independently useful;
- repeated terminology such as `inspection` and `lockout` across unrelated
  sections;
- identifiers only in section headings, identifiers only in body text, and
  identifiers in heading-only parent sections;
- difficult negative and unrelated queries.

## Queries and labels

`queries.json` uses the same path-derived document IDs and exact heading paths
as the directory loader. Each query records:

- `relevant_document_ids` for document-level relevance;
- `relevant_sections` as `{ document_id, heading_path }`;
- `identifier_expectation` (`none`, `present`, `absent` or `heading_only`),
  the expected `identifiers`, and an optional note;
- optional `procedural.required_spans` and a description for the supplemental
  procedural-completeness measure.

The categories are `context_disambiguation`, `section_context`,
`tail_procedure`, `naturally_short`, `heading_identifier`, `exact_identifier`,
`mixed_identifier`, `nonexistent_identifier`, `repeated_terms`, `conceptual`,
`difficult_negative` and `unrelated`.

### Labeling methodology

Labels were written by reviewing the fictional documents before any Phase 13
candidate rankings were examined. They were fixed before the enrichment and
tail-balancing harness ran. Document IDs are deterministic path-derived IDs;
labeling uses the stable source sections rather than historical passage IDs so
that passage-boundary changes do not invalidate section relevance.

The identifier labels distinguish three things:

- `present`: the identifier occurs in the original source passage text (or the
  emitted heading line / document title metadata already used by Phase 11) and
  exact hybrid detection should find it.
- `absent`: the identifier is not present in the collection.
- `heading_only`: the identifier occurs only in heading metadata that is not
  part of any emitted source passage. Exact source-grounded hybrid detection is
  expected to report it absent; heading context may carry it into retrieval
  inputs. The distinction is recorded rather than treating metadata inheritance
  as source-passage evidence.

`heading_only` is not counted as a positive source match. The harness reports
the pure source identifier expectations separately from context-only identifier
occurrences.

### Procedural completeness

The optional `procedural.required_spans` annotations define a separate,
supplemental measure. A retrieved passage is procedurally complete when its
document ID matches the required span and its inclusive source line range
fully contains that span. This uses stable source lines and is reported
separately from Recall@K and MRR. It is a source-span check authored for this
experiment, not a generative-model judgment and not an independently
cross-annotated gold standard.

### Limitations

The collection is small, fictional and authored during this task. It was not
independently cross-annotated, and it does not estimate general retrieval
quality. The A/B equipment pairs and short-tail sections make particular
behaviors visible, but that is a limitation of the sample as well as a feature
of the experiment. The labels must not be changed after seeing candidate
rankings.

The query labels file has SHA-256:

```text
0f7065a1bac0f3b2eae0b7ab976837f064bc26bba4ba00f8deb091427fc57e70  datasets/contextual-enrichment/queries.json
```

The hash is recorded for provenance. It does not make the authored labels
independent ground truth.

## Reproducing the experiment

Once the Phase 13 harness is built, from the repository root with the pinned
model cached:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_contextual_enrichment -- \
  --output /tmp/chapter-13-contextual-enrichment.json
```

The harness validates these labels before building indexes and records the
model revision, source fingerprint, configuration, passage statistics,
retrieval metrics, procedural-completeness checks, identifier behavior,
duplicate counts, timings, storage and index identity. The complete design and
results are in
[docs/13-contextual-passage-enrichment.md](../../docs/13-contextual-passage-enrichment.md).
