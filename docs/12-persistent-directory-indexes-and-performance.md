# Phase 12 — Persistent Directory Indexes and Performance Optimization

Status: Implemented and measured on 2026-12-15. Starting revision: `e3b546f0452452107f6122e5c40c5cd076ecfadb`. This guide is the Phase 12 design, implementation, benchmark and reproducibility record.

> **Retrospective research paper.** [Paper 03: The Computational Cost of Local Semantic Search](whitepapers/03-index-persistence-and-performance.md) analyzes this guide's Phase 12 evidence. Paper 03 is a retrospective Phase 12A publication released after Paper 04 (Phase 13A); its number reflects the Phase 12 position in the series, not publication order. Phase 13 and 13A are complete, and this guide remains the historical Phase 12 record. The closeout statements that Phase 13 had not been started reflect the time of the Phase 12 implementation.
>
> **Phase 14 extension.** [Phase 14 — Incremental Document Indexing](14-incremental-document-indexing.md) extends this persistence record with document-level change planning, schema-3 catalog metadata, safe passage/embedding reuse, complete BM25 reconstruction, source-snapshot revalidation and incremental operating modes. Schema-2 indexes remain readable; schema-3 is required for incremental reuse. This Phase 12 guide's historical measurements and decisions are preserved.

Phase 12 makes directory indexes durable and validates whether a persisted index can be trusted before loading it. It also removes the worst repeated work from heading-aware chunking, adds observable startup progress, and exposes index lifecycle metadata through the API and frontend. The synthetic demonstration remains the default and keeps its 48 documents, 48 passages and fixed 128/16 configuration.

The central question is:

> How can a local information retrieval system avoid unnecessary computational work while preserving retrieval correctness, reproducibility and source provenance?

## Learning objectives

After working through this guide, a reader should be able to:

- explain why an embedding cache needs a deterministic source identity and a separate compatibility identity;
- describe the files, checksums, generation layout and current-pointer publication model;
- compute and inspect a directory source fingerprint and explain what it does and does not detect;
- distinguish source identity, index compatibility and runtime configuration;
- trace the `auto`, `rebuild` and `cache-only` startup paths and explain which failures preserve the last valid index;
- read the lifecycle metadata in `/api/info` and the **About this lab** panel;
- reproduce the cold/warm/stale/corrupt persistence scenarios, the cross-process demonstration and the chunking performance comparison;
- evaluate whether a cache is worth its disk and validation cost for a collection.

The answer has two parts. First, a cache is useful only when the system can prove that it describes the same source, model, chunking and formats. A fingerprint that changes for the wrong reasons, or a compatibility check that ignores one input, silently returns stale or mis-embedded results. Second, persistence may remove embedding work, but startup can still be dominated by passage generation. The work spent producing the same passage text is not automatically cheap just because embeddings are saved.

## 1. In plain English

An embedding is a numerical vector for a passage. Producing it requires passing the passage through the model. For a large collection this is the expensive part of indexing, often many minutes on a CPU.

A persisted index stores those vectors, the passages, the documents and the BM25 statistics on disk. On the next startup the program reads the files instead of running the model over every passage. This is fast, but only if the files still describe the current inputs.

A **source fingerprint** is a deterministic summary of the document collection. It changes when indexed document content, document identity or the inclusion rules change. It is the identity of the input, not its storage location.

A **compatibility identity** combines that source fingerprint with the embedding model, tokenizer, vector format, BM25 configuration and chunking configuration. Its SHA-256 hash is the **index ID**. An index with a different identity is a different cache entry, not an incompatible variant of the same entry.

A **generation** is an immutable directory containing one complete index bundle. A small **current pointer** names the active generation. Publishing a new generation is a pointer update, so a failure while constructing a replacement does not destroy the last valid generation.

The implementation therefore follows a simple rule:

> Reuse only what can be identified and validated. Rebuild when identity or integrity fails. Publish atomically. Never silently reinterpret old bytes.

## 2. Scope and preserved behavior

### 2.1 In scope

- Persistent directory indexes under a cache directory.
- Deterministic SHA-256 source fingerprints for directory collections.
- Compatibility validation across source, model, tokenizer, semantic format, chunking, BM25 and bundle schema.
- Immutable generations, a current pointer, checksums and safe publication.
- `auto`, `rebuild` and `cache-only` startup modes.
- Validation of persisted passages, documents, embeddings, BM25 statistics and provenance.
- A build lock, stale-lock recovery and abandoned temporary-directory cleanup.
- Startup progress for source loading, model loading, passage generation, embedding, index construction, persistence and final readiness.
- Index lifecycle metadata in `/api/info` and the **About this lab** panel.
- `index inspect`, `index rebuild` and `index remove` commands.
- Heading-aware chunking performance improvements with output parity checks.
- A standalone persistence demonstration, a reproducible benchmark harness, automated tests and this documentation.

### 2.2 Explicitly preserved

- The synthetic demonstration: 48 documents, 48 passages, fixed 128/16.
- The Phase 11 directory default: heading-aware, 128 content tokens, zero overlap.
- The chosen embedding model, pinned revision and numerical inference path.
- Existing semantic, BM25 and hybrid ranking semantics, including RRF `k=60` and the exact-identifier hard constraint.
- Passage text and provenance: no generated summaries, no synthetic source text and no silently dropped content.
- Existing benchmark artifacts, white papers, tutorial chapters and historical prompts. Phase 12 writes new artifacts; it does not overwrite Phase 09/10/11 evidence.
- Read-only source access, CPU-only inference and the one-active-collection boundary.

### 2.3 Not added

Phase 12 does not add incremental document-level indexing, filesystem watching, cache eviction, partial semantic-only or BM25-only reuse, multiple simultaneous collections, database storage, a vector database, parent-heading text injection into embeddings, tail balancing, reranking, authentication, a generative LLM or a hosted inference service.

## 3. Architecture

```mermaid
flowchart LR
    SRC[Read-only .md/.txt directory] --> LOADER[Directory loader]
    LOADER --> FP[SHA-256 source fingerprint]
    FP --> ID[Compatibility + index ID]
    ID --> PROBE{Cache probe}
    PROBE -->|compatible and valid| LOAD[Load generation]
    PROBE -->|missing, stale, invalid or forced| BUILD[Build bundle]
    BUILD --> GEN[Immutable generation]
    GEN --> POINTER[current.json]
    LOAD --> IDX[Semantic + BM25 + hybrid]
    LOAD --> META[Lifecycle metadata]
    POINTER --> LOAD
    IDX --> API[Axum API]
    META --> API
    API --> UI[Next.js interface]
    BUILD --> LOCK[Build lock and temp directory]
```

The cache sits beside the application, not inside the source tree:

```text
<DIRECTORY_INDEX_DIR>/
  <64-hex index_id>/
    current.json
    .build.lock                     # only while a build is in progress
    .build-<nonce>-<pid>/           # only while a build is in progress
    gen-<nonce>-<pid>/
      manifest.json
      documents.json
      passages.json
      bm25.json
      embeddings.bin
```

`DIRECTORY_INDEX_DIR` defaults to `<backend>/indexes/directory`. A relative value is resolved against the backend process working directory. An empty value is rejected. The cache path is never written to the API; the API reports the index ID, counts, timings and footprint only.

The generation directory is immutable after publication. The current pointer is the only mutable file in an entry. To replace an index, the builder constructs or rebuilds a complete generation, validates it, then replaces `current.json` and cleans older generations. A process that reads a pointer and opens its generation before cleanup sees either the old complete bundle or the new complete bundle, not a mixture of files from both. Publishing the pointer and removing an old generation are separate operations; there is no reader lease. A concurrent startup that still references a removed generation fails validation and can retry under `auto`; `cache-only` reports the failure. A running server is unaffected because it loads once.

## 4. Persistence format

### 4.1 Files

| File | Purpose |
|---|---|
| `current.json` | Points to the active generation and records the SHA-256 of that generation's manifest. |
| `manifest.json` | Records schema version, index ID, compatibility identity, timestamp, counts and per-file SHA-256 records. |
| `documents.json` | The source documents, with their metadata and text. |
| `passages.json` | The generated passages, including text, document reference, embedding order and passage provenance metadata. |
| `bm25.json` | A compact BM25 representation: format version, tokenizer identity, parameters, document lengths, average length and inverted postings. |
| `embeddings.bin` | Little-endian `f32` embeddings in passage order, with a binary header. |

The manifest stores a `FileRecord` for each generated file: name, byte count and SHA-256. It also records the source identity, model identity, chunking configuration, BM25 identity, semantic format version and bundle schema version. `current.json` records the manifest digest so that a pointer cannot silently accept a different manifest.

`manifest.json` is not just advisory. A missing, malformed or unreadable manifest is a cache error. The current pointer is parsed; its manifest must exist and match its recorded digest. File sizes and digests are checked before the JSON and binary content is interpreted.

### 4.2 Embedding file

`embeddings.bin` starts with a 24-byte header:

```text
bytes 0..8    ASCII magic: SBRDEMB1
bytes 8..12   little-endian u32 format version (currently 1)
bytes 12..16  little-endian u32 dimensions (384)
bytes 16..24  little-endian u64 passage count
then          passage_count * dimensions * 4 bytes of little-endian f32 values
```

The dimensions and count must match the passages and the active model. Every value must be finite, and every vector must have L2 norm within `1e-5` of 1.0. The loader rejects truncated files, trailing bytes, a wrong count, a wrong dimension, non-finite values and non-normalized vectors.

