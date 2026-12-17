# Phase 14 — Incremental Document Indexing and Computational Reuse

Status: Implemented, measured and verified on 2026-12-15. Starting revision:
`45be81b7ab572656371116843d3e798c8c8df472`. Implementation and clean benchmark
tested revision: `400dd96a938a706e64b30d5742788acdba23451f`. This guide is the
Phase 14 implementation, correctness, benchmark and reproducibility record.
Phase 14 is the final planned major implementation phase. Its Phase 14A white
paper is [Paper 05](whitepapers/05-incremental-indexing.md). No Phase 15 work was started.

Phase 12 made a complete directory index persistent. Phase 13 added deterministic
heading context and pair-local tail balancing. Phase 14 adds document-level
incremental indexing: unchanged passages and compatible embeddings are reused
when the source collection changes, while global BM25 statistics are rebuilt
from the current valid passage collection. Correctness is the first requirement;
a faster index is not useful if it returns different content from a complete
rebuild.

The normal synthetic demonstration remains the default. Existing retrieval
algorithms, ranking parameters, Phase 12 schema-2 loading and Phase 13 context
configuration are preserved.

## 1. Learning objectives

After working through this guide, a reader should be able to:

- distinguish a persistent complete index from an incremental update;
- explain document identity versus document content identity;
- classify added, modified, deleted, renamed and ambiguous documents;
- read and use the deterministic incremental plan without loading the model;
- explain why unchanged passages and embeddings can be reused safely;
- explain why BM25 collection-wide statistics must be reconstructed rather than
  partially patched;
- identify the exact semantic input that determines embedding reuse;
- explain schema-3 catalog and build-operation metadata and schema-2 legacy load;
- describe atomic publication, source snapshot revalidation and failure recovery;
- reproduce the standalone example, tests, benchmark and historical checks;
- interpret the measured performance and its limits honestly.

## 2. Why incremental indexing matters

Embedding a long technical documentation collection is expensive. A persistent
complete index avoids that work when neither the source nor the processing
configuration changes. Real collections change one document at a time, however.
A complete rebuild after a typo correction or a new procedure repeats embeddings
for every unchanged document.

The Phase 14 benchmark's 100-document generated collection measured a complete
baseline rebuild at about 1.58 seconds for one modified document, compared with
about 0.21 seconds for the incremental update. At 50% modified, the complete
rebuild was about 2.15 seconds and the incremental update about 1.53 seconds. At
100% modified, the complete rebuild was slightly faster (about 2.74 seconds
versus 2.84 seconds). Incremental indexing is a trade-off, not an automatic win.

## 3. Persistence and incremental indexing are different

- **Persistence** stores a complete generation. A source change creates a new
  source fingerprint and compatibility identity. Phase 12's `auto` mode loads an
  exactly compatible index or builds a new complete one.
- **Incremental indexing** compares the current source documents with a previous
  schema-3 catalog, reuses compatible passages and embeddings, regenerates the
  changed documents, removes the deleted ones, rebuilds BM25 over the current
  passage set and publishes a candidate generation.

Phase 14 keeps `auto` as the compatible-load/complete-rebuild path and adds the
explicit `DIRECTORY_INDEX_MODE=incremental` path. The incremental path may fall
back to a complete rebuild when no safe reusable previous index exists. The
fallback and its reason are recorded.

```mermaid
flowchart LR
  A[Source collection] --> B[Chunking]
  B --> C[Embedding generation]
  C --> D[BM25 construction]
  D --> E[Validation]
  E --> F[Publication]
```

A complete rebuild always starts from the source and the model. Incremental
indexing adds the previous index and a document-level plan in front of that
path.

## 4. Document identity and content fingerprints

The existing document ID is derived from the normalized relative path. Moving a
file changes its document ID. The SHA-256 content fingerprint is independent of
the path; two documents with identical text can have the same content SHA-256
but must retain different document IDs and provenance because they came from
different files.

The Phase 14 schema-3 `document_catalog.json` stores, per document:

