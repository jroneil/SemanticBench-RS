# Chapter 10: Configurable local document directories

**Chapter type:** guided implementation study. The completed Phase 10 implementation is in this checkout. This chapter teaches the directory contract; it is not a from-scratch build tutorial. The detailed design and acceptance results are in the [Phase 10 guide](../docs/10-configurable-document-directory.md).

Run the commands in this chapter from the repository root unless a command says otherwise.

## Learning objectives

- Explain how a local Markdown/plain-text collection replaces the synthetic collection.
- Identify the inclusion, exclusion, safety and naming rules.
- Distinguish synthetic and directory defaults.
- Run the current application against a public directory collection.
- Explain why the application never falls back to the synthetic corpus.

## Prerequisites

Chapters 07–09, a cached model, a built backend and a directory containing `.md` or `.txt` files. The public example is [`datasets/chunking/docs`](../datasets/chunking/docs).

## Starting implementation state

The default source is the synthetic JSON corpus. The completed Phase 10 implementation adds an explicitly configured directory source. The current checkout also contains later cache, chunking, context and incremental features; the historical Phase 10 behavior is documented in the guide. The directory loader itself is still the source of truth.

## Concepts

`DOCUMENT_SOURCE=synthetic` is the default. `DOCUMENT_SOURCE=directory` makes the process choose a local source for its entire lifetime. Only one collection is active per process. A directory process does not load the synthetic semantic or BM25 indexes.

The loader recursively accepts `.md` and `.txt` files. It skips hidden path components, symbolic links and configured exclusions. Exclusions are comma-separated relative path components or glob-style patterns such as `drafts,generated,*.draft.md`. The source is read-only; the application never writes into `DOCUMENT_ROOT`.

`DATASET_NAME` names the collection. Without it, the fallback is the root directory name. The source fingerprint includes the dataset name, inclusion rules, normalization, sorted documents, paths, content digests and sizes. The source root itself is excluded from that fingerprint, so the same logical tree can be identified separately from where it is mounted.

A configured directory is not a browser-upload feature. The UI cannot choose directories or browse arbitrary files. The process reads the path supplied by its operator. Invalid configuration fails startup; there is no silent switch to synthetic data.

The current integrated application also persists the directory index. The historical Phase 10 chapter introduced the loader; Phase 12 added validated generations and `DIRECTORY_INDEX_MODE`. In this chapter, focus on the source selection and text preparation. For the cache lifecycle, continue to [Chapter 12](12-persistent-directory-indexes-and-performance.md).

## Architecture and files

- [`backend/src/source.rs`](../backend/src/source.rs) — `SourceConfig`, discovery, normalization, exclusions and the source fingerprint.
- [`backend/src/chunking.rs`](../backend/src/chunking.rs) — the passage construction used after loading.
- [`backend/src/api/mod.rs`](../backend/src/api/mod.rs) — active collection, `/api/info`, document listing and provenance.
- [`docs/10-configurable-document-directory.md`](../docs/10-configurable-document-directory.md) — historical design, acceptance and safety boundaries.
- [`backend/document-source.example.env`](../backend/document-source.example.env) — example process environment.

The public fixture is [`datasets/chunking/README.md`](../datasets/chunking/README.md). Its source tree is [`datasets/chunking/docs`](../datasets/chunking/docs).

## Standalone example

### Minimal directory-loading example

[`simple_directory.rs`](../backend/examples/simple_directory.rs) loads the committed public chunking fixture with the existing public source loader. It requires no model, no index and no HTTP server.

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example simple_directory
```

Representative output:

```text
public source root: datasets/chunking/docs
dataset: simple-directory-example
supported extensions: md, txt
normalization: utf8-preserve-v1
inclusion flags: hidden_paths_included=false follow_symlinks=false
without exclusions: 10 documents
with exclusion ["operations/returns-and-credits.md"]: 9 documents
...
deterministic document order (relative path, document id, title, size):
  configuration/work-centers.md  |  doc-configuration-work-centers-md-...  |  Work Center Configuration  |  2209 bytes