The binary layout is deliberately simple and dependency-free. The repository already stores vectors in JSON for the synthetic demonstration; repeating JSON floating-point text for a large directory would inflate the cache, slow decoding and add avoidable conversion noise. A versioned little-endian header keeps the format inspectable while avoiding those costs.

### 4.3 Why JSON for the other files

Documents, passages and BM25 statistics are stored as JSON because they are read at index construction time and are useful for inspection and tests. JSON is larger than a compact binary representation, but the dominant large payload for this model is the embedding matrix, which is binary. The BM25 file is stored in a compact persisted form rather than serially duplicating every frequency map; the loader reconstructs the information needed for search from lengths and postings.

The format is intentionally not a general database. It is a versioned, checksummed cache owned by this application. It is not a portable interchange format and it is not a source backup.

## 5. Source fingerprinting

The directory source fingerprint is a SHA-256 string with the prefix `sha256:`. Its domain separator is `semanticbench-directory-source-fingerprint-v1`. The input includes, in a defined order:

1. The dataset ID.
2. The source normalization identifier (`utf8-preserve-v1`).
3. Whether hidden paths were included and whether symlinks were followed.
4. The sorted supported extensions (`md`, `txt`).
5. The normalized, sorted exclusion patterns.
6. The document count and total source byte count.
7. Documents sorted by normalized relative path:
   - relative path,
   - document ID,
   - SHA-256 of the normalized document text,
   - normalized text byte length.

The root directory path itself is not part of the fingerprint. Two trees with the same relative paths and content under different roots are the same source, which is useful for copies, worktrees and container mounts. The same tree under a different dataset name is a different source because the dataset name is part of the identity.

The fingerprint detects:

- an added or deleted indexed document,
- a renamed document,
- changed document text,
- changed inclusion or exclusion rules,
- a changed dataset name or normalization,
- a changed source byte total.

It does not change for modifications to unsupported files, excluded files, empty documented files after they are skipped, or hidden paths that are not included. A change that cannot affect an indexed document is not allowed to invalidate the cache. Tests cover these cases, traversal-order independence and the absence of the root path from the fingerprint.

`DocumentMetadata.content_hash` remains `fnv1a64:<16 hex>` because it is an existing per-document field used by existing tests and display. The collection fingerprint is new and uses SHA-256. The two hashes serve different purposes and are not interchangeable.

**Cost.** The fingerprint reads and normalizes every included document on every startup, hashes each normalized text and then hashes the ordered collection. It is O(total included source bytes), not O(1) metadata. On the acceptance machine this cost was about 1 ms for the 10-document public collection and about 147 ms of total source loading for the 1,126-document private collection, of which about 23 ms was the final SHA-256 fingerprint pass after the Phase 12 change. That is small relative to embedding, but it is not free for multi-gigabyte trees. The implementation deliberately does not trust file modification times, because timestamps can be preserved by copies, restores and tools that do not change content. It also does not hash excluded or unsupported files, so unrelated changes do not invalidate the cache.

**Limitations.** The fingerprint is collection-level: one changed document produces a new collection fingerprint and a complete new generation, even though unchanged documents could in principle be reused. It does not implement a Merkle tree, per-document cache entries or a cheap incremental path. It identifies content identity, not authenticity; a malicious actor with write access to both the source and the manifest can rewrite both. Filesystem permissions remain the access-control boundary. File permissions, owner and modification timestamps are not part of the identity because they do not affect indexed text under the documented loader behavior. A content change that normalizes to the same text is intentionally treated as unchanged.

## 6. Compatibility identity and the cache key

The cache key is not the source fingerprint alone. It is the SHA-256 of the serialized `IndexCompatibility` object. The identity separates these dimensions:

| Dimension | Included fields |
|---|---|
| Source | mode, dataset ID, source fingerprint, document count, source bytes, inclusion rules and normalization |
| Model | model ID, pinned revision, tokenizer identity, dimensions, pooling, L2 normalization, maximum sequence tokens |
| Chunking | strategy, maximum tokens, overlap and the chunking algorithm version |
| Semantic format | semantic format version and bundle schema version |
| BM25 | BM25 format version, BM25 tokenizer and parameters (`k1=1.2`, `b=0.75`) |
| Runtime | **Excluded**: port, listen address, concurrency, request limits, cache path and startup mode |

Runtime settings cannot change the meaning of stored vectors or passages, so they do not invalidate an index. Source content, model identity, tokenizer behavior, chunking and all persisted format versions can change meaning, so they are part of the key. The test suite mutates each of these identities and verifies that the resulting index ID differs and that the cache path changes.

The current implementation stores one complete bundle per full compatibility identity. It records component metadata separately, but it does not yet rebuild only the semantic or only the BM25 component of an existing bundle. If the model changes, the passages remain textually the same but the whole bundle is rebuilt under a new index ID. This is a deliberate correctness-first tradeoff:

- one identity and one pointer are simple to reason about;
- no partial bundle can be mistaken for a complete one;
- old generations remain available until cleanup;
- the cost is duplicated passage generation and duplicated BM25 construction on a model-only change.

Partial component reuse would require additional compatibility checks, a more complex publication protocol and evidence that mixed-component generations are safe. It is left as future work, not hidden in a cache hit.

**Three identities.** For clarity:

- **Source identity** answers "what documents and inclusion rules produced this content?" It is the source fingerprint plus the dataset and source mode. It changes when the indexed collection changes.
- **Index compatibility** answers "does this stored bundle have the same meaning under the current model, tokenizer, chunking, BM25 and formats?" It contains the source identity plus all transformation identities.
- **Runtime configuration** answers "how is this process serving?" Port, concurrency, cache path and startup mode belong here. They do not change the bytes or their meaning and are intentionally outside the index ID.

## 7. Cache lookup and validation

On startup with a live source, the system computes the expected compatibility and index ID first. It then looks only at `<DIRECTORY_INDEX_DIR>/<index_id>/`. Missing, incompatible and invalid caches are not loaded.

A successful load validates:

1. The current pointer exists, parses and names a directory generation.
2. The manifest exists, matches the pointer's SHA-256, parses and has the expected schema version and index ID.
3. The manifest's compatibility identity matches the expected identity.
4. All required files exist and their byte counts and SHA-256 records match.
5. Documents, passages and BM25 data parse into their expected shapes.
6. The passage order and document references are valid.
7. Embedding dimensions, count, finite values and normalizations are valid.
8. Passage provenance metadata is internally valid: relative path, section heading, line range, token count and chunking strategy.
9. BM25 lengths, averaged length, postings and document frequencies are consistent.
10. The reconstructed semantic, BM25 and hybrid indexes are aligned with the same passages.

The loader also checks that the source fingerprint in the manifest equals the live source fingerprint before the index is used. If the live source is available, the persisted `documents.json` is checksummed but not parsed for normal startup: the live corpus, which was already read to compute the fingerprint, supplies the document objects. This avoids a second parse while still proving that the persisted document file is intact. The corpus itself has already been validated by the loader. `index inspect` parses the persisted documents and recomputes their fingerprint so it can validate an index without trusting a live source.

A failed validation produces a diagnostic and an invalid-cache status; it does not panic, return a partial index or silently treat old bytes as current. A corrupt or truncated index is rejected. The tests cover truncated embeddings, corrupt passages JSON, missing current pointers, abandoned temporary directories, stale and active build locks, stale sources and failed replacement publication.

## 8. Lifecycle, publication and recovery

### 8.1 Modes

| Mode | Behavior on a compatible valid cache | Behavior on missing, stale or invalid cache |
|---|---|---|
| `auto` | Load it. | Build a new generation. |
| `rebuild` | Ignore it and build a new generation. | Build a new generation. |
| `cache-only` | Load it. | Return an error; do not build. |

`DIRECTORY_INDEX_MODE` defaults to `auto`. `cache-only` is intended for deployments and tests that must fail rather than fall back to an expensive build. `rebuild` is intended for deliberate replacement and for CLI use. A directory cache is never used from the synthetic index files, and synthetic startup never uses the directory cache.

### 8.2 Compatibility outcomes

The API reports `index_lifecycle.compatibility` as the result of the cache probe and initialization decision:

| Value | Meaning |
|---|---|
| `compatible` | A compatible valid persisted index was loaded. |
| `missing` | No complete cache existed for this identity; an index was built. |
| `stale` | A same-dataset index existed but its source identity differed; a new index was built. |
| `incompatible` | A same-dataset index existed with a different semantic configuration; a new index was built. |
| `forced-rebuild` | A cache was ignored because `rebuild` was requested. |
| `invalid-cache` | A cache existed but failed validation; a new index was built. |

The status describes the startup decision, not a claim that the newly built active index is stale or missing. `initialization_mode` says whether the active index was `built` or `loaded`; `validation` says whether it is `valid`. The UI presents these as separate rows.

### 8.3 Publication

A build takes a per-index `.build.lock`, creates a temporary `.build-<nonce>-<pid>/` directory and writes a complete generation into it. It validates the bundle before publication. The final generation directory is renamed into place; `current.json` is replaced atomically via a temporary file and rename. Older generations are removed after the new pointer is durable.

On Unix, directory and pointer publication use rename semantics. On Windows the replacement path is weaker: replacing an existing pointer can require removing the old file before the rename. A crash at that small interval can leave no current pointer, in which case the next `auto` startup rebuilds. The generation files themselves remain complete and are not partially overwritten by the builder. This platform limitation is documented rather than hidden.