- document ID;
- normalized relative path;
- title;
- filename and extension;
- source byte size;
- `sha256:` source content fingerprint;
- passage count.

It stores no source text or vector data. The full source text remains in
`documents.json` and the vectors remain in `embeddings.bin`. The catalog is
covered by the manifest file record and checksum. Source file modification
timestamps and file size are not used as the primary change detector; a
same-size, same-timestamp content change is detected by the SHA-256 fingerprint.

The document preparation version is `phase14-document-catalog-v1`. The
collection source fingerprint, model/tokenizer, chunking, tail balancing,
semantic/BM25 context and BM25 configuration remain in the compatibility
identity. Schema-3 indexes also carry the catalog and a persisted
`build_operation` record.

## 5. The standalone educational example

[`backend/examples/simple_incremental_index.rs`](../backend/examples/simple_incremental_index.rs)
uses the public dataset and one simplified passage per document. It does not load
the embedding model or persist anything. It demonstrates:

1. loading the base collection;
2. computing document IDs and SHA-256 content fingerprints;
3. modifying one document, adding one, deleting one and renaming one;
4. building the change plan with the real planner;
5. identifying reused and regenerated simplified passages;
6. constructing the updated logical collection.

The example deliberately uses simplified one-passage behavior. Production
chunking uses the configured chunker, validates actual semantic inputs and
persisted embeddings, reconstructs BM25 and publishes atomically.

## 6. Executable commands

The main commands are:

```bash
# Initial schema-3 directory index.
export DOCUMENT_SOURCE=directory
export DOCUMENT_ROOT="$PWD/datasets/incremental-indexing/source"
export DATASET_NAME=incremental-indexing-v1
export DIRECTORY_INDEX_DIR=/tmp/phase14-demo-cache
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --bin semanticbench -- index rebuild

# Read-only plan; no model load and no publication.
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --bin semanticbench -- index plan

# Explicit incremental startup/update.
DIRECTORY_INDEX_MODE=incremental PORT=18080 \
  cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --bin semanticbench

# Read-only inspection.
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --bin semanticbench -- index inspect
```

The standalone example:

```bash
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example simple_incremental_index
```

The benchmark:

```bash
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_incremental_indexing -- \
  --output /tmp/phase14-incremental.json
```

Use a temporary copy of `datasets/incremental-indexing/source` for mutations.
Do not modify the committed baseline collection.

## 7. Change classification

The planner classifies current and previous documents deterministically:

- **unchanged** — same path-derived document ID, same content SHA-256, title,
  relative path and size;
- **added** — no previous document with that ID;
- **modified** — same ID but changed content, title, relative path or size;
- **deleted** — previous ID absent from the current corpus;
- **renamed** — a unique content SHA-256 occurs exactly once in each catalog and
  the path-derived ID changed;
- **ambiguous** — when content occurs more than once in either catalog, the
  planner conservatively uses delete-and-add rather than inferring a rename.

Both `quality/calibration.md` and `quality/calibration-copy.md` in the public
dataset contain identical text under distinct identities. A rename involving
that content is intentionally ambiguous and must not be treated as a rename.

The change plan also records the previous index ID/source fingerprint, the
current source fingerprint, fallback reason, compatibility result, reusable
embedding/passage counts and embeddings to remove. The CLI `index plan` prints
the plan as JSON. It does not acquire a build lock, load the model or publish.

## 8. Incremental planning architecture

```mermaid
flowchart LR
  S[Current source] --> F[Document fingerprints]
  F --> P[Change plan]
  P --> R[Reused passages and embeddings]
  P --> G[Regenerated passages and embeddings]
  R --> B[BM25 reconstruction]
  G --> B
  B --> V[Validation]
  V --> Pub[Publication]
```

The planner first compares document-level identity. For unchanged documents it
reuses the previous passage objects, including their embeddings and provenance.
For added or modified documents it regenerates all passages. For an unambiguous
rename it regenerates passage metadata and IDs, then reuses an embedding only if
the actual semantic embedding input is identical and the previous vector passes
its integrity checks.

