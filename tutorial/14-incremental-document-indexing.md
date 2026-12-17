# Chapter 14: Incremental document indexing and computational reuse

**Chapter type:** guided implementation study. The completed Phase 14 implementation is in this checkout. The detailed design, validation, benchmark and limitations are in the [Phase 14 guide](../docs/14-incremental-document-indexing.md). The Phase 14A white paper is [Paper 05: Beyond Full Rebuilds](../docs/whitepapers/05-incremental-indexing.md); the guide and [Paper 00](../docs/whitepapers/00-ai-where-it-matters.md) remain the conceptual and implementation references.

## Learning objectives

- Explain the document catalog, content fingerprints and compatibility rules.
- Classify unchanged, added, modified, deleted, renamed and incompatible documents.
- Explain safe passage and embedding reuse and the conservative rename policy.
- Explain why BM25 is reconstructed rather than partially updated.
- Run the incremental educational example, the read-only plan and the controlled benchmark.
- Interpret changed-fraction reuse, fallback and the measured crossover without assuming incremental indexing always wins.

## Prerequisites

Chapters 09–13, the cached model, a built backend and an isolated copy of the public fixture. The public fixture is [`datasets/incremental-indexing`](../datasets/incremental-indexing/README.md). Do not mutate the committed source tree.

## Starting implementation state

Persistent schema-3 indexes, heading-aware chunking, optional context and the directory modes exist. Phase 14 adds a document catalog and build-operation metadata. The application supports the explicit `DIRECTORY_INDEX_MODE=incremental` and the read-only `index plan` command. Legacy schema-2 indexes load, but they are not incremental reuse candidates because they lack a document catalog.

## Concepts

Each document has a path-derived ID, a normalized relative path, a title, source metadata and a SHA-256 content fingerprint. The content fingerprint identifies text; it does not replace document identity. Two files with identical text but different paths have different IDs and provenance. That is why the public fixture includes `quality/calibration.md` and `quality/calibration-copy.md` with identical content.

The planner compares the current documents with the previous schema-3 catalog. Unchanged documents reuse passages and embeddings. Added and modified documents regenerate. Deleted documents are removed. Renames are conservative: a rename is inferred only when a content SHA-256 occurs exactly once in each catalog and the document ID/path changed. Duplicate content becomes delete-and-add. A renamed document can reuse an embedding only when the actual semantic input is identical; a changed title/context invalidates reuse.

Reused vectors must match the model, tokenizer, dimensions, pooling, normalization, chunking, tail balancing, semantic context, passage transform, BM25 identity and catalog version. The vector is checked for expected dimensions and finite, normalized values. Added and modified documents regenerate all affected passages and embeddings. BM25 is always reconstructed from the current valid passage collection because adding, deleting or modifying one document changes collection-wide statistics and can change the scores of unchanged passages.

The new candidate is validated and the live source is reread immediately before publication. A detected source mutation rejects the candidate and preserves the previous current pointer. `incremental` can safely fall back to a complete rebuild when no reusable schema-3 candidate is available, when compatibility differs or when the previous candidate is corrupt. The fallback reason is recorded.

## Architecture and files

- [`backend/src/incremental.rs`](../backend/src/incremental.rs) — document catalog, change counts, plan, operation metadata and document fingerprints.
- [`backend/src/directory_index.rs`](../backend/src/directory_index.rs) — schema-3 persistence, candidate discovery, embedding reuse, BM25 reconstruction, source revalidation and publication.
- [`backend/examples/simple_incremental_index.rs`](../backend/examples/simple_incremental_index.rs) — simplified executable planning example.
- [`backend/examples/evaluate_incremental_indexing.rs`](../backend/examples/evaluate_incremental_indexing.rs) — controlled benchmark.
- [`docs/14-incremental-document-indexing.md`](../docs/14-incremental-document-indexing.md) — full design and measured results.

The public dataset includes frozen documents, expected catalogs/passages, queries, S0–S13 mutations and a deterministic 100-document generator.

## Standalone example

[`simple_incremental_index.rs`](../backend/examples/simple_incremental_index.rs) is executable without loading the model or persisting an index. It uses one simplified passage per document so identity, fingerprints and the change plan are easy to inspect.