### 8.4 Failure preserves the last valid index

A build that fails before publication leaves the previous `current.json` untouched. A build that fails after writing a temporary generation leaves the previous pointer untouched and the temporary directory is cleaned on the next build. Tests simulate a failed replacement in a read-only cache entry and confirm that the current pointer bytes, the valid loaded index and the selected generation are unchanged. The lock and temporary cleanup are designed around the same rule: do not change the live pointer until a complete replacement exists.

### 8.5 Concurrency

A live `.build.lock` prevents another builder from constructing the same index concurrently. A stale lock is recognized by a dead process ID on Linux or by an age greater than six hours as a fallback. Abandoned `.build-*` directories are removed after the lock is acquired. The build lock is held through the build and publication; a concurrent `auto` process may load a valid current generation instead of waiting for a lock when the probe succeeds first.

There is no filesystem watcher. A running process keeps its loaded generation until it is restarted. A long-running process does not discover a pointer replaced by another builder automatically. This is intentional for Phase 12 and is the main boundary before true incremental indexing.

### 8.6 Removal

`semanticbench index remove <INDEX_ID>` removes a selected cache entry after validating the ID format and after refusing to remove a live build that holds the build lock. Removal is explicit; normal startup does not delete other valid generations. The tests inspect, remove and verify that the selected entry disappears while the source documents remain.

## 9. Operation and observability

### 9.1 Environment

| Variable | Default | Meaning |
|---|---|---|
| `DIRECTORY_INDEX_DIR` | `<backend>/indexes/directory` | Cache root. Relative paths resolve against the process working directory. |
| `DIRECTORY_INDEX_MODE` | `auto` | `auto`, `rebuild` or `cache-only`. |
| `DOCUMENT_SOURCE` | `synthetic` | `directory` activates the directory loader and the cache. |
| `DOCUMENT_ROOT` | required in directory mode | Read-only source tree. |
| `DATASET_NAME` | root directory name | Collection identity. |
| `DOCUMENT_EXCLUDE` | unset | Exclusions participating in the source identity. |
| `DOCUMENT_CHUNK_STRATEGY` | `heading` | Directory chunking strategy. |
| `DOCUMENT_CHUNK_TOKENS` | `128` | Content token budget, 1–254. |
| `DOCUMENT_CHUNK_OVERLAP` | `0` | Overlap, less than the token budget. |

The cache directory is Git-ignored. A real cache must not be committed. The default synthetic indexes are also Git-ignored and are separate from the directory cache.

### 9.2 CLI

```sh
# Inspect all cached directory indexes. With a live directory source the
# compatibility fields are evaluated; without one they read "not evaluated".
backend/target/release/semanticbench index inspect

# Inspect one selected index ID.
backend/target/release/semanticbench index inspect <INDEX_ID>

# Ignore compatible caches and build a replacement.
backend/target/release/semanticbench index rebuild

# Remove an explicitly selected cache entry.
backend/target/release/semanticbench index remove <INDEX_ID>
```

`index inspect` prints validation, compatibility, source fingerprint, dataset, model, chunking, counts, creation time, format version, footprint and current generation. It does not print absolute source paths. `index rebuild` requires directory mode and refuses to run in synthetic mode. `index remove` operates on the selected cache entry, not on the source tree.

### 9.3 Progress

Directory startup writes progress to standard error. Stages include document discovery, loading documents, source fingerprint calculation, cache probing, model loading, passage generation, embedding, semantic index construction, BM25 construction, validation/persistence, final readiness verification and application ready.

Progress is throttled: at most about ten-percent updates for document counts, batch updates for embeddings and a two-second time throttle for longer stages. It prints the final state for each stage. It deliberately does not estimate a remaining time because CPU inference duration depends on machine, batch size, compilation profile and concurrent load. The source summary and a final `startup: source ... model ... indexes ... total ...` line go to standard output.

Synthetic startup does not print directory progress; it keeps the lightweight existing path. Progress is a human-readable view, not the benchmark data source. The benchmark harness and API timings are the machine-readable evidence.

### 9.4 API and frontend

`GET /api/info` adds `index_lifecycle` with:

- `initialization_mode`: `built` or `loaded`,
- `compatibility`: the cache-probe outcome,
- `validation`: `valid`,
- `index_id`: the 64-character identity or `null`,
- `build_timestamp_unix_ms`: the persisted manifest timestamp,
- `initialization_ms`: index loading or construction time, excluding source loading and model loading,
- `disk_footprint_bytes`: the selected bundle footprint.

The existing `index_build_ms` field remains for compatibility. The frontend **About this lab** panel displays the startup mode, compatibility, validation, creation time, initialization time, footprint and a shortened identity. The search workspace otherwise preserves its existing behavior.

The API never returns an absolute source path, cache path, private filename or index file name. The source path shown in a result is the normalized relative path already used by Phase 11. A cache identity is a hash, not a path.

### 9.5 Implementation excerpts

The following excerpts are from the current implementation and show the main mechanisms. Function bodies are shortened with `// ...` where the surrounding code is routine validation or bookkeeping.

**Source fingerprint.** The digest includes the domain version, dataset, inclusion rules, counts and sorted document identities plus text digests:

```rust
pub fn source_fingerprint(corpus: &Corpus, inclusion: &SourceInclusion) -> String {
    let mut hasher = Sha256::new();
    feed_string(&mut hasher, b"semanticbench-directory-source-fingerprint-v1");
    feed_string(&mut hasher, corpus.dataset_id.as_bytes());
    feed_string(&mut hasher, inclusion.normalization.as_bytes());
    hasher.update([u8::from(inclusion.hidden_paths_included)]);
    hasher.update([u8::from(inclusion.follow_symlinks)]);
    feed_list(&mut hasher, &inclusion.supported_extensions);
    feed_list(&mut hasher, &inclusion.exclusion_patterns);
    // count and source-byte totals
    // ...
    let mut documents: Vec<_> = corpus.documents.iter().collect();
    documents.sort_by(|left, right| {
        let left_path = left.metadata.as_ref()
            .map_or(left.id.as_str(), |metadata| metadata.relative_path.as_str());
        let right_path = right.metadata.as_ref()
            .map_or(right.id.as_str(), |metadata| metadata.relative_path.as_str());
        left_path.cmp(right_path)
    });
    for document in documents {
        // relative path, document id, normalized text digest and text length
        // ...
    }
    format!("sha256:{:x}", hasher.finalize())
}
```

**Compatibility and index identity.** The entire compatibility object is serialized deterministically and hashed. Runtime settings are not fields of this object:

```rust
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexCompatibility {
    pub schema_version: u32,
    pub semantic_format_version: u32,
    pub source: SourceIdentity,
    pub model: ModelIdentity,
    pub chunking: DirectoryChunkConfig,
    pub chunking_algorithm: String,
    pub bm25: Bm25Identity,
}

pub fn index_id(compatibility: &IndexCompatibility) -> String {
    let bytes = serde_json::to_vec(compatibility).expect("index compatibility is serializable");
    format!("{:x}", Sha256::digest(bytes))
}
```

**Probe and lifecycle decision.** The probe result determines whether the model and indexes are loaded, whether the cache-only mode fails, or whether a build proceeds under the lock:

```rust
let initial_lookup = if settings.mode == DirectoryIndexMode::Rebuild {
    None
} else {
    Some(cache_lookup(&entry_root, &compatibility, &loaded.corpus))
};
match initial_lookup {
    Some(CacheLookup::Loaded(index)) => {
        return finish_loaded(
            index,
            &index_id,
            chunking,
            timings,
            vec![format!("loaded compatible persisted directory index {index_id}")],
            total_start,
            progress,
        );
    }
    Some(CacheLookup::Missing) if settings.mode == DirectoryIndexMode::CacheOnly => {
        return Err(invalid("no compatible persisted directory index was found; cache-only startup refuses to build"));
    }
    // missing, invalid and forced-rebuild paths record the compatibility outcome
    // ...
}
let _build_lock = BuildLock::acquire(&entry_root)?;
cleanup_abandoned_artifacts(&entry_root)?;
```

**Publication.** A complete temporary generation is validated, renamed into place and only then made current:

```rust
let generation_path = entry_root.join(&generation);
fs::rename(&temp_dir, &generation_path)?;
let pointer = CurrentPointer {
    index_id: manifest.index_id.clone(),
    generation: generation.clone(),
    manifest_sha256: sha256_hex(&manifest_bytes),
};
write_current_pointer(entry_root, &pointer)?;
if let Err(error) = cleanup_old_generations(entry_root, &generation) {
    eprintln!("warning: could not clean old directory index generations: {error}");
}
```

**Before and after: the chunking hot path.** Phase 11 repeatedly tokenized candidate windows and re-counted final windows:

```rust
// Phase 11, simplified:
if fits(tokenizer, &text[start_byte..piece.end_byte], budget)? {
    current = Some((start_byte, piece.end_byte, budget));
    continue;
}
let (token_count, _) = token_counts(tokenizer, &text[start_byte..end_byte])?;
```

Phase 12 reuses section offsets when the boundary guard allows it, and otherwise bounds the tokenizer pass:

```rust
// Phase 12, simplified:
if let Some(offsets) = offsets {
    if let Some(fit) = fast_window_fit(
        text, section, section_text, offsets, start_byte, end_byte, budget,
    ) {
        return Ok(fit);
    }
}
let offsets = bounded_token_offsets(
    tokenizer, &text[start_byte..end_byte], budget, profile,
)?;
let tokens = offsets.len();
```