No filesystem watcher, background worker, distributed index or approximate
nearest-neighbor index is introduced. The implementation is a single-process
candidate update with the existing build lock and atomic current-pointer model.

## 9. Semantic embedding reuse

An embedding is reused only when the previous schema-3 index has the same
non-source compatibility: model, revision, tokenizer, dimensions, pooling,
normalization, chunking strategy/limit/overlap, tail balancing, semantic context
policy/budget, passage transform version, BM25 format/parameters and document
catalog preparation version.

The semantic input is not assumed to be the original source passage. It is the
actual input recorded in `PassageMetadata.semantic_input` (or the passage text
when no context is configured). Renaming a document may change its title and
therefore its title-context semantic input even when the content SHA-256 is
unchanged. The rename test shows that no embedding is reused when the title
changes. This is why matching passage IDs or content hashes is insufficient.

Reused vectors retain their 384 dimensions and are checked for finite values and
L2 normalization within `1e-5`. Added, modified and non-reusable renamed
passages are embedded with the same local model. The operation records total,
reused, generated and removed counting; the benchmark also records the measured
stage times.

## 10. BM25 global-statistic reconstruction

BM25 uses collection-wide document frequency, inverse document frequency,
average indexed length, per-passage length and term frequency. Adding or removing
one document changes scores of unchanged passages. Phase 14 therefore rebuilds
the complete BM25 index from the current semantic-passage collection. It does not
claim fully incremental BM25.

The BM25 input representation is preserved, including the optional BM25 heading
context. The new semantic passage collection and BM25 passage collection are
validated for identical document IDs, passage IDs and text. The benchmark
records BM25 reconstruction time separately.

This decision favors correctness over complexity. A partial lexical updater
would need exact incremental document-frequency, inverse-document-frequency and
average-length maintenance and extensive differential tests. The lexical rebuild
is measured and is a material part of the incremental cost and crossover.

## 11. Hybrid retrieval correctness

Hybrid retrieval is unchanged. It uses the same semantic passages, BM25 passages
and exact identifier index as a complete rebuild. The benchmark compares:

- semantic top-five rankings and scores within `1e-6`;
- BM25 top-five rankings and scores within `1e-9`;
- hybrid top-five ranks, document IDs, passage IDs, scores within `1e-9`, exact
  identifier outcomes, semantic ranks and BM25 ranks;
- identifier mode, identifiers, found state and message.

Every evaluated scenario, including the incompatible and corrupt fallbacks,
has identical incremental and complete-rebuild retrieval output after the
candidate is published. Source text, passage text, provenance metadata,
semantic input, BM25 input, context metadata and token counts are compared
without tolerance where they are strings or structured metadata. Embedding
values are compared with the existing numerical tolerances; the maximum observed
difference and tolerance are stored in the artifact.

## 12. Deterministic index reconstruction

Passage IDs remain `document-id:ordinal`. Document IDs are derived from the
normalized relative path. Because the current corpus is sorted by relative path,
the new index is reconstructed in that order, not by reusing the previous
globally ordered passage list. Unchanged documents are inserted at their current
positions; only their passage objects are reused. A rename receives a new
document ID and new passage IDs.

The benchmark compares document catalog membership, passage membership and order,
source text, provenance, semantic input, BM25 input, context metadata, embedding
dimensions, BM25 passage membership and query results. A published incremental
index and a complete rebuild of the same current source/configuration have the
same compatibility index ID. They are not required to be byte-identical: build
timestamps, generations, manifest bytes and build-operation metadata legitimately
differ.

## 13. Persistent schema changes

Phase 14 bumps the directory schema from 2 to 3. The semantic format remains 2 and
the embedding/BM25 file formats remain 1. Schema 3 adds:

- `document_catalog.json` with per-document identities, SHA-256 fingerprints,
  metadata and passage counts;
- manifest `files.document_catalog` file record and checksum;
- manifest `build_operation` with full/incremental mode, previous index and
  source identity, fallback reason, change counts, passage/embedding reuse counts,
  duration and source-revalidation flag.