Run the following commands from the repository root. The example and benchmark load the cached model:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example simple_incremental_index
```

Representative output:

```text
current documents:  20
unchanged:          17
added:              1
modified:           1
deleted:            1
renamed:            1
simplified passages reused: 17 of 20; removed: 3
...
Constructing the updated simplified logical collection...
Updated logical passages: 20
Reused simplified passages: 17; generated/remapped: 3

This example uses one passage per document and does not embed or persist anything.
```

The production path reuses actual passages and embeddings only after compatibility, document-preparation and semantic-input checks. It reconstructs complete BM25, validates the candidate and publishes it atomically.

## Explanation of the example

The example demonstrates that document change classification is deterministic and happens before expensive inference. It deliberately uses a different simplified passage model; it is not a production performance measurement. The exact same content under two paths is handled conservatively. The output's `renamed` document is only a safe rename under the unique-content rule.

## Progressive walkthrough

1. Run the simple example and inspect the classification.
2. Create an isolated source copy and build a schema-3 baseline cache:

   ```sh
   cp -R datasets/incremental-indexing/source /tmp/semanticbench-incremental-source
   DOCUMENT_SOURCE=directory \
   DOCUMENT_ROOT=/tmp/semanticbench-incremental-source \
   DATASET_NAME=incremental-indexing-v1 \
   DIRECTORY_INDEX_DIR=/tmp/semanticbench-incremental-cache \
   cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
     --bin semanticbench -- index rebuild
   ```

3. Run the read-only planner. It loads source and the previous index but not the model and publishes nothing:

   ```sh
   DOCUMENT_SOURCE=directory \
   DOCUMENT_ROOT=/tmp/semanticbench-incremental-source \
   DATASET_NAME=incremental-indexing-v1 \
   DIRECTORY_INDEX_DIR=/tmp/semanticbench-incremental-cache \
   cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
     --bin semanticbench -- index plan
   ```

4. Use a scratch backend with a copy of the baseline cache to observe an incremental update. The normal demonstration remains on 8080.
5. Inspect `/api/info` for `last_index_operation`, including mode, change counts, reuse counts, duration and fallback reason.
6. Compare an incremental update with an independent complete rebuild using the benchmark.

## Complete commands

```sh
# Public benchmark; writes a temporary output.
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_incremental_indexing -- \
  --output /tmp/chapter-14-incremental-indexing.json

# Read-only plan; no model load and no publication.
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=datasets/incremental-indexing/source \
DATASET_NAME=incremental-indexing-v1 \
DIRECTORY_INDEX_DIR=/tmp/semanticbench-plan-cache \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --bin semanticbench -- index plan
```

Use a temporary cache and an isolated source copy for mutations. Never point mutation experiments at the committed baseline.

## Expected output

- The simple example classifies S5-style changes: 17 unchanged, one added, one modified, one deleted and one renamed in its simplified view.
- `index plan` prints a JSON plan with previous/current source identity, compatibility, fallback, document counts and reusable passage/embedding counts.
- An incremental update reports mode `incremental` and counts for reused/generated/removed embeddings and passages.
- A schema-2 index loads but is not reused for incremental processing; a schema-3 conversion is required.
- A fallback reports `mode: "full"` and a reason.

## Experimental observations

In the clean Phase 14 artifact, S2 (one of 20 documents modified) reused 60 of 64 embeddings (93.75%), with 811.12 ms complete rebuild versus 216.06 ms incremental. S6 (one of 100 modified) reused 99 of 101 embeddings (98.02%), with 1,578.13 ms versus 211.91 ms. At S11 (all 100 modified), complete rebuild was slightly faster (2,738.52 ms versus 2,840.75 ms); the measured crossover is at 100% for this small generated workload, not a universal threshold. S12 and S13 fell back because of incompatible configuration and a corrupt previous index. All 15 scenarios had identical incremental and complete-rebuild retrieval.

The Phase 14 harness measures in-process library stages, not process startup. It uses one machine and one model. The OS page cache was not dropped.

## Testing instructions

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test incremental
```