`fast_window_fit` refuses the fast path when the candidate boundary is not whitespace-aligned, when the byte range is outside the section, or when a token crosses the boundary. `bounded_token_offsets` truncates the tokenizer input after a whitespace-aligned cut once it has enough tokens. Both fall back to the exact tokenization path when the conditions are not proven. The production path passes a disabled profile so counters and timing collection are not on the hot path.

## 10. Heading-aware chunking performance

### 10.1 Baseline finding

The Phase 11 heading-aware implementation was correct but dominated by tokenization. Its window-fitting helpers repeatedly tokenized the same section prefixes, retokenized the current window to count final tokens, and tokenized oversized pieces from their starts while searching for a split. On the private development collection tree the baseline heading run tokenized about **666.9 MB** of text through **98,849** tokenizer calls, with **24,533** fits checks and about **219.7 MB** of fit-check bytes. The fixed reference tokenized about **18.4 MB** through **34,376** calls. The baseline heading wall time was about **246.3 seconds**, compared with **11.56 seconds** for fixed 128/0 and a ratio near **21.3×**. The largest document contributed a disproportionate share because long sections repeatedly copied and tokenized the same prefix while checking candidate windows.

The chunker did not need to change passage boundaries. It needed to stop asking the tokenizer for the same information.

### 10.2 Changes

- Section preparation computes token offsets once and reuses them for fit checks.
- `fast_window_fit` can decide a fit from section offsets when the candidate window starts and ends at safe whitespace boundaries; otherwise it falls back to the exact tokenizer path.
- Oversized-section and oversized-piece splitting uses a bounded tokenizer pass that cuts at a whitespace boundary after at most the budget plus one token, rather than tokenizing the whole remaining section.
- The current window token count is cached, removing a final retokenization.
- A `ChunkingProfile` records calls, bytes, fits checks, pieces, sections and stage timings for the benchmark. Profiling is disabled on the production path.

The fast path is guarded by the actual tokenizer and whitespace boundaries. It is not a claim that every tokenizer is word-local. If the guard does not hold, the code falls back to the exact path. The tokenizer identity remains part of the compatibility key, so a future model or tokenizer change cannot silently reuse a differently chunked index.

### 10.3 Correctness evidence

The optimized public output matches the Phase 11 snapshot byte-for-byte for all five published configurations:

| Configuration | Passages |
|---|---:|
| fixed 128/0 | 57 |
| fixed 128/16 | 71 |
| heading 128/0 | 69 |
| heading 128/16 | 73 |
| heading 254/32 | 48 |

The snapshot test compares IDs, text, metadata, line ranges, heading paths, token counts and chunking strategy. The optimized private heading-128/0 output has the same aggregate digest as the baseline (`eb39356f82980b792f647498a010c7c0c45a4e819b621ff50fd7e0d5a647cba0`, 19,369 passages), and the fixed-128/0 output retains its baseline digest (`ec68028896e315e1743d6f1f9a2b50089d9c75f93f0eeaaf2c33b5b66071b36d`, 16,612 passages). The fixed path intentionally retains its original behavior.

### 10.4 Measured improvement

| Measurement | Heading baseline | Heading optimized | Fixed 128/0 baseline | Fixed 128/0 after |
|---|---:|---:|---:|---:|
| Wall time (public `profile_chunking`) | 96.06 ms | 65.80 ms | 57.74 ms | 58.38 ms |
| Wall time (public harness, current only) | — | 51.10 ms | — | 60.69 ms |
| Wall time (private 1,126-doc collection) | 246,290.03 ms | 16,148.89 ms | 11,563.32 ms | 11,052.97 ms |
| Heading / fixed ratio (private) | 21.3× | 1.46× | — | — |
| Tokenized bytes (private heading) | 666,894,938 | 33,611,647 | 18,371,838 | 18,371,838 |
| Tokenizer calls (private heading) | 98,849 | 52,771 | 34,376 | 34,376 |
| Fits checks (private heading) | 24,533 | 0 | 0 | 0 |
| Passages (private heading) | 19,369 | 19,369 | 16,612 | 16,612 |

The public numbers are from a single representative run; the authoritative repeated values are in the benchmark artifact. The private numbers are from the Phase 12 profiling run. The public fixed path varies by a few milliseconds between runs; the private fixed path was rechecked against the Phase 11 output hash.

This is a performance change, not a ranking change. The semantic, BM25 and hybrid algorithms, the embeddings, the passage text, the chunk boundaries and the identifier map are unchanged.

## 11. Benchmarks

### 11.1 Methodology

The public reproducible benchmark uses the labeled Larkspur Works collection: 10 fictional Markdown documents, 29 labeled queries and heading 128/0. The harness is [`backend/examples/evaluate_persistence.rs`](../backend/examples/evaluate_persistence.rs). It builds the server binary, starts it with explicit environment variables, polls `/api/health`, records the time from process spawn to readiness, reads `/proc/<pid>/status` for peak and resident memory, and stops the server. It repeats cold and warm runs. It then checks stale and corrupt cache behavior and measures current heading and fixed chunking.

Cold means a fresh cache directory with `DIRECTORY_INDEX_MODE=auto`. Warm means an already populated cache with `cache-only`. Stale means a source document was changed after the cache was built. Corrupt means the persisted embeddings file was truncated. Each scenario uses a separate temporary workspace and cache so that one case cannot contaminate another. The harness removes its temporary workspace after recording the result.

The library stage breakdown is separate from process-level readiness. It calls the same initialization function with the same source and measures source loading, model loading, passage generation, embedding, semantic assembly, BM25 construction, hybrid construction, persistence and cache loading. The benchmark artifact records both views. The end-to-end server number includes process startup; the library number separates stages.

The benchmark environment on the verification machine:

- Dell Precision 5820, Intel Xeon W-2135 6C/12T at 3.70 GHz, 123 GiB RAM.
- Linux 7.0.0-48, x86_64.
- Rust 1.100.0, Cargo 1.100.0.
- Model `sentence-transformers/all-MiniLM-L6-v2`, revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`, 384 dimensions.
- Model input window 256 tokens including two special tokens; maximum content budget 254.
- CPU-only local inference.
- Dataset: `larkspur-works-docs-v1`, 10 documents, 28,325 source bytes, 69 heading-128/0 passages.
- Public source fingerprint: `sha256:e1314ab68ca09041f93a236c0f4bdee802d2b87c09b59c7174a2ebaf3bd9d05c`.
- Public heading-128/0 index ID: `6af5e8bfa1aad406bb5599bcb7e85458ec735a3e4783e03ff942e55c4c6b2164`.
- No other benchmark was intentionally run in parallel with the measured scenario.

Timings vary with machine, build profile, filesystem cache, CPU frequency, model load and concurrent work. The artifact records the exact Git revision, invocation, environment and raw samples. Values are not promised as reproducible wall-clock constants.

### 11.2 Public results

The repeated public benchmark used the final implementation. The harness does not drop the operating-system page cache. Each cold sample used a fresh application cache, but the source files, model files and server binary may already have been in the OS cache. Each warm sample ran immediately after a setup build. These are **application-cold/index-cold and cache-warm** measurements, not cold-filesystem measurements.

End-to-end process readiness (spawn to successful `/api/health`):

| Scenario | Samples | Median | Min | Max | Result |
|---|---:|---:|---:|---:|---|
| Cold index build | 3 | 3,818.99 ms | 3,785.08 ms | 3,836.43 ms | Built; compatibility `missing`; footprint 295,364 bytes |
| Warm cache load | 5 | 152.79 ms | 127.34 ms | 153.04 ms | Loaded; compatibility `compatible`; footprint 295,364 bytes |
| Stale, `cache-only` | 1 | 26.01 ms | — | — | Exit 1; refused to build |
| Stale, `auto` | 1 | 3,714.67 ms | — | — | Built; compatibility `stale`; footprint 295,728 bytes |
| Corrupt, `cache-only` | 1 | 26.04 ms | — | — | Exit 1; refused to build |
| Corrupt, `auto` | 1 | 3,917.75 ms | — | — | Built; compatibility `invalid-cache`; footprint 295,364 bytes |

The public process-level cold/warm ratio is about **25.0×**. The internal server startup total in a separate warm process was 117.00 ms, and the library warm readiness was 107.56 ms. The server's internal lifecycle initialization on the five warm runs ranged from 5.0 to 9.2 ms.

The cold public build is dominated by embedding. Its library-stage breakdown was:

| Stage | Cold build | Warm load |
|---|---:|---:|
| Source load | 2.89 ms | 1.26 ms |
| Source fingerprint calculation | 0.48 ms | 0.18 ms |
| Model loading | 123.76 ms | 101.68 ms |
| Passage generation | 46.76 ms | 0 ms |
| Embedding generation | 3,780.97 ms | 0 ms |
| Semantic index assembly | 0.0013 ms | 0 ms |
| BM25 construction | 5.02 ms | 0 ms |
| Hybrid construction | 1.18 ms | 0.34 ms |
| Persistence | 11.77 ms | 0 ms |
| Index timings total | 3,976.22 ms | 106.29 ms |
| Library readiness (source + index) | 3,979.11 ms | 107.56 ms |
| Lifecycle initialization (excludes model/source) | 3,845.70 ms | 4.55 ms |

The library cold run was separate from the three server cold samples, so its total is not interchangeable with their median. It is the stage breakdown used to compare work components.

Public warm validation and loading:

| Phase | Time |
|---|---:|
| Current pointer read | 0.01019 ms |
| Manifest parse and identity checks | 0.04890 ms |
| File integrity (read, size and SHA-256 checks) | 1.75409 ms |
| Decode passages, BM25 and embeddings; rebuild search structures | 2.39344 ms |
| Cache load total | 4.20705 ms |

The public chunking comparison is:

| Measurement | Baseline | Final | Notes |
|---|---:|---:|---|
| Heading 128/0, `profile_chunking` | 96.06 ms | 65.80 ms | Same example and configuration |
| Heading 128/0, harness current | — | 51.10 ms | Additional current measurement |
| Fixed 128/0, `profile_chunking` | 57.74 ms | 58.38 ms | Fixed path unchanged; run variance |
| Fixed 128/0, harness current | — | 60.69 ms | Additional current measurement |
| Heading tokenized bytes | 163,336 | 46,550 | Raw tokenizer input |
| Heading tokenizer calls | 369 | 75 | Count includes both tokenizer and fit work |
| Heading fits checks | 115 | 0 | The guarded fast path avoided fallback checks |
| Heading passages | 69 | 69 | Output parity |

The public full-pipeline estimate was 3,747.41 ms for heading before the optimization and 3,818.91 ms for heading in the final profile run. The difference is within the run-to-run variation of the embedding-heavy pipeline, so **no full-pipeline speedup is claimed for the 10-document public collection**. The cold build remains dominated by embeddings. The value of persistence is the warm restart (about 25× faster process-level) and the value of the chunking change is clear in the chunking-only work and, on the large private tree, in the total build.

A separate public cache-backed process was started later after unrelated heavy work had used the machine. Its process-spawn-to-ready time was 3,305 ms while its internal startup total was 117.0 ms. The same cache was only 295,364 bytes. The larger wall time is process/binary and filesystem-cache effect, not index construction. The repeated harness runs above were made immediately after a build in the same test sequence; they must not be described as cold-filesystem results.

### 11.3 Private real-world acceptance

The read-only private development collection documentation collection was available on the acceptance machine. The tree had no uncommitted changes and its content matched the Phase 11 acceptance. It contained **1,126 documents** and **6,120,020 source bytes**. Heading-aware chunking at 128/0 produced **19,369 passages**, matching the Phase 11 count; the fixed 128/0 chunk digest and passage count also match Phase 11. The source tree did not change between the Phase 11 and Phase 12 acceptances.

The Phase 11 record did not contain a SHA-256 collection fingerprint, so no historical SHA equality is claimed; the unchanged counts, passage content digest and retrieval algorithms are the cross-phase evidence.

> **Sanitization note.** Historical private-collection references in this section use anonymous labels. Private source paths, query text, section headings, document descriptions and source-tree identity metadata were removed or generalized; the private collection is not distributed. All measured counts, ranks, timings and conclusions are preserved.

| Observation | Measurement |
|---|---:|
| Documents / passages | 1,126 / 19,369 |
| Source bytes / unsupported entries skipped | 6,120,020 / 414 |
| Chunking | heading, 128 tokens, overlap 0 |
| Cold process start-to-ready | 896,630 ms |
| Cold server startup total (source + model + indexes) | 896,604.48 ms |
| Cold source load | 167.31 ms |
| Cold model load | 101.64 ms |
| Cold index initialization | 896,327.99 ms |
| Cold peak RSS / resident at readiness | 550,452 KiB / 486,144 KiB |
| Warm process start-to-ready | 2,280 ms |
| Warm server startup total | 1,203.91 ms |
| Warm source load | 158.77 ms |
| Warm model load | 98.89 ms |
| Warm index initialization | 937.80 ms |
| Warm peak RSS / resident at readiness | 389,352 KiB / 302,412 KiB |
| Persisted index footprint | 70,701,410 bytes (67.43 MiB) |

The warm index-validation probe reported:

| Phase | Time |
|---|---:|
| Source loading and fingerprint (1,126 documents, 6.12 MB) | 163.60 ms |
| Source fingerprint calculation | 23.32 ms |
| Current pointer read | 0.0189 ms |
| Manifest parse and identity checks | 0.0419 ms |
| File integrity (read, size and SHA-256 checks) | 286.70 ms |
| Decode passages, BM25 and embeddings; rebuild search structures | 489.34 ms |
| Cache load total | 776.10 ms |
| Model loading | 95.50 ms |
| Hybrid construction | 74.14 ms |
| Lifecycle initialization (cache load + hybrid) | 850.25 ms |

The server's warm lifecycle initialization was 937.80 ms on that process. The difference from the probe is normal run-to-run and filesystem-cache variation; the server also starts with its own timing boundaries. The process-level warm number (2,280 ms) includes process launch and the HTTP readiness check. The internal server total (1,203.91 ms) includes source, model and index initialization.

The warm process ran immediately after the cold build on the same machine. Its cache and model files were in the operating-system filesystem cache; the larger process-level time includes process launch and filesystem-cache effects. `index inspect` against the live source reported validation `valid`, compatibility `compatible`, and the same source fingerprint and counts.

**Comparison with Phase 11.** The historical in-memory heading build was 1,132,825.14 ms on the same collection and a single selected-candidate run while other local work was active. The Phase 12 cold build was 896,630 ms, about 20.8% lower in this observation, but the historical run was not a controlled single-workload comparison. The controlled chunking-only measurement is the better evidence for the optimization: heading chunking fell from 246.29 s to 16.15 s. The warm restart avoids the embedding work entirely: the new warm process was about 393× faster than the new cold process and about 497× faster than the historical Phase 11 heading build. These ratios compare startup/readiness outcomes, not retrieval quality.

**Retrieval and identifier verification.** The six Phase 11 acceptance queries (labelled Q1–Q6 here) were executed against the cold and warm persisted indexes. Cold and warm returned identical result counts, rankings, scores (within the checker's normalized representation), passage provenance and identifier outcomes for every query. The aggregate normalized-result signatures were:

- ranking/provenance signature: `9a49af599690a79f91acab02beb9ea79cc792b389a61e81d3c816c99c30e1e8f`;
- score signature: `03e6d065b321769cfcaafde2d3bcd22d8c24022cb4885e483957c666b0fe12d5`.

All six queries had five semantic, five BM25 and five hybrid results in both processes. `PRIVATE-ID-001` was found (`identifier_only`, `found=true`) with three hybrid results. `CAL-002` was absent (`identifier_only`, `found=false`) with zero hybrid results and the semantic results retained. The source tree and passage content are unchanged from Phase 11; the optimized chunk digest also matches Phase 11. A direct comparison with the historical prose table found the same top source path in 6/6 queries. Five section headings matched exactly; the sixth was the same source and section with an additional parenthetical qualifier present in the metadata but omitted from the historical prose table. No private source text, filenames, relative paths or absolute filesystem paths are included in the evidence.

All six top-result provenance checks passed: each top passage's source document was retrievable, its relative path matched the result, its line range was within the document and the passage text was a substring of the complete source document. No absolute path violation was observed in `/api/info`, the search responses or the path fields of the returned document metadata.

The private acceptance used no private source paths in the committed evidence. The raw public-safe summaries are in `benchmarks/chapter-12-raw/private-*.json` and `benchmarks/chapter-12-raw/private-*.txt`; those files contain counts, hashes, timings and booleans, not source content or filenames.

### 11.4 Retrieval parity

The public snapshot test, the cross-process persistence demonstration, the 11 persistence tests and the private acceptance compare retrieval behavior before and after persistence. The compared fields include document ID, passage ID, rank, score (within numeric tolerances where appropriate), title, relative path, heading path, source line range, token count, chunking strategy and identifier outcomes.

The demonstration executes the same four queries against a built index and a separately spawned cache-only process. It compares semantic, BM25 and hybrid results and writes a baseline JSON containing source fingerprints, index ID, counts, result identifiers and passage hashes. The child process runs after the parent exits, so the comparison is a real process restart rather than an in-memory reload. The demonstration does not require private development collection.

The public snapshot test verifies that optimization did not change passage boundaries or metadata. The private aggregate hashes verify that the optimized public-facing chunker still produces the same content for the large collection. Retrieval parity is therefore checked at both the passage layer and the ranking layer.

### 11.5 Disk footprint and memory

The persisted bundle components were measured from the selection generation and current pointer. The public collection had 10 documents and 69 heading-128/0 passages; the private collection had 1,126 documents and 19,369 passages.

| Component | Public bytes | Private bytes |
|---|---:|---:|
| Source collection | 28,325 | 6,120,020 |
| `documents.json` | 31,776 | 6,573,950 |
| `passages.json` | 59,184 | 16,407,178 |
| `embeddings.bin` | 106,008 | 29,750,808 |
| `bm25.json` | 95,973 | 17,967,032 |
| `manifest.json` | 2,199 | 2,218 |
| `current.json` | 224 | 224 |
| **Total persisted index** | **295,364** | **70,701,410** |
| Semantic payload (`passages.json` + `embeddings.bin`) | 165,192 | 46,157,986 |
| Semantic payload plus document catalog | 196,968 | 52,731,936 |
| BM25 payload | 95,973 | 17,967,032 |
| Metadata (`manifest.json` + `current.json`) | 2,423 | 2,442 |
| Bytes per document | 29,536 | 62,790 |
| Bytes per passage | 4,281 | 3,650 |

The embedding file is the largest single component on both collections. The public bundle is about 10.4× its source bytes; the private bundle is about 11.6× its source bytes. The cache is not compressed. JSON keeps documents, passages and BM25 inspectable, while the embedding matrix uses the binary format described earlier. The private per-passage total is lower than the public one because the fixed per-index and per-document overhead is amortized over more passages.

Memory was read from `/proc/<pid>/status` (`VmHWM` for peak and `VmRSS` for resident) for the server process only. It excludes Next.js, the browser and the operating system page cache. Cold and warm values come from separate server processes so that their peaks are not combined:

| Observation | Public collection | Private collection |
|---|---:|---:|
| Cold peak RSS | 194,692–195,024 KiB | 550,452 KiB |
| Cold resident at readiness | 126,648–126,960 KiB | 486,144 KiB |
| Warm peak RSS | 195,704–195,808 KiB | 389,352 KiB |
| Warm resident at readiness | 107,704–107,956 KiB | 302,412 KiB |
| Representative search, resident before | 107,772 KiB | 486,180 KiB cold; 302,448 KiB warm |
| Representative search, resident after | 118,672 KiB | 494,348 KiB cold; 314,808 KiB warm |

The public search sample ran 20 `compare-all` calls for `RCV-204` and returned one hybrid result each time. The private sample ran the six acceptance queries plus the two identifier checks and fetched six complete source documents; the same operations were used in the cold and warm processes. Search workload is representative only, not a load test. The peak stayed constant in both samples; resident memory rose by about 11 MiB on the public server and by about 8 MiB cold or 12 MiB warm on the private server.

The private cold build's peak included the full 19,369-passage embedding and persistence work; the warm peak included model loading and index reconstruction. The public warm peak is slightly higher than the public cold peak because the warm measurement is a separate process and the peak includes process/model loading, not just cache decoding. The public warm resident after readiness is lower than the cold resident because the build's temporary vectors and intermediate structures are absent.

The trade-off is clear:

- Persisting 296 KiB for the public collection avoids roughly 3.5 seconds of index construction on a warm start.
- Persisting 67.4 MiB for the private collection avoids roughly 896 seconds of index construction (the warm process still needs source loading, model loading and cache validation).
- The private cache is 11.6× the source bytes and is read on every warm startup. Its integrity checks (about 287 ms) and decode (about 489 ms) are small relative to the embedding work they avoid, but they are not free.
- A cold start still needs both source and cache writes. The cache does not reduce the cost of the first build; it reduces the cost of subsequent builds.
- A larger token budget or overlap changes passage count and therefore the embedding payload. The cache is keyed by that configuration, so changing it creates a separate generation instead of mutating the old one.

No measurement in this section establishes a cold-filesystem-cache condition. The harness and private acceptance did not drop OS page cache, and the warm runs followed earlier reads of the same files.

### 11.6 What the benchmark does not show

- The public collection is small and fictional. Its timings are useful for comparing local policies, not for predicting a production server.
- The private acceptance is a single collection, not a representative corpus. Its query labels are not an independent relevance study.
- The benchmark measures one CPU and one model. It does not characterize GPU, other CPU classes, memory pressure or concurrent request load.
- The process-level readiness number includes the server binary, environment parsing and HTTP bind; it is not the same thing as an embedding-only microbenchmark.
- The cache load number depends on filesystem cache state. Repeated warm runs after the first are not a cold-disk measurement.
- The benchmark does not measure long-running cache evolution, many generations, disk exhaustion or eviction behavior because those behaviors are not implemented.

### 11.7 Phase 9 and Phase 11 regression checks

Both historical benchmarks were rerun to temporary output paths. The committed artifacts were not overwritten.

- **Phase 9 synthetic comparison.** `benchmark_hybrid` was rerun to a temporary file. After removing timing fields (`setup_ms` and per-method `latency_ms`), every remaining field matched the committed `benchmarks/chapter-09-comparison.json` exactly: corpus identity, query labels, rankings, scores, identifier expectations and aggregate metrics. The synthetic corpus fingerprint remains its historical FNV value.
- **Phase 11 chunking comparison.** `evaluate_chunking` was rerun to a temporary file. After removing timing fields (`corpus_load_ms`, `model_load_ms`, `index_build_ms` and `latency_ms`), all fields matched except `semantic_index_json_bytes`. Each of the five configurations was larger by exactly 47 bytes. That is the length difference between the old `fnv1a64:` source fingerprint (24 characters) and the new `sha256:` source fingerprint (71 characters) embedded in the serialized semantic index. Passage counts, passage payload bytes, embeddings, BM25 bytes, metadata, metrics, rankings and queries were unchanged.

The 47-byte difference is a representation change in an estimated serialized size, not a retrieval or chunking change. It is recorded here because "all non-timing fields" includes index-size estimates. The raw regression outputs are `benchmarks/chapter-12-raw/regression-phase9.json` and `benchmarks/chapter-12-raw/regression-phase11.json`.

## 12. Reproducing the work

### 12.1 Default synthetic demonstration (unchanged)

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
unset DOCUMENT_SOURCE DOCUMENT_ROOT DATASET_NAME DOCUMENT_EXCLUDE
unset DIRECTORY_INDEX_DIR DIRECTORY_INDEX_MODE
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

The default remains 48 documents, 48 passages and fixed 128/16.

### 12.2 Directory build, reuse and inspection

From the repository root:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
export DOCUMENT_SOURCE=directory
export DOCUMENT_ROOT="$PWD/datasets/chunking/docs"
export DATASET_NAME=larkspur-works-docs-v1
export DOCUMENT_CHUNK_STRATEGY=heading
export DOCUMENT_CHUNK_TOKENS=128
export DOCUMENT_CHUNK_OVERLAP=0
export DIRECTORY_INDEX_DIR=/tmp/semanticbench-directory-cache

# Build or reuse.
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench

# In another terminal, after the first process has built the cache.
# Repeat the exported directory configuration; an inline assignment on the
# first server does not persist in this shell.
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
export DOCUMENT_SOURCE=directory
export DOCUMENT_ROOT="$PWD/datasets/chunking/docs"
export DATASET_NAME=larkspur-works-docs-v1
export DIRECTORY_INDEX_DIR=/tmp/semanticbench-directory-cache
DIRECTORY_INDEX_MODE=cache-only PORT=18085 \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

`auto` builds when the cache is missing or invalid and reuses a valid compatible cache. `cache-only` refuses to reconstruct a nonexistent or invalid cache. `rebuild` ignores a compatible cache and constructs a replacement. Use `curl -sS http://127.0.0.1:8080/api/health` to poll readiness and `/api/info` to inspect `index_lifecycle`.