Schema-2 indexes remain readable. A same-source schema-2 index is loaded as a
legacy persisted cache for normal startup and `cache-only`; it is never used as
an incremental reuse source. A schema-3 rebuild or update is required to obtain
the catalog and reuse metadata. A schema-2 index whose source changed leads to a
complete schema-3 build in incremental mode, with an explicit fallback. An
unsupported schema version is rejected.

The extra metadata is modest but measurable: the 20-document base index is
181,850 bytes with a 6,362-byte catalog (318.1 bytes/document); the 100-document
generated index has a 359,874-byte complete generation and a 29,995-byte catalog
(299.95 bytes/document). The catalog stores metadata, not a second copy of source
text or vectors. Reusing a source changes the new entry and leaves the old base
entry on disk, so the scenario cache includes both generations; this is a real
storage overhead, not hidden by the timing.

## 14. Safe publication and source snapshot revalidation

The existing temporary generation, manifest checksum, validation, atomic current
pointer, build lock and last-valid-generation model are preserved. A candidate is
written under `.build-*`, validated, then the source is reread and its fingerprint
compared with the original loaded snapshot immediately before publication. If
the source changed during processing, the candidate is discarded and the previous
current pointer is preserved.

Source revalidation is deliberately a second full read of the included source. It
is not a filesystem watcher and it does not lock the source directory. There is
still a small unavoidable race between the final revalidation and the pointer
write; the implementation rejects the detected cases and does not claim a
snapshot filesystem isolation guarantee.

## 15. Failure handling

The tests and benchmark cover:

- a source changed during processing, rejected before publication;
- a corrupt previous embedding file, rejected and followed by a complete rebuild;
- an incompatible chunking/tail/context configuration, forcing a complete rebuild
  with no embedding reuse;
- source changes and corrupt candidate entries together;
- stale and abandoned build artifacts recovered by the existing lifecycle;
- a failed candidate leaving the previous valid pointer intact;
- legacy schema-2 loading without unsafe incremental reuse.

```mermaid
flowchart TD
  A[Previous valid current pointer] --> B[Candidate .build-*]
  B --> C{Validation + source revalidation}
  C -- pass --> D[Publish current.json]
  D --> E[New valid generation]
  C -- fail --> F[Remove candidate]
  F --> A
```

The previous entry is not deleted when a new source-identity entry is published.
Disk usage therefore includes old and new entries until a future eviction policy
is implemented. Phase 14 does not add an eviction or quota policy.

## 16. API and frontend observability

`/api/info` now exposes:

- `index_lifecycle.schema_version`;
- `last_index_operation`, with mode, previous index, previous source, fallback
  reason, document changes, passage counts, embedding counts and duration;
- source revalidation state.

The current lifecycle fields remain the source of current state. The last
operation is persisted build metadata and may be older than the current process.
The **About this lab** panel labels it **Last index operation** and notes that it
describes the build that produced the active index, while **Index startup mode**
describes the current process. These are deliberately separate to avoid
presenting historical build statistics as current runtime activity.

The frontend validator accepts optional schema/operation fields. Existing
fixture, unit and real-backend integration tests continue to cover search,
comparison, identifier, document and Markdown safety behavior.

## 17. Controlled experimental methodology

The public fixture is `datasets/incremental-indexing`, with 20 frozen documents,
63 baseline heading-128/0 passages, explicit mutations S0–S5, duplicate content
under distinct identities, eight labeled queries and expected catalogs/passages.
The percentage scenarios use a deterministic generated 100-document collection
with one baseline passage per document, created by the harness (and by
`generate_100.py`). Each modification adds a second passage to the modified
document, which is why the S6-S11 totals are 101, 105, 110, 125, 150 and 200
rather than remaining at 100.

The benchmark uses:

- S0–S5 and S12/S13 on the 20-document fixture;
- S6–S11 on the 100-document generated collection;
- S0 and S2 with three repeated library runs, every other scenario once;
- a complete rebuild with an empty cache and an incremental update with a copy of
  the base schema-3 cache;