...
source fingerprints differ when inclusion rules change:
...
```

The example demonstrates supported `.md`/`.txt` loading, relative paths, path-derived document identities, source provenance (filename, extension, byte size, title), deterministic path order and the effect of an exclusion on the collection and fingerprint. It reads only the public fixture. The full integrated example below adds chunking, embeddings, retrieval and persistence; it is not replaced by this loader-only demonstration.

### Integrated application example

The executable integrated example uses the configuration below. Do not confuse its built cache or serving process with the loader-only example.

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=datasets/chunking/docs \
DATASET_NAME=semanticbench-directory-tutorial \
DOCUMENT_EXCLUDE=drafts,generated,*.draft.md \
DIRECTORY_INDEX_DIR=/tmp/semanticbench-directory-tutorial-cache \
DIRECTORY_INDEX_MODE=auto \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

This command uses the current Phase 11 heading default (128 content tokens, zero overlap). The synthetic demonstration is untouched. The first directory startup reads and builds the collection; later starts can validate a compatible cache. The cache is covered in Chapter 12.

## Explanation of the example

The command switches the source and points at a read-only public directory. The process reads only `.md` and `.txt`, applies the configured exclusions and builds the active document collection. The public collection is small, so the command is a practical exercise rather than a performance test.

The response exposes normalized relative paths, not the absolute filesystem root. A result carries the original passage text and the optional heading/line metadata. The frontend hides synthetic example buttons while a directory collection is active.

## Progressive walkthrough

1. Inspect the source tree with a file listing. Identify Markdown files, nested headings and any excluded path.
2. Start the backend with the directory variables. Read the startup output and `/api/info`.
3. Search for a phrase from a known procedure. Inspect the `relative_path`, section breadcrumb and source line range.
4. Add `DOCUMENT_EXCLUDE` and observe that excluded files do not appear in the document list.
5. Point `DOCUMENT_ROOT` at a missing directory. Confirm that startup fails and does not fall back to synthetic.
6. Return to `DOCUMENT_SOURCE=synthetic` and restart. Confirm the 48-document demonstration is restored.

## Complete commands

```sh
curl -sS http://127.0.0.1:8080/api/health
curl -sS http://127.0.0.1:8080/api/info | jq '{collection_name,source_type,supported_file_types,document_count,passage_count,chunking}'
curl -sS http://127.0.0.1:8080/api/documents | jq '.[:3]'
curl -sS -X POST http://127.0.0.1:8080/api/search/semantic \
  -H 'content-type: application/json' \
  -d '{"query":"reverse a posted receipt","top_k":5}' | jq '.results[0] | {document_id,passage_id,relative_path,passage_metadata}'
```

Use the query from the public collection; a phrase that is not in the chosen documents may correctly return no relevant result.

## Expected output

- `/api/info` reports `source_type: "directory"`, the selected `collection_name`, `supported_file_types: ["md","txt"]`, document and passage counts, and the active chunking configuration.
- `/api/documents` lists document IDs, titles and normalized relative paths.
- Search results include `relative_path` and optional `passage_metadata` (section heading, parent path, line range, token count, chunking strategy and context data where enabled).
- A missing or empty root is a configuration/startup error, not a synthetic fallback.

## Integration

The directory loader feeds the same chunker, embedding model, BM25 index and hybrid layer as the synthetic source. It does not implement a separate retrieval algorithm. Phase 11 changes passage boundaries, Phase 12 persists the resulting generation, Phase 13 adds optional context, and Phase 14 adds document-level incremental updates. The source itself remains read-only.

## Testing instructions

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test directory
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test directory_api
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test startup
```

The tests cover loading, exclusions, hidden/symlink handling, failure behavior, API fields and source configuration. The full instructions are in [RUN-AND-TEST.md](../docs/RUN-AND-TEST.md).

## Troubleshooting

- **Startup says `DOCUMENT_ROOT` is required.** Set `DOCUMENT_SOURCE=directory` and a root.
- **A file is missing from the collection.** Check extension, hidden components, symbolic-link status and `DOCUMENT_EXCLUDE`.
- **`/api/info` still shows synthetic.** Restart the backend; configuration is read at startup.
- **The source was modified.** The current cache may be stale or invalid; see Chapter 12 and use an explicit mode.
- **The frontend still shows manufacturing examples.** Restart the browser after the backend reports a directory collection, and verify the page is using the active backend.

## Experimental observations

The Phase 10 acceptance was a read-only, qualitative directory run and a small public collection. It established the loader and safety boundaries, not a general retrieval-accuracy result. The Phase 11 and 13 papers provide the controlled retrieval evidence for later passage policies.

## Known limitations

- No PDF/Word conversion, OCR or arbitrary upload.
- Symlinks and hidden paths are deliberately skipped.
- One collection per process.
- No multiple active indexes.
- The loader-only example does not chunk, embed or persist; those are demonstrated by the integrated application and the later chapters. The loader skips hidden paths and symlinks as documented.

## Reader exercises

1. Run the public collection with the default heading configuration and inspect `/api/info`.
2. Add an exclusion and verify its effect.
3. Search for a phrase that appears in more than one section. Compare the returned passages.
4. Try a nonexistent root and explain the failure.
5. Propose how a future example could isolate the loader without the full HTTP application.

## Related AI development prompt

[Phase 10 prompt](../prompts/10-configurable-document-directory.md).

## Related white papers

- [Paper 00 — AI Where It Matters](../docs/whitepapers/00-ai-where-it-matters.md)
- No dedicated Phase 10 white paper exists. The [Phase 11A paper](../docs/whitepapers/02-document-structure-and-chunking-strategy.md) and [Phase 12A paper](../docs/whitepapers/03-index-persistence-and-performance.md) use the directory foundation as background.

## Summary

Directory mode is an explicit, read-only source choice. It shares the retrieval pipeline with the synthetic collection, preserves relative provenance and never silently changes source. Its safety and configuration boundaries are part of the application contract.

## Next

[Chapter 11 — Heading-aware document chunking](11-heading-aware-chunking.md)

## Chapter navigation

**Previous:** [Chapter 9 — Identifier-aware hybrid retrieval](09-identifier-aware-hybrid-retrieval.md) · **Tutorial index:** [tutorial/README.md](README.md) · **Next:** [Chapter 11 — Heading-aware document chunking](11-heading-aware-chunking.md)