### 12.3 CLI inspection

Run these with the same exported `DOCUMENT_SOURCE`, `DOCUMENT_ROOT`, `DATASET_NAME` and `DIRECTORY_INDEX_DIR`. Without `DIRECTORY_INDEX_DIR`, `index inspect` reads the default cache instead of the temporary walkthrough cache.

```sh
backend/target/release/semanticbench index inspect
backend/target/release/semanticbench index inspect <INDEX_ID>
backend/target/release/semanticbench index rebuild
backend/target/release/semanticbench index remove <INDEX_ID>
```

Inspect does not require a model. `index rebuild` requires directory mode and loads the model. `index remove` is explicit and refuses a live build lock. Stop running directory servers before removing or replacing a cache they may need; a running server keeps its loaded generation in memory, while a later process may fail validation or rebuild. The directory walkthrough uses ports 18084/18085 to avoid the normal 8080/3000 application.

### 12.4 Complete persistence demonstration

[`backend/examples/persistence_demo.rs`](../backend/examples/persistence_demo.rs) is a standalone cross-process demonstration. It copies the 10 public fictional documents into a temporary workspace, builds and persists an index, spawns a child process that loads the cache in `cache-only` mode and compares semantic, BM25 and hybrid results, modifies one copied source document, detects the stale cache, demonstrates cache-only refusal, and rebuilds. It cleans the temporary workspace at startup if one from a previous run with the same process ID exists and leaves the completed workspace for inspection. It has no private development collection dependency.

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example persistence_demo
```

Expected flow:

1. Build the copied public collection and write a baseline of four queries (a receipt-reversal question, an inspection-failure question, `CAPA-301` and the absent `ZX-404`).
2. Terminate and start a fresh child. The child loads the persisted index with `cache-only` and compares semantic, BM25 and hybrid rankings, scores within tolerance, passage provenance and identifier outcomes.
3. Modify one copied document.
4. Start a fresh child. It detects the stale source fingerprint, prints the cache-only refusal and rebuilds with `auto`.
5. Leave the temporary workspace for inspection.

The example is the executable implementation of the persistence loop. Its record does not depend on a browser or a running normal application.

### 12.5 Reproducible public benchmark

Build the server binary first so the harness can spawn it, then run the harness. The harness uses the `target` directory of the same build profile.

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo build --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_persistence -- --output /tmp/chapter-12-public.json
```

The artifact includes raw cold/warm samples, stale and corrupt scenarios, the library stage breakdown, chunking comparison, source identity, model identity, environment and Git state. Do not run it concurrently with another measured benchmark if the timings matter.

### 12.6 Chunking performance comparison