- the same source root, model and processing configuration for both paths;
- a Phase 13 contextual/tail configuration for S12 and C1 (S2 under context).

The S12 configuration is a metadata-compatibility test, not a new model download.
No actual model-change experiment was run. The benchmark uses the in-process
library and does not claim process-startup timings; Phase 12's process harness is
the separate process-readiness reference. The OS page cache was not dropped.
All measurements are on the recorded CPU/model and a single machine.

## 18. Benchmark execution

The benchmark command is in Section 6. The clean artifact is
[`benchmarks/chapter-14-incremental-indexing.json`](../benchmarks/chapter-14-incremental-indexing.json).
It records `tested_git_revision` `400dd96a938a706e64b30d5742788acdba23451f`
and `git_worktree_dirty: false`. The implementation commit was clean when the
artifact was produced; subsequent documentation commits may move HEAD, while the
benchmark's tested revision remains explicit.

The harness records source discovery/read/normalization/fingerprinting, model
load, previous-index load, change planning, passage generation, embedding reuse
and generation, semantic assembly, BM25 reconstruction, serialization, candidate
validation, publication and total library time. It records persistent sizes and
catalog metadata. It does not report stages it did not measure.

## 19. Performance results

The clean artifact's complete-rebuild (`Full`) and incremental (`Inc`) times are
library times including source preparation, model load, validation and
publication. Reuse percentages are embedding counts, not passage counts. S0 is a
compatible load, not a new update.

| Scenario | Docs (prev→cur) | Change | Full ms | Inc ms | Speedup | Embeddings reused / total |
|---|---|---|---:|---:|---:|---:|
| S0 | 20→20 | 0% | 779.71 | 99.23 | 7.86× | 63/63 (100%) |
| S1 | 20→21 | 5% | 855.16 | 195.65 | 4.37× | 63/64 (98.44%) |
| S2 | 20→20 | 5% | 811.12 | 216.06 | 3.75× | 60/64 (93.75%) |
| S3 | 20→19 | 5% | 792.58 | 102.84 | 7.71× | 60/60 (100%) |
| S4 | 20→20 | 5% | 791.60 | 118.68 | 6.67× | 63/63 (100%) |
| S5 | 20→20 | 20% | 874.04 | 240.63 | 3.63× | 57/62 (91.94%) |
| S6 | 100→100 | 1% | 1,578.13 | 211.91 | 7.45× | 99/101 (98.02%) |
| S7 | 100→100 | 5% | 1,738.38 | 304.37 | 5.71× | 95/105 (90.48%) |
| S8 | 100→100 | 10% | 1,763.23 | 453.64 | 3.89× | 90/110 (81.82%) |
| S9 | 100→100 | 25% | 1,900.93 | 864.81 | 2.20× | 75/125 (60.00%) |
| S10 | 100→100 | 50% | 2,149.22 | 1,527.26 | 1.41× | 50/150 (33.33%) |
| S11 | 100→100 | 100% | 2,738.52 | 2,840.75 | 0.96× | 0/200 (0%) |
| S12 | 20→20 | config | 869.15 | 946.70 | 0.92× | 0/64 (0%) |
| S13 | 20→20 | corrupt | 805.49 | 882.48 | 0.91× | 0/64 (0%) |
| C1 | 20→20 | 5% context | 897.97 | 196.78 | 4.56× | 60/64 (93.75%) |

For the 20-document fixture, S0–S4 are small-change workloads; S5 is a mixed
20% change. For the 100-document generated collection, the first tested
complete-faster point in the committed clean artifact is S11 (100% modified).
That point is near parity: the Phase 14A verification rerun at `f96a7ba` found
the ordering reversed (incremental slightly faster). The committed clean
artifact remains authoritative, and neither run establishes a general exact
crossover. The observed point is specific to this small generated collection,
this CPU, this model, the cache state and these runs; no adaptive threshold is
implemented. The artifact reports no complete-faster point at lower percentages.
S12/S13 are fallback
workloads and are slower than a direct complete rebuild because the incremental
request first probes/loads persistence state, discovers the unsafe previous
state and then rebuilds.