The 12 incremental tests cover reuse/equivalence, no-change loading, deterministic planning, duplicate-content rename handling, same-size/same-timestamp changes, incompatible/corrupt fallback, source-mutation rejection, legacy schema-2 loading, Phase 13 context compatibility and changed-title embedding invalidation. The API tests also cover the operation-metadata separation.

## Troubleshooting

- **Every document is classified as added/incompatible.** Check the previous schema, model, chunking and context settings. Schema 2 is not an incremental candidate.
- **A rename became delete-and-add.** Duplicate content under multiple paths is intentionally conservative.
- **A renamed document regenerated embeddings.** The semantic input changed, for example a title-context prefix.
- **Incremental fell back.** Read `index plan` or `last_index_operation.fallback_reason`.
- **The source changed during processing.** The candidate is rejected; wait for stable source and rerun.
- **Disk usage grows.** Old source-identity entries remain until explicit removal; no automatic eviction is implemented.
- **The default application no longer shows synthetic data.** Remove the `DOCUMENT_*` variables and restart; the synthetic 48-document demonstration is the default.

## Known limitations

- No filesystem watcher, continuous indexing or distributed indexing.
- BM25 is fully reconstructed, not incrementally patched.
- No passage-level reuse inside a modified document.
- Conservative rename handling; ambiguous content is delete-and-add.
- Old cache entries are retained; no automatic eviction/quota/reader lease.
- Source revalidation is a final reread, not snapshot isolation.
- One CPU model and small public workload; the crossover is an observation, not a policy.
- Paper 05 (Phase 14A) is the research study. The independent Phase 15 audit, Phase 15A remediation and Phase 15B independent verification are complete; Phase 16 publication preparation is complete.

## Reader exercises

1. Run the simple example and identify which cache-state change each count represents.
2. Change one isolated document and inspect `index plan`.
3. Change only a computed context setting and observe the fallback.
4. Corrupt an isolated cache copy and confirm safe rejection.
5. Compare an incremental update with a complete rebuild at 1%, 10%, 50% and 100% changed.
6. Explain why embedding reuse percentage is not total application-time reduction.

## Related AI development prompts

- [Phase 14 implementation prompt](../prompts/14-incremental-document-indexing.md)
- [Paper 00 prompt](../prompts/14b-introductory-ai-architecture-whitepaper.md)

## Related white papers

- [Paper 00 — AI Where It Matters](../docs/whitepapers/00-ai-where-it-matters.md)
- [Paper 05](../docs/whitepapers/05-incremental-indexing.md) is the Phase 14A analysis. The Phase 14 guide and benchmark remain the implementation evidence.

## Summary

Incremental indexing reuses compatible document work and reconstructs the global pieces that cannot safely be reused. Its benefit is largest when changes are small; its global overhead and safety checks make it slower at high change fractions. Correctness, compatibility, source stability and fallback observability are the first requirements.

## Next

The guided tutorial sequence ends here. Continue with the [learning-path cross-reference matrix](../docs/LEARNING-PATH-MATRIX.md), the [Phase 14C reconciliation report](../docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md), and the [Phase 15 audit handoff](../docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md#10-phase-15-audit-handoff). No Chapter 15 is planned. The independent Phase 15 audit, Phase 15A remediation and Phase 15B independent verification are recorded in [docs/audit](../docs/audit/README.md); Phase 16A privacy remediation is recorded in [docs/PHASE-16A-RELEASE-READINESS.md](../docs/PHASE-16A-RELEASE-READINESS.md) (with the historical Phase 16 record in [docs/PHASE-16-PUBLICATION-READINESS.md](../docs/PHASE-16-PUBLICATION-READINESS.md)), and the historical [Phase 14C handoff](../docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md#10-phase-15-audit-handoff) remains available.

## Chapter navigation

**Previous:** [Chapter 13 — Contextual passage enrichment](13-contextual-passage-enrichment.md) · **Tutorial index:** [tutorial/README.md](README.md) · **Next:** [End of tutorial sequence; see the learning-path matrix](../docs/LEARNING-PATH-MATRIX.md)