From the repository root, with the cached model and the public collection:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example profile_chunking > /tmp/chapter-12-profile.json
```

This runs the fixed-128/0 and heading-128/0 pipelines and prints JSON. For each configuration it records source loading, model loading, chunking wall time, tokenizer calls and bytes, fit checks, total passage tokens and passage count, embedding time, semantic/BM25/hybrid construction and peak process memory. It is a performance profile, not a retrieval-quality benchmark; use `evaluate_chunking` for the labeled quality results.

To isolate chunking on a read-only source, pass the root directly. This example uses the documented private collection name; no private root is required for the public reproduction:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example profile_chunking -- \
  --root "$PRIVATE_DOCS_ROOT" --dataset private-docs --chunk-only
```

The output records the source fingerprint, source timings and the two chunking profiles without the source path. To verify aggregate output digests instead:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example chunking_hashes -- \
  --root "$PWD/datasets/chunking/docs" --dataset larkspur-works-docs-v1 \
  --strategy heading --tokens 128 --overlap 0
```

Expected: a JSON object with `dataset`, `documents`, `source_bytes` and a `configurations` array containing `passages` and a `sha256` digest. Use `--strategy fixed` for the fixed reference. The output includes no source path. These commands need the cached model and the source only; no synthetic index or backend server is required. Run them from the repository root, or pass an absolute `--root`.

### 12.7 Automated tests

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo test --release --manifest-path backend/Cargo.toml --locked --offline \
  --test persistence --test fingerprint --test chunking_parity
cargo test --release --manifest-path backend/Cargo.toml --locked --offline
cargo fmt --manifest-path backend/Cargo.toml --all -- --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings
```

The full suite includes the existing 42 tests, the new persistence and fingerprint tests, the chunking parity test and all earlier tests. The frontend checks remain:

```sh
cd frontend/semanticbench-ui
npm run typecheck
npm run lint
npm run build
```

The fixture and integration browser procedures remain in [RUN-AND-TEST](RUN-AND-TEST.md). Build the production frontend before starting the production server used by the tests.

### 12.8 Private acceptance procedure

The private development collection is optional and read-only. It is not required for any public reproduction step. To repeat the Phase 12 private acceptance, an operator with access would use the same directory variables with an external cache and a local port:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
export DOCUMENT_SOURCE=directory
export DOCUMENT_ROOT=/path/to/private/docs
export DATASET_NAME=private-docs
export DOCUMENT_CHUNK_STRATEGY=heading
export DOCUMENT_CHUNK_TOKENS=128
export DOCUMENT_CHUNK_OVERLAP=0
export DIRECTORY_INDEX_DIR=<embedding-cache>
export DIRECTORY_INDEX_MODE=auto
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

Use `/api/health`, `/api/info`, `index inspect`, the six acceptance queries, `PRIVATE-ID-001` and `CAL-002`. The collection's complete cache and document text are not published. Historical Phase 10/11 records and prompts use anonymous labels rather than private source paths, query text, section headings or collection identity metadata; the private collection remains non-public and is not approved for redistribution without owner review (see the Phase 16 privacy review). The benchmark artifact records only counts, identity hashes, aggregate signatures, timings, memory, footprint and pass/fail checks. A second process with `cache-only` repeats the startup and query comparison after the first process has exited.

## 13. Automated test coverage

The new and changed tests are concentrated in:

- [`backend/tests/fingerprint.rs`](../backend/tests/fingerprint.rs): deterministic content-based fingerprints, traversal-order independence, source-root independence, dataset identity, added/deleted/renamed/modified documents, excluded and unsupported changes, normalized inclusion rules and compatibility identity changes for model, tokenizer, chunking, BM25 and format versions.
- [`backend/tests/persistence.rs`](../backend/tests/persistence.rs): compatible reuse, cache-only refusal, missing cache, explicit rebuild, stale source detection and rebuild, corrupt and truncated files, missing current pointer, abandoned temporary directories, stale lock recovery, active build-lock refusal, last-valid preservation on failed replacement, inspection, removal, cache-key separation by chunking/model/tokenizer/schema/BM25 identity, and semantic/BM25/hybrid/provenance parity between fresh and loaded indexes.
- [`backend/tests/chunking_parity.rs`](../backend/tests/chunking_parity.rs): byte-equivalent chunk output against the Phase 11 five-configuration snapshot.
- [`backend/examples/persistence_demo.rs`](../backend/examples/persistence_demo.rs): a cross-process demonstration with a baseline JSON and a cache-only child.
- [`backend/examples/evaluate_persistence.rs`](../backend/examples/evaluate_persistence.rs): the reproducible cold/warm/stale/corrupt/server-startup/chunking harness.
- [`docs/12-persistent-directory-indexes-and-performance.md`](12-persistent-directory-indexes-and-performance.md): this guide.

The final verification used the release profile for Rust tests and benchmarks and the production build for the frontend.

- **Rust formatting and lint.** `cargo fmt --check` reported no differences. `cargo clippy --all-targets -- -D warnings` exited 0.
- **Complete Rust suite.** `cargo test --release` passed **58 tests**: 7 library/source/config, 4 API, 5 BM25, 6 chunking, 1 chunking dataset, 1 chunking parity, 5 directory loader, 2 directory API, 1 embeddings, 4 fingerprint, 3 hybrid, 2 numerical parity, 11 persistence, 3 search and 3 startup. No test skipped a missing model or index.
- **Focused new tests.** `--test fingerprint` passed 4; `--test persistence` passed 11; `--test chunking_parity` passed 1.
- **Frontend.** `npm run typecheck`, `npm run lint` and `npm run build` exited 0. The fixture/unit suite passed 11 tests. The real-backend integration suite passed 2 tests against a fresh backend on 18080 and Next.js on 13000.
- **Integration artifact preservation.** The integration suite regenerated the four tracked screenshots and `benchmarks/chapter-08-observations.json`. They were compared with the historical files and restored, so the historical screenshots and observations remain unchanged.
- **Standalone demonstration.** `persistence_demo` completed the cross-process build, cache-only reload, query comparison, stale detection, cache-only refusal and rebuild. Its warm child reported identical rankings, scores within tolerance, passage provenance and identifier outcomes.
- **Public persistence benchmark.** The harness completed three cold runs and five warm runs and both stale and corrupt scenarios. The reported numbers are in Section 11.2. The final clean-run artifact records the tested implementation revision.
- **Phase 9 and Phase 11 regressions.** The Phase 9 non-timing comparison was exact. The Phase 11 non-timing comparison differed only by the expected 47-byte fingerprint representation in `semantic_index_json_bytes`; see Section 11.7.
- **HTTP/API.** The directory API tests assert lifecycle metadata for an in-memory directory build, and the synthetic API test asserts the loaded lifecycle. The running application exposed `/api/info` with `index_lifecycle` and `/api/health` remained healthy.
- **Normal application restoration.** The normal synthetic application was restored on backend port `8080` and frontend port `3000`: 48 documents, 48 passages, fixed 128/16, and the frontend proxy reported healthy. A browser check confirmed the synthetic collection line, the search workspace and the new lifecycle rows in **About this lab**.

The integration browser test ran after all code changes. The normal application was restored after the integration servers were stopped. The private acceptance used the same code revision as the public benchmark; the private cold build and warm load were executed against a read-only source and an external temporary cache, which was not committed.

The full Rust suite includes the prior 42 tests, 15 new fingerprint/persistence tests and one chunking-parity test. The test targets do not skip missing models or indexes; they fail. No test was removed to make the new work pass.

## 14. Exercises for the reader

1. **Fingerprint experiment.** Copy `datasets/chunking/docs` to a temporary directory, compute the source fingerprint, then change only an unsupported file or a file excluded by `DOCUMENT_EXCLUDE`. Explain why the fingerprint should or should not change.
2. **Fingerprint failure mode.** Remove one line from a heading in a copied document but keep the title and first paragraph. Predict which parts of the index must be rebuilt and which existing cache entry remains valid. Verify with `index inspect`.
3. **Cache-only discipline.** Start with a missing cache and `DIRECTORY_INDEX_MODE=cache-only`. Record the error. Then build with `auto` and restart with `cache-only`. Compare startup time and the API lifecycle.
4. **Corruption drill.** Truncate `embeddings.bin` in a disposable cache and start with `cache-only`, then `auto`. Identify which validation rule caught it and which generation remained active.
5. **Generation preservation.** Start a build, interrupt it, and inspect `.build.lock` and `.build-*`. Explain why the current pointer is unchanged. Remove the temporary artifacts only after understanding the lock policy.
6. **Failed replacement.** Make a disposable cache entry read-only, request a rebuild, and verify that the previous generation still loads. Do not do this against a shared or production cache.
7. **Chunking comparison.** Run the chunking comparison for heading and fixed at 128/0. Explain why the optimized heading path can become faster than the fixed path on very large documents while preserving identical passage boundaries.
8. **Index identity.** Change one of the model, tokenizer, chunking, BM25 or format identities in a disposable test and observe that the index ID changes. Which runtime settings should not change it?
9. **Parity under restart.** Run the persistence demonstration, open its baseline JSON and locate the fields used for ranking, passage provenance and identifier comparison. Then modify a query and explain what would and would not be guaranteed by a hash.
10. **Future incremental indexing.** Propose a document-level update policy that would reuse unchanged embeddings without losing provenance. List the new invalidation checks, locking rules and crash cases it would require. Do not implement it as part of this exercise.

## 15. Limitations and suggested Phase 13 scope

### 15.1 Limitations