The measured results show the expected pattern: embedding reuse is the main
incremental benefit, but previous-index loading, planning, full BM25
reconstruction, serialization and validation remain. At high changed fractions
those fixed and global costs dominate. The benchmark does not claim statistical
significance from single or three-run samples.

## 20. Retrieval correctness results

The artifact's `correctness.all_equal` is true for every scenario. The comparison
covers:

- equal index IDs for incremental and complete builds of the same collection;
- document counts and passage membership/order;
- source text and provenance metadata;
- semantic input, BM25 input, context metadata and token counts;
- embedding dimensions and maximum absolute embedding difference (tolerance
  `1e-5`);
- BM25 passage membership;
- semantic, BM25 and hybrid query result parity;
- exact identifier outcomes.

The 20-document fixture runs eight frozen queries; the 100-document generated
collection runs six. The Phase 13 contextual/tail configuration is exercised by
S12 and C1. The same-content duplicate docs in `quality/calibration*.md` test the
ambiguous-rename policy. The rename with title context test verifies that an
embedding is not reused when the semantic input changes.

Historical regression verification at the Phase 14 revision reproduced Phase 9
with zero non-timing differences and Phase 11 with only the five known
`semantic_index_json_bytes` +47 differences (the Phase 12 FNV→SHA-256 source
fingerprint representation). Retrieval metrics, rankings, passage counts and
query results are unchanged. Historical benchmark artifacts were not overwritten.

## 21. Real-world acceptance

The optional private development collection acceptance was **not** run in Phase 14. The
public dataset and generated benchmark were used instead. The earlier private
acceptance remains a Phase 12/13 historical record; no new private source text,
query text, titles, filenames, relative paths, absolute paths or unapproved
private identifiers are published here. The private acceptance is not required
for the public reproduction and was not used to claim Phase 14 performance. It
remains an open validation opportunity if the owner authorizes a limited
acceptance later.

## 22. Limitations

- **No process-startup measurement in the Phase 14 harness.** The artifact records
  in-process library operations; the Phase 12 process harness measured process
  readiness. This limitation is explicit in the artifact.
- **Single machine and model.** The numbers are not universal. No GPU, other model,
  other tokenizer or other CPU was tested.
- **Small generated percentage collection.** The 100-document generated collection
  has one passage per document at baseline; it is a controlled workload, not a
  large production corpus.
- **No actual model-change experiment.** Model/tokenizer changes were tested as
  compatibility metadata and force fallback; no alternate model weights were
  downloaded.
- **Full BM25 reconstruction.** Lexical work is not incrementally maintained.
- **No passage-level reuse inside modified documents.** Modified documents
  regenerate all affected passages and embeddings.
- **No watcher, eviction, quota, reader lease or Windows crash-replacement
  guarantee.** Old source-identity entries remain on disk. Concurrent publication
  has the existing limits.
- **Source snapshot race.** Source revalidation is a final reread immediately
  before publication; it detects mutations it observes but is not a filesystem
  snapshot transaction.
- **Private acceptance not rerun.** The public artifact has no new private
  evidence.
- **No statistical significance claims.** S0/S2 use three runs; other scenarios use
  one. The crossover is an observation, not a general threshold.
- **Hidden state.** The OS page cache was not dropped. Full and incremental use
  the same source and model but separate caches.

## 23. Troubleshooting

- **“No compatible persisted directory index was found”** — use
  `DIRECTORY_INDEX_MODE=rebuild` once to create a schema-3 index, or run
  `incremental` and inspect `last_index_operation.fallback_reason`.
- **A schema-2 index loads but does not reuse** — expected. Schema-2 has no
  document catalog. Run a schema-3 rebuild/update; the source baseline is
  preserved.
- **A rename becomes delete-and-add** — inspect the content SHA-256 multiplicity.
  Identical content under multiple identities is intentionally conservative.
