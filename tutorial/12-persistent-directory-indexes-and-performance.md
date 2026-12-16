# Chapter 12: Persistent directory indexes and performance

**Chapter type:** guided implementation study. The completed Phase 12 implementation is in this checkout. The detailed design, validation rules, measurements and limitations are in the [Phase 12 guide](../docs/12-persistent-directory-indexes-and-performance.md) and [Paper 03](../docs/whitepapers/03-index-persistence-and-performance.md).

## Learning objectives

- Explain why source identity and compatibility are required before reusing an index.
- Describe the schema, manifest, checksums, generation and current pointer.
- Distinguish `auto`, `rebuild`, `cache-only` and later `incremental`.
- Run the cross-process persistence demonstration.
- Interpret cold and warm startup without confusing process readiness with library stages.

## Prerequisites

Chapters 09–11, a cached model, a built backend and a directory collection. The demonstration uses the public fictional collection.

## Starting implementation state

Directory mode and heading-aware chunking exist. The current checkout includes schema 3 and Phase 14 incremental metadata; Phase 12 introduced schema 1 and validated complete generations. The current schema-3 format is documented in the [Phase 14 guide](../docs/14-incremental-document-indexing.md). Schema-2 indexes are readable for legacy loading but cannot be incremental reuse sources.

## Concepts

A source fingerprint is a SHA-256 over the dataset name, inclusion rules, normalization, sorted documents, paths, content digests and sizes. The source root itself is excluded. A compatibility identity adds the model, revision, tokenizer, dimensions, pooling, normalization, semantic format, chunking strategy/limit/overlap, chunking algorithm, tail balancing, semantic/BM25 context, passage transform version and BM25 identity.

The index ID is a SHA-256 over that compatibility object. The cache entry contains immutable generations. A generation has a manifest, documents, passages, semantic index, BM25, versioned little-endian embeddings and, in schema 3, a document catalog. The manifest records file checksums and counts. A small `current.json` pointer names the active generation.

Publication writes a temporary generation, validates the candidate, then replaces the current pointer. The previous valid generation remains available if a replacement fails. A build lock prevents concurrent construction. A `cache-only` request refuses to build. `auto` loads a compatible cache or builds. `rebuild` ignores a compatible cache and publishes a new generation.

Later Phase 14 adds `incremental`, which may reuse compatible passages and embeddings, but still reconstructs BM25 and validates the candidate. The directory cache is an application cache, not a database or source-control replacement. The source tree remains the authority.

## Architecture and files

- [`backend/src/source.rs`](../backend/src/source.rs) — source loading and the SHA-256 fingerprint.
- [`backend/src/directory_index.rs`](../backend/src/directory_index.rs) — compatibility, generation files, validation, publication, modes and CLI support.
- [`backend/src/incremental.rs`](../backend/src/incremental.rs) — schema-3 catalog and change planning.
- [`backend/examples/persistence_demo.rs`](../backend/examples/persistence_demo.rs) — cross-process demonstration.
- [`backend/examples/evaluate_persistence.rs`](../backend/examples/evaluate_persistence.rs) — public performance harness.
- [`backend/src/main.rs`](../backend/src/main.rs) — `index inspect`, `index plan`, `index rebuild`, `index remove`.

## Standalone example

[`persistence_demo.rs`](../backend/examples/persistence_demo.rs) is a standalone cross-process demonstration. It copies the public collection into a temporary workspace, builds and persists an index, starts a fresh `cache-only` child, compares results, modifies one copied document, demonstrates stale detection and cache-only refusal, and rebuilds in `auto` mode.

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo build --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example persistence_demo
```

Representative observed output:

```text
10 documents, 28325 source bytes; fingerprint sha256:bafd3adc...
2. Building and persisting the directory index.
   index: built directory index efe3e973... generation gen-...
   lifecycle: built · missing · initialization 3717.56 ms · footprint 299784 bytes
3. ... 69 passages; baseline results written.
4. Terminating this process and starting a fresh cache-only process.
   warm child loaded 10 documents and 69 passages ...
   identical query results, rankings, provenance, scores, and identifier outcomes.
5. Modifying one copied test document.
6. Detecting the stale index and rebuilding ...
   cache-only startup correctly refused to build ...
   rebuilding with automatic mode.