- **One complete bundle per compatibility identity.** A model change rebuilds passages and BM25 too. Partial semantic or BM25 reuse is not implemented.
- **No incremental document-level indexing.** A changed document produces a new source fingerprint and a full new generation. The unchanged old generation is retained until cleanup, but its passages are not reused.
- **No filesystem watcher.** A running process does not observe source changes or pointer replacements until restart.
- **No cache eviction policy.** Generations are cleaned after a successful publication, but the system does not enforce a total cache budget across dataset IDs. Operators must manage the cache root.
- **Builders are locked, readers are not leased.** A startup that references a generation removed by a concurrent publication can fail validation and retry under `auto`; `cache-only` reports the error. A running server loads once and is unaffected.
- **Windows replacement semantics.** The pointer replacement is weaker than on Unix. A crash may leave no pointer and trigger a rebuild on the next `auto` startup. This path is documented, not hidden.
- **No per-generation encryption or access control.** The cache contains source text and embeddings. It must be protected by filesystem permissions. It is Git-ignored by default.
- **No cross-version migration.** A schema or semantic format change produces a new index identity; old caches are not migrated. `index inspect` can identify them, and `index remove` can delete them explicitly.
- **The public benchmark is small.** It uses 10 fictional documents and one model on one CPU. It is repeatable evidence for the design, not a general performance claim.
- **The private acceptance is unlabeled and single-session.** It verifies counts, identity, startup, persistence and parity. It is not a relevance evaluation and does not publish private content.
- **The chunker optimization is tokenizer-aware but not tokenizer-general.** The fast path has boundary guards and a fallback. Other tokenizers have not been tested; the tokenizer identity remains part of compatibility.
- **No parent-heading embedding enrichment or tail balancing.** These remain quality experiments, separate from persistence correctness.

### 15.2 Suggested Phase 13 scope

1. Document-level incremental indexing: track per-document hashes and reuse unchanged embeddings, with explicit invalidation for deletions, renames, chunking changes and model changes.
2. A partial-component cache for model-only changes, with a clear publication protocol and tests for mixed-generation correctness.
3. Filesystem watching or explicit reload, with concurrency rules that do not replace a generation while a request is reading it.
4. Cache eviction and quota policy, including maximum disk use and safe deletion of unreferenced generations.
5. A larger, independently labeled public collection and a formal evaluation of heading-aware retrieval quality and tail behavior.
6. Cross-platform publication tests, including Windows pointer replacement and crash recovery.

Phase 13 should begin only after owner review. Phase 12 stops here.

## 16. Closeout report

- **Starting revision:** `e3b546f0452452107f6122e5c40c5cd076ecfadb`.
- **Implementation revision tested:** `bdc0bf20056ba3ef2c65a84a49ca1fcad6ecbf85`. The final evidence commit follows it and adds the clean benchmark artifact and documentation refinements.
- **Files created:** `backend/src/directory_index.rs`, `backend/src/progress.rs`; `backend/examples/persistence_demo.rs`, `evaluate_persistence.rs`, `profile_chunking.rs`, `chunking_snapshot.rs`, `chunking_hashes.rs`; `backend/tests/fingerprint.rs`, `persistence.rs`, `chunking_parity.rs` and `backend/tests/fixtures/phase11-chunking-snapshot.json`; `benchmarks/chapter-12-persistence.json` and `benchmarks/chapter-12-raw/`; `docs/12-persistent-directory-indexes-and-performance.md`; `prompts/12-persistent-directory-indexes-and-performance.md`.
- **Files modified:** backend Cargo manifest and lockfile; `backend/src/source.rs`, `chunking.rs`, `search.rs`, `bm25.rs`, `api/mod.rs`, `main.rs`, `lib.rs`; existing API/directory API/startup tests; `backend/document-source.example.env`; frontend API types, search workspace and fixture tests; `README.md`, `docs/RUN-AND-TEST.md`, `docs/ARCHITECTURE.md`, `docs/IMPLEMENTATION.md`, `docs/BENCHMARK-METHODOLOGY.md` and `tutorial/README.md`.
- **Preserved Phase 11A work:** the chunking strategy white paper, generated charts, chart generator and prompt files were committed separately before Phase 12 so they were not lost and were not mixed into the implementation diff. Their content was not changed by Phase 12.
- **Architectural decisions:** source fingerprinting is SHA-256 over a versioned domain, dataset, inclusion rules, normalization, counts and sorted relative paths/content digests; it excludes the source root and unsupported/excluded files. Index identity is the SHA-256 of the complete compatibility object. Source identity, index compatibility and runtime configuration are distinct. The cache stores one complete generation per compatibility identity; component metadata is recorded but partial semantic-only or BM25-only reuse is not implemented. Embeddings use a versioned little-endian binary; other data uses JSON. Generations are immutable, publication is pointer-based, and a live build lock plus temporary-directory cleanup prevents concurrent construction. The build lock does not provide a reader lease; an `auto` startup can retry if it observes a concurrently removed generation. The synthetic demonstration and all earlier retrieval algorithms are unchanged.
- **Configuration decisions:** `DIRECTORY_INDEX_DIR` defaults to `<backend>/indexes/directory`; `DIRECTORY_INDEX_MODE` defaults to `auto` and accepts `auto`, `rebuild` or `cache-only`. All existing document and chunking variables retain their earlier defaults. The directory default remains heading-aware 128/0; the synthetic demonstration remains fixed 128/16.
- **Optimization decisions:** section token offsets are computed once; a guarded fast window-fit path reuses them only when whitespace and token boundaries prove it safe; oversized pieces use a bounded tokenizer pass; the current window token count is reused. The production chunking path disables profiling. Fallbacks remain exact.
- **Tests:** 58 Rust tests passed; `cargo fmt --check` and Clippy with `-D warnings` passed; frontend typecheck, lint and production build passed; 11 fixture/unit tests and 2 real-backend integration tests passed. The integration suite's regenerated screenshots and Chapter 8 observations were restored to preserve historical artifacts.
- **Chunking summary:** private heading 128/0 wall time fell from 246,290.03 ms to 16,148.89 ms (about 15.25×), while fixed 128/0 remained about 11.6 s to 11.1 s. Heading tokenized bytes fell from 666,894,938 to 33,611,647 and tokenizer calls from 98,849 to 52,771. Public heading profiling fell from 96.06 ms to 65.80 ms; fixed remained within run variance. Public/private passage counts and all five public snapshot configurations matched their Phase 11/Phase 12 reference outputs.
- **Persistence summary:** public cold/warm process medians were 3,818.99 ms / 152.79 ms (about 25×); private cold/warm process times were 896,630 ms / 2,280 ms. The private historical in-memory build was 1,132,825.14 ms, so the new cold observation was about 20.8% lower while the warm restart was about 497× faster than that historical build (the historical run was under concurrent load). Public index validation/load was 4.21 ms; the private warm cache load was 776.10 ms, with source fingerprinting at 23.32 ms and lifecycle initialization at 850.25 ms in the probe.
- **Disk and memory summary:** public index 295,364 bytes; private index 70,701,410 bytes. Public cold/warm peaks were about 195 MiB; private cold/warm peaks were 550,452 KiB / 389,352 KiB. The private cold resident at readiness was 486,144 KiB and warm was 302,412 KiB. Representative queries increased resident memory without raising the observed peak. The cache was not compressed and no cache eviction policy was added.
- **Retrieval parity:** public five-configuration snapshot exact; public fresh/loaded semantic, BM25, hybrid and provenance parity tests passed; cross-process demo matched; private cold/warm rankings, scores within normalized representation, provenance and identifier outcomes matched for all six queries. `PRIVATE-ID-001` was found and `CAL-002` was absent. Top source paths matched the Phase 11 record 6/6; one section-heading string differed only by a parenthetical qualifier omitted from the historical prose table.
- **Regression checks:** Phase 9 non-timing output matched exactly. Phase 11 non-timing output matched except the expected +47-byte `semantic_index_json_bytes` difference per configuration caused by the longer SHA fingerprint string. Historical artifacts were not overwritten.
- **Real-world acceptance:** 1,126 documents, 19,369 heading passages, 6,120,020 source bytes, 67.43 MiB cached index; cold 896,630 ms, warm 2,280 ms. The source content matched the Phase 11 acceptance; all six query results and provenance checks passed, and no private source content or sensitive path was published.
- **Normal application:** restored to the synthetic demonstration on backend port 8080 and frontend port 3000 with 48 documents, 48 passages and fixed 128/16. The production frontend build was verified through fixture and integration tests and a final browser check.
- **Observed improvements:** warm startup avoids embedding work; a matching source/config is validated rather than guessed; stale and corrupt indexes fail visibly without being silently reused; failed replacements preserve the current generation; chunking now avoids most repeated tokenizer work; the API and UI show why an index was loaded or built.
- **Observed risks and limitations:** no incremental or watched updates; complete-generation rebuild on any source or model change; no partial component reuse; no reader lease; no cross-dataset eviction or quota; Windows pointer replacement is weaker than Unix; the cache contains source text and needs filesystem protection; the public full pipeline is embedding-dominated so its speedup is not a general throughput claim; the private acceptance is unlabeled and single-session.
- **Recommended Phase 13 scope:** document-level incremental indexing with per-document validation and deletion/rename handling; partial semantic/BM25 reuse with a clear mixed-generation publication protocol; watcher or explicit reload with concurrency rules; cache eviction/quota and safety policy; larger independently labeled quality evaluation; cross-platform publication and crash-recovery tests. Phase 13 has not been started.