- **A renamed document regenerates embeddings** — its semantic input changed
  (for example, a title-context prefix). This is correct; do not force reuse by
  passage ID.
- **`DIRECTORY_INDEX_MODE=incremental` falls back** — read
  `last_index_operation.fallback_reason` and the plan. Configuration changes,
  corrupt candidates and no schema-3 candidate all force a complete rebuild.
- **A source change during processing is rejected** — the candidate is discarded
  and the old current pointer remains. Rerun after the source is stable.
- **Disk use grows** — the old source-identity entry remains. Remove it with
  `index remove` only after confirming no running process needs it. Phase 14 has
  no automatic eviction.
- **`index plan` does not load the model** — by design. It loads source and the
  previous persisted index, not the embedding model.
- **The normal app is synthetic** — unset `DOCUMENT_SOURCE` (or set it to
  `synthetic`) and restart; the 48-document fixed 128/16 demonstration remains.

## 24. Reader exercises

1. Build a schema-3 baseline index for `datasets/incremental-indexing/source`.
2. Inspect the document catalog and compare its IDs and SHA-256 values with the
   source files.
3. Run `index plan` with no changes and confirm all documents are unchanged.
4. Append to one document and inspect S2.
5. Run the incremental update and check `last_index_operation`.
6. Compare `embeddings.reused` and `embeddings.generated` with the plan.
7. Create a separate complete rebuild and compare query results and the index ID.
8. Add a document containing a shared term and observe BM25 global-statistic
   changes in a query that also matches unchanged documents.
9. Delete a document and confirm it disappears from semantic, BM25 and hybrid
   results and provenance.
10. Rename a no-heading document under title context and verify that embeddings
    are regenerated when the semantic input changes.
11. Change semantic context settings and confirm the incremental request falls
    back with a compatibility reason.
12. Corrupt an isolated cache copy and verify safe rejection and complete rebuild.
13. Compare cache sizes for S0, S1 and S11; explain old-entry retention.
14. Estimate the crossover for another collection/model and explain why the
    measured S11 point is not a universal rule.
15. Propose a finer-grained passage reuse design for modified documents.

## 25. Future research

- Per-document or per-passage incremental BM25 maintenance with exact global
  statistics and differential tests.
- Finer-grained embedding reuse within modified documents.
- Index compression and compaction of old source-identity entries.
- Reader leases and crash-safe concurrent publication, including Windows.
- Eviction/quota policy and cleanup of superseded source-identity entries.
- Larger, independently labeled public collections and user-task evaluation.
- Actual model/tokenizer changes and cross-platform CPU comparisons.
- Process-level incremental measurement and repeated timings at larger scale.
- Source snapshot isolation or operational locks for mutation-during-indexing.
- A justified automatic rebuild policy only after broader evidence; no such policy
  is implemented in Phase 14.

## Sources

- [Phase 14 benchmark artifact](../benchmarks/chapter-14-incremental-indexing.json)
- [Phase 14 benchmark harness](../backend/examples/evaluate_incremental_indexing.rs)
- [Standalone educational example](../backend/examples/simple_incremental_index.rs)
- [Incremental planner and identity module](../backend/src/incremental.rs)
- [Persistence and incremental lifecycle](../backend/src/directory_index.rs)
- [Phase 14 tests](../backend/tests/incremental.rs)
- [Public incremental dataset](../datasets/incremental-indexing/README.md)
- [Phase 12 persistence guide](12-persistent-directory-indexes-and-performance.md)
- [Phase 13 contextual enrichment guide](13-contextual-passage-enrichment.md)
- [Phase 14 prompt](../prompts/14-incremental-document-indexing.md)
- [Paper 05 — Beyond Full Rebuilds](whitepapers/05-incremental-indexing.md)
- [Run and test guide](RUN-AND-TEST.md)

Phase 14 stops here. Its Phase 14A research paper is [Paper 05](whitepapers/05-incremental-indexing.md). No Phase 15 work was started.