Demonstration complete. The workspace remains for inspection at ...
```

The values are observations, not guarantees. The demonstration leaves a temporary workspace for inspection; remove it when finished.

## Explanation of the example

The demonstration proves three distinct things: a compatible index can be loaded in a fresh process, the loaded results match the baseline, and a source change invalidates the prior generation. The refusal in `cache-only` is intentional. It is not an error in retrieval; it is the persistence contract.

The `index plan` and `index inspect` commands can inspect cache and planning state without loading the model. `index rebuild` requires directory mode. `index remove` is explicit and refuses a live build lock. In the current checkout, `index plan` is the Phase 14 read-only planning command and is covered in Chapter 14.

## Progressive walkthrough

1. Start the current application with a directory and a temporary cache.
2. Inspect `current.json` and a manifest inside the cache to see the pointer and file records. Do not edit the cache while the server is running.
3. Stop the server, restart with `DIRECTORY_INDEX_MODE=cache-only`, and confirm the load.
4. Change one copied source file and restart in `cache-only`; verify the refusal.
5. Restart in `auto` or `rebuild`; verify the new generation.
6. Use `index inspect` to compare the source fingerprint, compatibility and disk footprint.
7. Read the schema-3 catalog and build-operation metadata in the manifest; Chapter 14 explains how incremental planning uses them.

## Complete commands

```sh
# A temporary cache; never point the demo at committed source.
DIRECTORY_INDEX_DIR=/tmp/semanticbench-persistence-cache \
DIRECTORY_INDEX_MODE=auto \
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=datasets/chunking/docs \
DATASET_NAME=persistence-tutorial \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench

# Inspect the selected cache from another terminal, without loading the model.
backend/target/release/semanticbench index inspect
backend/target/release/semanticbench index inspect <INDEX_ID>
backend/target/release/semanticbench index rebuild
backend/target/release/semanticbench index remove <INDEX_ID>
```

The `DIRECTORY_INDEX_DIR` default is `<backend>/indexes/directory`; runtime settings such as the port, concurrency, cache path and mode are not part of the index compatibility identity.

## Expected output

- A successful build reports an index ID, a generation name and a lifecycle record.
- A `cache-only` load reports the loaded generation and readiness.
- A stale source causes a compatibility failure; `auto`/`rebuild` creates a replacement; `cache-only` refuses.
- A corrupt or incompatible previous index is rejected rather than silently used.
- `index inspect` shows source, compatibility, validation and footprint metadata.

## Integration

Persistence sits behind document preparation and before retrieval. The semantic and BM25 indexes, corpus and identifier map are loaded from the selected generation. `/api/info` reports `index_lifecycle` and `last_index_operation`; the frontend's **About this lab** panel shows the current startup mode separately from the persisted build operation. The default synthetic demonstration does not use the directory cache.

## Testing instructions

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test persistence
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test fingerprint
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test directory_api
```

The tests cover source identity, stale/corrupt handling, cache-only refusal, replacement, atomic publication and API lifecycle fields. The full suite also runs Phase 14 incremental tests.

## Experimental observations

In the public process-readiness measurements, cold startup was 3,818.99 ms and warm startup was 152.79 ms (about 25×). A sanitized private acceptance moved from 896,630 ms cold to 2,280 ms warm (about 393×). These are process-spawn-to-ready measurements that include model loading and source validation, not pure embedding times. The public full-pipeline optimization remained embedding-dominated; the controlled chunking-only optimization improved repeated tokenization work but did not guarantee an end-to-end speedup.

Paper 03 records the 47-byte source-fingerprint representation difference between historical Phase 11 evidence and the later SHA-256 representation. It is a serialized-representation difference, not a retrieval regression.

## Known limitations

- Source snapshot revalidation is a final reread, not filesystem snapshot isolation.
- Old source-identity entries remain unless explicitly removed.
- No automatic eviction, quota or reader-lease protocol.
- No Windows replacement guarantee; the verification machine was Linux.
- The cache contains source text and embeddings and must be protected accordingly.
- The persistent cache is not a database and does not replace source control.

## Reader exercises

1. Explain what would happen if only the chunking overlap changed and `cache-only` was used.
2. List three runtime settings that do not belong in the compatibility identity.
3. Run the demo, inspect the temporary workspace, then remove it.
4. Compare a stale source with a corrupt manifest. Which errors are detected before model loading?
5. Explain why a failed replacement preserves the previous valid index.

## Related AI development prompts

- [Phase 12 implementation prompt](../prompts/12-persistent-directory-indexes-and-performance.md)
- [Phase 12A research prompt](../prompts/12a-index-persistence-and-performance-whitepaper.md)

## Related white papers

- [Paper 03 — The Computational Cost of Local Semantic Search](../docs/whitepapers/03-index-persistence-and-performance.md) (retrospective, published after Paper 04)
- [Paper 00 — AI Where It Matters](../docs/whitepapers/00-ai-where-it-matters.md)

## Summary

Persistent indexes remove repeated document embedding and index construction from a warm start only when source and compatibility validate. The current schema-3 format adds incremental metadata; the complete-generation path remains the fallback. Atomic publication and source revalidation protect the application from stale or partial candidates.

## Next

[Chapter 13 — Contextual passage enrichment and tail balancing](13-contextual-passage-enrichment.md)

## Chapter navigation

**Previous:** [Chapter 11 — Heading-aware document chunking](11-heading-aware-chunking.md) · **Tutorial index:** [tutorial/README.md](README.md) · **Next:** [Chapter 13 — Contextual passage enrichment](13-contextual-passage-enrichment.md)
