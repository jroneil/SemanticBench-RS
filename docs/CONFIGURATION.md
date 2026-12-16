# Configuration reference

This is the centralized reference for the actual process environment read by SemanticBench-RS. The implementation is authoritative; this page records the defaults and validation rules in the current checkout. The example file [`backend/document-source.example.env`](../backend/document-source.example.env) is a starting point and is **not loaded automatically** by the Rust backend.

The synthetic demonstration is the default. Directory mode is an explicit, read-only source choice. Runtime settings such as the port, concurrency, cache path and startup mode are excluded from the index compatibility identity.

## Backend process

| Variable | Default | Allowed values | Effect |
|---|---|---|---|
| `LISTEN_ADDRESS` | `127.0.0.1` | IP address | Bind address for the Axum server |
| `PORT` | `8080` | TCP port | Backend listen port |
| `SEMANTIC_CONCURRENCY` | `1` | positive integer | Concurrent semantic inference permits; excess semantic work is rejected with 503 |
| `HF_HOME` | environment/standard cache | directory path | Hugging Face model cache location |
| `HF_HUB_OFFLINE` | unset | `1` enables offline; other values do not | Model lookup/cache behavior |
| `DOCUMENT_SOURCE` | `synthetic` | `synthetic`, `directory` | Select the active source for the process |
| `DIRECTORY_INDEX_DIR` | `<backend>/indexes/directory` | non-empty path | Directory cache location; relative env values resolve against the process working directory |
| `DIRECTORY_INDEX_MODE` | `auto` | `auto`, `rebuild`, `incremental`, `cache-only` | Directory cache behavior |

The model, tokenizer and revision are pinned in code, not selected by an environment variable. The project currently supports `sentence-transformers/all-MiniLM-L6-v2` at revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`, with 384 dimensions, CPU float32 inference, mean pooling and L2 normalization.

`DIRECTORY_INDEX_MODE`:

- `auto` — load a compatible validated index or build a complete one.
- `rebuild` — ignore a compatible index and build a complete one.
- `incremental` — load, safely reuse compatible document work, or fall back to a complete build with an observed reason.
- `cache-only` — load a compatible validated index; refuse to build.

`index inspect`, `index plan`, `index rebuild` and `index remove` are CLI operations in [`backend/src/main.rs`](../backend/src/main.rs). `index plan` is read-only and does not load the embedding model. `index rebuild` requires directory mode.

## Synthetic source

`synthetic` is the default. It uses the bundled JSON corpus and its separate semantic/BM25 index files.

| Variable | Default | Allowed values | Effect |
|---|---|---|---|
| `DATASET_PATH` | `<backend>/../datasets/manufacturing/documents.json` | path | Synthetic document JSON |
| `SEMANTIC_INDEX_PATH` | `<backend>/indexes/manufacturing-v1.json` | path | Synthetic semantic index |
| `BM25_INDEX_PATH` | `<backend>/indexes/manufacturing-bm25-v1.json` | path | Synthetic BM25 index |

The synthetic demonstration is 48 documents and 48 passages with fixed-token 128-token windows and 16-token overlap. Synthetic-only paths are ignored in directory mode. Directory settings are ignored in synthetic mode. The default synthetic demonstration does not enable tail balancing or contextual enrichment.

## Directory source

`DOCUMENT_SOURCE=directory` requires `DOCUMENT_ROOT`. The loader reads `.md` and `.txt` files only, recursively, skipping hidden path components, symbolic links and configured exclusions. It never writes to the source tree. The application does not fall back to synthetic data when a directory configuration is invalid.

| Variable | Default | Allowed values | Effect |
|---|---|---|---|
| `DOCUMENT_ROOT` | required | non-empty path | Source directory; relative values resolve against the process working directory |
| `DATASET_NAME` | root directory name | non-empty string | Collection ID/name; participates in the source fingerprint |
| `DOCUMENT_EXCLUDE` | none | comma-separated path components or patterns | Exclude matching relative paths |
| `DOCUMENT_CHUNK_STRATEGY` | `heading` (when directory mode is selected) | `fixed`, `heading` | Passage boundary strategy |
| `DOCUMENT_CHUNK_TOKENS` | `128` | `1..=254` | Content-token budget per passage |
| `DOCUMENT_CHUNK_OVERLAP` | `0` | `< DOCUMENT_CHUNK_TOKENS` | Overlap between fixed or split heading passages |
| `DOCUMENT_TAIL_BALANCING` | `false` | `true`, `false` | Enable pair-local tail balancing; requires heading chunking |
| `DOCUMENT_MINIMUM_TAIL_TOKENS` | `32` | when enabled, `1..=DOCUMENT_CHUNK_TOKENS` | Minimum trailing passage size before balancing |
| `DOCUMENT_SEMANTIC_CONTEXT` | `none` | `none`, `current-heading`, `heading-hierarchy`, `title-and-heading-hierarchy` | Semantic-only context policy |
| `DOCUMENT_SEMANTIC_CONTEXT_TOKENS` | `48` | `1..=254` | Maximum semantic heading-prefix budget |
| `DOCUMENT_BM25_CONTEXT` | `none` | same four values | BM25-only context policy |
| `DOCUMENT_BM25_CONTEXT_TOKENS` | `48` | `1..=254` | Maximum BM25 heading-prefix budget |

The heading-aware strategy uses Markdown structure and provides heading paths. Tail balancing is only valid with heading-aware chunking. Context transforms are independent: the semantic and BM25 inputs can have different policies and budgets. The original source passage is retained separately.

The `DOCUMENT_*` chunking/context variables are directory settings; the synthetic demonstration keeps its original fixed 128/16 behavior and does not use these values. Phase 11 made heading 128/0 the directory default. Phase 13 keeps both transforms disabled by default.

## Frontend

The Next.js server reads its backend URL server-side:

| Variable | Default | Effect |
|---|---|---|
| `BACKEND_URL` | `http://127.0.0.1:8080` | Upstream Rust API used by the same-origin proxy |
| `PORT` | Next.js default (`3000`) | Frontend server port |
| Host binding | `127.0.0.1` via the `npm run dev`/`npm run start` scripts | The scripts pass `-H 127.0.0.1`; Next.js itself otherwise defaults to `0.0.0.0` |
| `NODE_ENV` | framework default | Standard Next.js mode |

`BACKEND_URL` is not a browser variable. Set it in `frontend/semanticbench-ui/.env.local` or the process environment. The optional example file in the repository is not automatically copied. The frontend and backend ports are separate; the automated integration tests use 18080/13000.

The package scripts bind `next dev` and `next start` to `127.0.0.1` with `-H 127.0.0.1`. `npm run dev -- -H 0.0.0.0` or an equivalent Next.js override would change that boundary; explicit network exposure is outside the supported educational configuration. The backend loopback default does not protect a network-exposed frontend proxy. The application is unauthenticated, directory collections may contain sensitive documents, and persisted indexes may contain source text and embeddings. See the root README and [RUN-AND-TEST](RUN-AND-TEST.md) for the local security boundary.

## Offline operation

The first Rust/npm dependency fetch and the first model download need network access. After dependencies and model files are cached, the documented commands can use Cargo's `--offline` and `HF_HUB_OFFLINE=1`. The Python reference can use its cached model in the same way. Offline behavior is verified for the documented commands; it is not a guarantee about an arbitrary proxy, DNS or model-cache failure.

## Index compatibility

A directory index ID is the SHA-256 of the compatibility object. The current compatibility identity includes:

- schema version (currently 3);
- semantic file format (currently 2);
- source identity: mode, dataset ID, fingerprint, document count, source bytes and inclusion rules;
- model identity: model ID, revision, tokenizer identity, dimensions, pooling, normalization and maximum sequence tokens;
- chunking strategy, token limit and overlap;
- chunking algorithm version;
- tail-balancing enabled flag and minimum tokens;
- semantic and BM25 context policies and token budgets;
- passage-transform version;
- BM25 format, tokenizer and parameters.

The source fingerprint is a SHA-256 over the dataset name, inclusion rules, normalization, sorted documents, paths, content digests and sizes; the source root itself is excluded. Changing source content or any compatibility field creates a different entry. Changing `PORT`, `LISTEN_ADDRESS`, `SEMANTIC_CONCURRENCY`, `HF_HOME`, `HF_HUB_OFFLINE`, `DIRECTORY_INDEX_DIR`, `DIRECTORY_INDEX_MODE` or the frontend URL does not change the compatibility identity; it may still require a restart for the process to use the new value.

Schema-2 indexes remain readable for legacy startup/load, but they cannot be incremental reuse candidates because they have no document catalog. A schema-3 rebuild/update is required for incremental reuse. A corrupt, incomplete or incompatible candidate is rejected. A failed replacement leaves the previous valid generation intact.

The index is an application cache, not a database. The source tree is authoritative. The cache contains source text and embeddings and must be protected accordingly. There is no automatic eviction or quota policy.

## Related documents

- [Run-and-test guide](RUN-AND-TEST.md)
- [Architecture](ARCHITECTURE.md)
- [API reference](API.md)
- [Directory/indexing modes](12-persistent-directory-indexes-and-performance.md)
- [Incremental indexing](14-incremental-document-indexing.md)
- [Phase 13 context/tail settings](13-contextual-passage-enrichment.md)
- [Example process environment](../backend/document-source.example.env)
