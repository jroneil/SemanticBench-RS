# Running and testing SemanticBench-RS

This is the standalone operational guide for the repository. It covers prerequisites, first-time setup, running the Rust API and Next.js interface, manual acceptance testing, direct API requests, automated tests, integration testing, troubleshooting and shutdown. The current configuration and endpoint references are in [docs/CONFIGURATION.md](CONFIGURATION.md) and [docs/API.md](API.md); the learning-path map is [docs/LEARNING-PATH-MATRIX.md](LEARNING-PATH-MATRIX.md). The Phase 16 publication-preparation verification is at the end; earlier Phase 15A, Phase 14C and Phase 14A records remain historical. The conceptual implementation is described in [Chapter 7](../tutorial/07-axum-rest-api.md), [Chapter 8](../tutorial/08-nextjs-search-interface.md), the [Phase 09 hybrid guide](09-identifier-aware-hybrid-retrieval.md), the [Phase 10 directory guide](10-configurable-document-directory.md), the [Phase 11 chunking guide](11-heading-aware-chunking.md), the [Phase 12 persistence guide](12-persistent-directory-indexes-and-performance.md), the [Phase 13 contextual enrichment guide](13-contextual-passage-enrichment.md), the [Phase 14 incremental indexing guide](14-incremental-document-indexing.md) and [Paper 05](whitepapers/05-incremental-indexing.md); this guide concentrates on commands and observable behavior.

The application has two processes. The Rust backend serves the API on `127.0.0.1:8080` by default. The Next.js server serves the browser interface on `127.0.0.1:3000` (shown as `localhost`) and proxies browser requests to the backend. The documented `npm run dev` and `npm run start` scripts bind Next.js to `127.0.0.1` with `-H 127.0.0.1`; Next.js itself otherwise defaults to `0.0.0.0`. The browser never calls the Rust port directly. The Rust server has no page at its root: opening `http://127.0.0.1:8080/` in a browser returns `{"error":"endpoint not found"}`. Open `http://localhost:3000` for the interface, and use `/api/health` on the backend port for its readiness check.

Automated integration tests deliberately use a different pair of ports:

| Purpose | Rust backend | Next.js | Playwright browser base |
|---|---|---|---|
| Normal development | `8080` | `3000` | — |
| Automated integration | `18080` (hardcoded in the test) | `13000` (`TEST_BASE_URL` default) | `http://127.0.0.1:13000` |

Do not mix the two port sets. Section I gives the complete three-terminal integration sequence.

Verified on 2026-12-14 on Ubuntu 26.04.1 LTS, x86_64, with rustc/Cargo 1.100.0, Node.js 24.18.0, npm 12.1.0, Python 3.14.4 and Google Chrome 157.0.8103.38. Commands and outputs below are from that verification. Timings and small floating-point values vary between runs and machines; rankings in this guide are observations, not guarantees. See the verification record at the end for exact scope and limitations.

## A. Prerequisites

### Needed for normal application operation

| Requirement | Notes |
|---|---|
| Repository checkout | Clone or unpack the repository. |
| Rust and Cargo | A current stable toolchain. `backend/Cargo.toml` does not declare a `rust-version`; it uses edition 2021. Verified with rustc/Cargo 1.100.0. `Cargo.lock` pins the dependencies. |
| Node.js and npm | The installed Next.js 16.5.1 declares `engines.node >=20.9.0`. Verified with Node.js 24.18.0 and npm 12.1.0. Use `npm ci` so the lockfile is honored. |
| Model cache | The pinned `sentence-transformers/all-MiniLM-L6-v2` revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`, about 88 MB in the Hub cache. First download needs access to `huggingface.co`; no Hugging Face account or token is required. |
| Synthetic indexes | For the default synthetic collection, generated locally from `datasets/manufacturing/documents.json` into `backend/indexes/`. They are ignored by Git and must be built once. Directory mode does not use these files; it uses its own validated cache. |
| Directory index cache | Optional. The first `auto` directory startup builds it; later startups can reuse it. Default cache root: `backend/indexes/directory`. Ignored by Git. Override with `DIRECTORY_INDEX_DIR`. |
| A web browser | Any current browser for manual use. |
| A C/C++ build toolchain | Needed by some Cargo dependencies on some systems. If Cargo reports a missing compiler or linker, install your platform's standard build tools. |

After the initial downloads, normal operation does not need Python, the internet, a GPU or a paid inference service. The backend runs model inference locally on the CPU.

### Needed only for development or verification

| Requirement | Purpose |
|---|---|
| Python 3.14.4 with venv and pip | Reference implementation and Python reference tests only. The lockfile is [reference-python/requirements-lock.txt](../reference-python/requirements-lock.txt). Normal application startup and the Rust/Next.js application do not invoke Python. |
| Google Chrome or Chromium | Playwright browser tests. See the browser note below. |
| `cargo fmt` and `cargo clippy` | Formatting and lint verification during Rust development. |
| `curl` | Direct API checks and readiness checks shown in this guide. |
| Git | Cloning the repository and tracking changes. |

The Playwright configuration always launches an explicit executable: `CHROME_PATH` if set, otherwise `/usr/bin/google-chrome`, with `--no-sandbox`. The browser tests use that system browser; they do not automatically use a browser installed by `npx playwright install`. Install Google Chrome or a compatible Chromium and set `CHROME_PATH` to its executable if it is not at `/usr/bin/google-chrome`.

### Environment variables

| Variable | Read by | Default | When to set it |
|---|---|---|---|
| `HF_HOME` | Rust model loader and Python reference | `~/.cache/huggingface` | Set to a shared cache directory in every backend terminal. This guide uses `$PWD/reference-python/.cache/huggingface`. The Hugging Face tools append `hub/` inside it. |
| `HF_HUB_OFFLINE` | Rust model loader and Python reference | unset | Set to `1` after the model is cached to forbid network access. The Rust cache check treats exactly the value `1` as offline. |
| `PORT` | Rust backend and Next.js CLI (`next dev` / `next start`) | Rust `8080`; Next.js `3000` | Set to change the listening port. |
| `LISTEN_ADDRESS` | Rust backend | `127.0.0.1` | Optional bind address. |
| `DATASET_PATH` | Rust backend | `<backend>/../datasets/manufacturing/documents.json` | Optional corpus override. |
| `SEMANTIC_INDEX_PATH` | Rust backend | `<backend>/indexes/manufacturing-v1.json` | Optional semantic index override. |
| `BM25_INDEX_PATH` | Rust backend | `<backend>/indexes/manufacturing-bm25-v1.json` | Optional BM25 index override. |
| `SEMANTIC_CONCURRENCY` | Rust backend | `1` | Optional; accepted range is 1–64. |
| `DOCUMENT_SOURCE` | Rust backend | `synthetic` | Select `synthetic` (bundled demonstration data) or `directory`. Invalid values fail startup. |
| `DOCUMENT_ROOT` | Rust backend (directory mode) | unset; required in directory mode | Absolute path, or a relative path resolved against the backend process working directory. |
| `DATASET_NAME` | Rust backend (directory mode) | root directory name | Optional collection name for directory mode; ignored in synthetic mode. |
| `DOCUMENT_EXCLUDE` | Rust backend (directory mode) | unset | Comma-separated exclusion patterns matched against relative paths/components. Hidden paths are always excluded. |
| `DOCUMENT_CHUNK_STRATEGY` | Rust backend (directory mode) | `heading` | Directory chunking strategy: `heading` or `fixed`. Ignored in synthetic mode. `fixed` preserves the Phase 10 baseline. |
| `DOCUMENT_CHUNK_TOKENS` | Rust backend (directory mode) | `128` | Maximum content tokens per directory passage. Must be between 1 and 254. Ignored in synthetic mode. |
| `DOCUMENT_CHUNK_OVERLAP` | Rust backend (directory mode) | `0` | Maximum overlap tokens. Must be smaller than `DOCUMENT_CHUNK_TOKENS`. Ignored in synthetic mode. |
| `DOCUMENT_TAIL_BALANCING` | Rust backend (directory mode) | `false` | Enable optional pair-local tail balancing. `true`, `false`, `1`, `0`, `yes`, `no`, `on` or `off`. Requires `DOCUMENT_CHUNK_STRATEGY=heading`. |
| `DOCUMENT_MINIMUM_TAIL_TOKENS` | Rust backend (directory mode) | `32` | Minimum tail threshold when tail balancing is enabled. Must be between 1 and `DOCUMENT_CHUNK_TOKENS`. |
| `DOCUMENT_SEMANTIC_CONTEXT` | Rust backend (directory mode) | `none` | Semantic prefix policy: `none`, `current-heading`, `heading-hierarchy` or `title-and-heading-hierarchy`. |
| `DOCUMENT_SEMANTIC_CONTEXT_TOKENS` | Rust backend (directory mode) | `48` | Semantic heading-prefix budget. Between 1 and 254. The full source passage is never truncated. |
| `DOCUMENT_BM25_CONTEXT` | Rust backend (directory mode) | `none` | BM25 prefix policy, independent of semantic context. |
| `DOCUMENT_BM25_CONTEXT_TOKENS` | Rust backend (directory mode) | `48` | BM25 heading-prefix budget. Between 1 and 254. |
| `DIRECTORY_INDEX_DIR` | Rust backend (directory mode) | `<backend>/indexes/directory` | Cache root for persisted directory indexes. Relative paths resolve against the backend process working directory. Ignored by Git. |
| `DIRECTORY_INDEX_MODE` | Rust backend (directory mode) | `auto` | `auto` reuses a compatible valid cache or builds; `incremental` reuses compatible document work; `cache-only` refuses to build; `rebuild` ignores a compatible cache and builds a replacement. |
| `BACKEND_URL` | Next.js server route handler | `http://127.0.0.1:8080` | Set when the Rust backend is not on port 8080. It is a server-side variable and is not sent to the browser. The optional `frontend/semanticbench-ui/.env.local` file can supply it. |
| `TEST_BASE_URL` | Playwright configuration | `http://127.0.0.1:13000` | Set to the Next.js address used by fixture or integration tests. |
| `CHROME_PATH` | Playwright configuration | `/usr/bin/google-chrome` | Set to the Chrome/Chromium executable to launch. |

There is no `NEXT_PUBLIC_BACKEND_URL` variable in this implementation, and Playwright does not read `PORT`. `BACKEND_URL` is the base address only; the proxy appends `/api/<route>`. A trailing slash is stripped, but an address ending in `/api` would produce `/api/api/...` and is wrong.

No environment file is required when the backend is on 8080. Export the variables in the shell that starts each process (or pass them inline before the command). The backend reads its variables from the process environment. The Next.js server reads `BACKEND_URL` from its process environment and can also load the optional, ignored `frontend/semanticbench-ui/.env.local` file. Use only `KEY=value` lines in that file, such as `BACKEND_URL=http://127.0.0.1:18080`; a shell command is not valid there. The tests and examples below set variables directly in the shell or in `.env.local`.

Configuration precedence is mode-based. In `synthetic` mode, `DATASET_PATH`, `SEMANTIC_INDEX_PATH` and `BM25_INDEX_PATH` apply; directory-only variables, including `DOCUMENT_CHUNK_*`, `DOCUMENT_TAIL_BALANCING`, `DOCUMENT_MINIMUM_TAIL_TOKENS` and the four `DOCUMENT_*_CONTEXT*` variables, are ignored. In `directory` mode, `DOCUMENT_ROOT`, `DATASET_NAME`, `DOCUMENT_EXCLUDE`, all chunk/transform variables and the directory cache settings apply; the synthetic path variables are ignored. The first run builds and persists the directory indexes; a later run validates and can reuse them. An invalid directory, chunking, tail, context or cache configuration fails startup and never falls back to the synthetic collection. The cache directory and mode are runtime settings and are not part of the index compatibility identity. The tail and context settings are part of that identity. See [the Phase 10 guide](10-configurable-document-directory.md) for loader rules, [the Phase 11 guide](11-heading-aware-chunking.md) for chunking rules and measured results, [the Phase 12 guide](12-persistent-directory-indexes-and-performance.md) for the fingerprint, compatibility, validation and publication protocol, and [the Phase 13 guide](13-contextual-passage-enrichment.md) for the tail/context experiment.

The backend's default synthetic filesystem paths are compiled from `CARGO_MANIFEST_DIR` when the backend is built. If you move the compiled binary away from the build tree, set `DATASET_PATH`, `SEMANTIC_INDEX_PATH` and `BM25_INDEX_PATH` explicitly. A relative `DOCUMENT_ROOT` is resolved from the process working directory, not from the binary location.

### Disk and memory

Observed sizes on the verification machine:

| Item | Approximate size |
|---|---|
| Pinned model cache | 88 MB |
| Generated synthetic indexes | 288 KB total |
| Public directory cache (69 heading-128/0 passages) | 295,364 bytes of indexed bundle data, reported as 288.4 KiB |
| Private directory cache (1,126 documents, 19,369 heading-128/0 passages) | 70,701,410 bytes (67.43 MiB) |
| Rust `target/` directory after release builds | 4.5 GB |
| Frontend `node_modules/` | 512 MB |
| Frontend `.next/` production build | 86 MB |
| Optional Python reference virtual environment | 1.4 GB |

Allow roughly 8 GB of free disk for a full development checkout with Rust, Node.js and the optional Python reference environment. A checkout that only runs the compiled backend and the production frontend needs much less after the build artifacts are produced.

The backend loads the model weights (about 90 MB) into memory. On the public directory collection, cold-build processes peaked at about 190 MiB and warmed cache-only processes settled near 105 MiB after readiness; a cold process that had just built the index settled near 124 MiB. The private 1,126-document acceptance collection peaked at about 538 MiB during cold construction and settled near 475 MiB; its warm cache-load process peaked near 380 MiB and settled near 295 MiB. Next.js, a browser and a Python environment need additional memory. At least 1 GB of free RAM is a reasonable floor; 4 GB or more gives comfortable headroom for an editor, both servers and a browser. Representative searches increased resident memory without raising the observed peak; memory was not profiled under sustained request load.

## B. First-time setup

Run the following from a shell with network access on the first pass. Some commands use the current shell's exported variables, so either run the whole sequence in one shell or repeat the exports when you open a new terminal.

### 1. Clone and enter the repository

```sh
git clone https://github.com/jroneil/SemanticBench-RS.git
cd SemanticBench-RS
```

Expected: Git creates the checkout and enters it. If you already have a checkout, just `cd` into its root.

Check the tools:

```sh
rustc --version
cargo --version
node --version
npm --version
git --version
```

Expected on the recorded machine:

```text
rustc 1.100.0 (0ef1bc386 2026-11-09)
cargo 1.100.0 (3acc79c0f 2026-11-05)
v24.18.0
12.1.0
git 2.53.0
```

Your versions may be newer.

### 2. Download the Rust dependencies

```sh
cargo fetch --manifest-path backend/Cargo.toml --locked
```

Expected: the command exits 0. A first run prints download progress; a later run is silent. This stores crates in Cargo's cache so later commands can use `--offline`.

### 3. Prepare the Hugging Face cache

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
```

Expected: no output. The directory is created as needed and is ignored by Git. Use the same `HF_HOME` in every terminal that runs the Rust backend. The model files end up under:

```text
$HF_HOME/hub/models--sentence-transformers--all-MiniLM-L6-v2/snapshots/1110a243fdf4706b3f48f1d95db1a4f5529b4d41/
```

The Rust loader checks that snapshot layout directly, so it can share the cache with Python.

### 4. Download the pinned model

```sh
unset HF_HUB_OFFLINE
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example simple
```

`--offline` here is Cargo's dependency flag. The Hugging Face downloader is still allowed to use the network because `HF_HUB_OFFLINE` is unset. If the model is already cached, the command reuses it.

Expected output (numbers may vary slightly):

```text
Embedding dimensions: (3, 384)
First five values: [-0.052897964, 0.0214386, 0.06014177, 0.018711353, -0.017630378]
Cosine similarity:
[1.0000001, 0.6569411, 0.09155611]
[0.6569411, 1.0000002, 0.020725321]
[0.09155611, 0.020725321, 0.9999998]
```

This downloads `config.json`, `tokenizer.json` and `model.safetensors` for the pinned revision. No token or account is needed. Once cached, the backend can run with `HF_HUB_OFFLINE=1`.

For the equivalent Python-only route, or when regenerating the Python reference, complete the optional Python setup at the end of this section and run `reference-python/.venv/bin/python reference-python/reference.py`. The application itself does not need that step.

### 5. Compile the Rust backend

```sh
cargo build --release --manifest-path backend/Cargo.toml --locked --offline
```

Expected: Cargo reports that the `release` profile finished and exits 0. This builds the library and the `semanticbench` binary. Examples are compiled on demand by the commands that use them.

### 6. Install the frontend dependencies

```sh
cd frontend/semanticbench-ui
npm ci
cd ../..
```

Expected: npm installs exactly the lockfile and exits 0, for example `added 431 packages, and audited 432 packages` and `found 0 vulnerabilities`. npm may print `ERESOLVE` peer warnings about ESLint 10 versus some Next.js ESLint plugins; the installation still succeeds. Use `npm ci`, not `npm install`, when following this guide so `package-lock.json` is not changed.

### 7. Build both search indexes

```sh
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example semantic_search -- build
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example bm25_search -- build
```

Expected output on the recorded 48-document corpus (milliseconds and byte counts can vary):

```text
Model load: 101.30 ms
Indexed 48 documents, 48 passages, 384 dimensions
Index creation: 601.99 ms; index size: 237293 bytes
Index: /path/to/SemanticBench-RS/backend/indexes/manufacturing-v1.json
Indexed 48 documents, 48 passages; vocabulary: 415; k1=1.2, b=0.75
Index creation: 0.37 ms; index size: 53040 bytes
```

The files are:

- `backend/indexes/manufacturing-v1.json` — semantic embeddings, format version 1, 384 dimensions.
- `backend/indexes/manufacturing-bm25-v1.json` — BM25 postings, format version 1, `k1=1.2`, `b=0.75`.

Both are generated, ignored by Git, and must match the corpus and configuration the backend loads. The backend validates the corpus fingerprint, model revision, dimensions, chunking configuration, passage text and counts at startup.

Hybrid retrieval adds no generated index file. It builds an in-memory identifier map from the semantic index's document IDs, titles and passage text at startup, and it uses the existing semantic and BM25 indexes unchanged.

### Build, rebuild and existing indexes

`build` refuses to overwrite an existing index. If the file already exists it exits with an error after loading the model (semantic) or immediately (BM25):

```text
Error: Custom { kind: AlreadyExists, error: "index exists; use rebuild" }
```

Use the existing index for an unchanged corpus; there is nothing to run. Use `rebuild` when you deliberately want to replace it:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example semantic_search -- rebuild
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example bm25_search -- rebuild
```

Rebuilding is required after changing `datasets/manufacturing/documents.json`, the model revision, the chunking configuration or an index format. Rebuild both indexes when the corpus changes. A running backend continues using the indexes it loaded at startup; restart it after a rebuild.

The verification run created the indexes from an empty `backend/indexes/` directory, confirmed that `build` reports an existing index, confirmed that `rebuild` replaces both files, and confirmed that the backend reuses existing indexes on restart.

### Directory-mode setup

Directory mode still needs the Rust dependencies, cached model, compiled backend and installed frontend dependencies, but it does not use the generated synthetic semantic or BM25 index files. Its first `auto` startup builds and persists a validated generation under `DIRECTORY_INDEX_DIR`; later startups can load it. A first build can be expensive for a large tree. A missing or invalid cache never falls back to the synthetic collection. Skip the synthetic index build commands when you only need a configured directory; see the directory startup commands in Section C and the complete rules in [the Phase 10 guide](10-configurable-document-directory.md), [the Phase 11 guide](11-heading-aware-chunking.md) and [the Phase 12 guide](12-persistent-directory-indexes-and-performance.md).

### Optional: Python reference environment

This is only needed to regenerate or verify the Python reference vectors. It is not needed to start or test the Rust/Next.js application.

```sh
python3 -m venv reference-python/.venv
reference-python/.venv/bin/python -m pip install --extra-index-url https://download.pytorch.org/whl/cpu -r reference-python/requirements-lock.txt
```

On the verification machine the standard command failed because `ensurepip` was unavailable in the distribution's venv support. The isolated alternative below was verified with a fresh temporary environment:

```sh
python3 -m venv --without-pip reference-python/.venv
python3 -m pip --python reference-python/.venv/bin/python install --extra-index-url https://download.pytorch.org/whl/cpu -r reference-python/requirements-lock.txt
```

Expected: dependencies such as `sentence-transformers==6.3.0`, `torch==2.15.0+cpu` and `transformers==5.27.1` install and the command exits 0. The environment takes about 1.4 GB. The model can be shared with the Rust commands through the `HF_HOME` setting above, but the Rust loader downloads only the files it needs. The Python Sentence Transformers pipeline requires additional model metadata; run the Python reference once online before setting `HF_HUB_OFFLINE=1` for Python. The clean-room Phase 16 verification observed this distinction.

## C. Running the application

Use two separate terminals. Both must remain running while you use the application.

### Terminal 1 — Rust backend

Starting directory: repository root.

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

Required variables: `HF_HOME` and `HF_HUB_OFFLINE=1` (after the model is cached). The default port is 8080; set `PORT=18080` before the command if 8080 is occupied.

Expected startup message (timings vary; with defaults the final address ends in `:8080`):

```text
startup: model <milliseconds> ms; indexes <milliseconds> ms; total <milliseconds> ms; listening 127.0.0.1:<port>
chunking: fixed; max tokens: 128; overlap: 16
```

The `chunking:` line reports the active configuration. Synthetic mode always reports its preserved fixed 128-token/16-overlap configuration. Directory mode reports the configured strategy, token budget and overlap before the port is opened.

The default port is 8080. The automated integration procedure in Section I deliberately uses 18080; use that port only when the backend was started with `PORT=18080` and the frontend has a matching `BACKEND_URL`. The process stays in the foreground; `Ctrl-C` stops it gracefully.

Verify readiness:

```sh
curl -sS http://127.0.0.1:8080/api/health
```

Expected:

```json
{"bm25_ready":true,"model_ready":true,"semantic_ready":true,"status":"ok"}
```

If you changed `PORT`, replace 8080 in the URL.

Do not open the Rust server's root URL expecting the application. `http://127.0.0.1:8080/` is not a web page and returns `{"error":"endpoint not found"}`; the browser interface is the Next.js URL from Terminal 2.

### Terminal 2 — Next.js frontend

Starting directory: `frontend/semanticbench-ui`.

```sh
npm run dev
```

With the backend on the default 8080, no other variable is needed. `BACKEND_URL` is read by the Next.js server, not by the browser. The documented scripts bind Next.js to loopback; `PORT` changes the port but not the bind address. If the backend uses another port, set it when starting Next.js (or in the optional `.env.local` described above):

```sh
BACKEND_URL=http://127.0.0.1:18080 PORT=3000 npm run dev
```

`PORT` is supported by the Next.js CLI for both `next dev` and `next start`; `npm run dev -- -p 3000` is equivalent. Do not set `NEXT_PUBLIC_BACKEND_URL`.

Expected startup message (port and timing vary):

```text
▲ Next.js 16.5.1 (Turbopack)
- Local:         http://localhost:3000
✓ Ready in 303ms
```

Open `http://localhost:3000` (or `http://127.0.0.1:3000`) in a browser. The sidebar should show **Backend ready** and the top bar **SYSTEM ONLINE** once the health and information requests succeed. If it shows **Backend unavailable**, see Section J. Keep both terminals running; stopping either process stops that part of the application.

**Local exposure and sensitive data.** This application has no authentication. The frontend proxy forwards the active collection's document and search endpoints, so a network-reachable frontend would expose that collection even when the backend itself is loopback-only. Loopback binding is the intended default security boundary; it is not an authentication or authorization system. Directory collections may contain sensitive documents, and persisted indexes may contain original source text and embeddings. Explicit network exposure is outside the supported educational configuration; `-H 0.0.0.0` or a reverse proxy would require a separate design and security review. Do not treat a local backend as protection for an externally accessible frontend proxy.

### Development versus optimized production builds

Development mode compiles the frontend on demand. It is suitable for development and for the browser tests in Sections H and I.

For an optimized frontend build, stop any running `next dev` first so both processes do not write the same `.next/` directory, then run from `frontend/semanticbench-ui`:

```sh
npm run build
BACKEND_URL=http://127.0.0.1:8080 PORT=3000 npm run start
```

Expected build result (abridged):

```text
▲ Next.js 16.5.1 (Turbopack)
✓ Compiled successfully
Route (app)
┌ ○ /
├ ○ /_not-found
├ ƒ /api/backend/[...path]
└ ○ /example
```

The `ƒ` route is the server-side same-origin proxy; it needs `BACKEND_URL` when the server starts. `npm run start` serves the prebuilt output and also prints a `Local: http://localhost:3000` line and `✓ Ready`. The `start` script passes `-H 127.0.0.1`. Rebuild after changing frontend source or `next.config.ts`. The Rust side already uses a release build with `cargo run --release`; the compiled executable is described in Section K.

Normal application use does not require an internet connection after the crates, npm packages, model and indexes are cached. The backend was verified with `HF_HUB_OFFLINE=1` against the cached model and indexes. Network-interface isolation was not part of that verification; see the limitations at the end.

### Directory collection mode

The default `DOCUMENT_SOURCE=synthetic` remains the bundled demonstration collection. To use a configured directory instead, run the backend from the repository root with directory variables:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=/absolute/or/relative/path/to/project/docs \
DATASET_NAME=my-project-docs \
DOCUMENT_EXCLUDE=drafts,generated,*.draft.md \
DOCUMENT_CHUNK_STRATEGY=heading \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=0 \
DIRECTORY_INDEX_DIR=/var/tmp/my-project-indexes \
DIRECTORY_INDEX_MODE=auto \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

`DOCUMENT_ROOT` may be absolute or relative to the backend process working directory. `DATASET_NAME` defaults to the root directory name, and `DOCUMENT_EXCLUDE` is optional. The backend recursively reads `.md` and `.txt` files, excludes hidden paths and configured patterns, never follows symbolic links, and builds or loads all three indexes. Synthetic index files are ignored in this mode. Directory chunking defaults to heading-aware 128-token chunks with zero overlap. To reproduce the Phase 10 baseline, set `DOCUMENT_CHUNK_STRATEGY=fixed` and keep 128/0. The model input window is 256 tokens including two special tokens, so the largest accepted `DOCUMENT_CHUNK_TOKENS` value is 254; a 256 value fails startup. Startup prints a discovery summary, source fingerprint timing, cache probe or build diagnostics, progress on standard error, index initialization time and the active collection. Large directories can take minutes on the first build; a validated warm cache removes the embedding work.

`DIRECTORY_INDEX_DIR` defaults to `backend/indexes/directory`. `DIRECTORY_INDEX_MODE` defaults to `auto`. Use `cache-only` to require an existing compatible cache or fail, and `rebuild` to ignore a compatible cache and construct a replacement. A cache is reused only when the live source fingerprint, model, tokenizer, chunking configuration, semantic format, BM25 configuration and bundle schema all match and all persisted files validate. The old generation remains active if a replacement fails. A running process keeps its loaded generation until restart; it does not watch the source files or the cache pointer.

Inspect, rebuild or remove cache entries with the compiled binary (the commands do not need a model load):

```sh
backend/target/release/semanticbench index inspect
backend/target/release/semanticbench index inspect <INDEX_ID>
backend/target/release/semanticbench index rebuild
backend/target/release/semanticbench index remove <INDEX_ID>
```

`index inspect` prints validation, compatibility, source fingerprint, dataset, model, chunking, document and passage counts, creation time, format version, footprint and current generation. With `DOCUMENT_SOURCE=directory` and a valid root it also evaluates compatibility; otherwise it prints "not evaluated". `index rebuild` requires directory mode. `index remove` refuses to delete a live build.

Use the same Terminal 2 frontend setup as above (set `BACKEND_URL` in `.env.local` if the backend port changes). Verify the active collection independently:

```sh
curl -sS http://127.0.0.1:8080/api/info
```

Expected fields include `"source_type":"directory"`, `"collection_name":"my-project-docs"`, `"supported_file_types":["md","txt"]`, `"index_ready":true`, numeric document/passage counts, `"index_build_ms"`, `"index_lifecycle"` and a `"chunking"` object such as `{"strategy":"heading","max_tokens":128,"overlap":0}`. `index_lifecycle` reports `initialization_mode` (`built` or `loaded`), `compatibility` (`compatible`, `missing`, `stale`, `incompatible`, `forced-rebuild` or `invalid-cache`), `validation`, `index_id`, `build_timestamp_unix_ms`, `initialization_ms` and `disk_footprint_bytes`. The frontend shows these as separate rows in **About this lab**. The search interface shows the active collection name, hides the manufacturing example-query buttons, and displays the active chunking configuration. Directory result cards show the section breadcrumb and one-based source line range. A missing, inaccessible or empty configured directory fails startup explicitly; it never falls back to the synthetic collection. Set `DOCUMENT_SOURCE=synthetic` (or unset the directory variables) and restart to return to the demonstration dataset. See [the Phase 10 guide](10-configurable-document-directory.md) for discovery rules, metadata, Markdown safety and Phase 10 acceptance results, [the Phase 11 guide](11-heading-aware-chunking.md) for chunking configuration and results, and [the Phase 12 guide](12-persistent-directory-indexes-and-performance.md) for the cache lifecycle and validation rules.

### Phase 13: tail balancing and contextual enrichment

The supplemental collection is
`datasets/contextual-enrichment/docs`. Its dataset name is
`contextual-enrichment-v1`, and its authored queries are in
`datasets/contextual-enrichment/queries.json`. The common starting configuration
is heading 128/0. All new transforms are disabled by default. The normal
synthetic demonstration is unchanged.

From the repository root, set the cache and model environment:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
```

**A — baseline.** Heading 128/0, no tail balancing, no context:

```sh
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=datasets/contextual-enrichment/docs \
DATASET_NAME=contextual-enrichment-v1 \
DOCUMENT_CHUNK_STRATEGY=heading \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=0 \
DOCUMENT_TAIL_BALANCING=false \
DOCUMENT_SEMANTIC_CONTEXT=none \
DOCUMENT_BM25_CONTEXT=none \
DIRECTORY_INDEX_DIR=/tmp/phase13-baseline-cache \
DIRECTORY_INDEX_MODE=auto \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

**B — tail balancing only.** Minimum tail 32:

```sh
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=datasets/contextual-enrichment/docs \
DATASET_NAME=contextual-enrichment-v1 \
DOCUMENT_CHUNK_STRATEGY=heading \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=0 \
DOCUMENT_TAIL_BALANCING=true \
DOCUMENT_MINIMUM_TAIL_TOKENS=32 \
DOCUMENT_SEMANTIC_CONTEXT=none \
DOCUMENT_BM25_CONTEXT=none \
DIRECTORY_INDEX_DIR=/tmp/phase13-tail-cache \
DIRECTORY_INDEX_MODE=auto \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

**C — semantic context only.**

```sh
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=datasets/contextual-enrichment/docs \
DATASET_NAME=contextual-enrichment-v1 \
DOCUMENT_CHUNK_STRATEGY=heading \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=0 \
DOCUMENT_TAIL_BALANCING=false \
DOCUMENT_SEMANTIC_CONTEXT=heading-hierarchy \
DOCUMENT_SEMANTIC_CONTEXT_TOKENS=48 \
DOCUMENT_BM25_CONTEXT=none \
DIRECTORY_INDEX_DIR=/tmp/phase13-semantic-cache \
DIRECTORY_INDEX_MODE=auto \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

**D — BM25 context only.**

```sh
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=datasets/contextual-enrichment/docs \
DATASET_NAME=contextual-enrichment-v1 \
DOCUMENT_CHUNK_STRATEGY=heading \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=0 \
DOCUMENT_TAIL_BALANCING=false \
DOCUMENT_SEMANTIC_CONTEXT=none \
DOCUMENT_BM25_CONTEXT=heading-hierarchy \
DOCUMENT_BM25_CONTEXT_TOKENS=48 \
DIRECTORY_INDEX_DIR=/tmp/phase13-bm25-cache \
DIRECTORY_INDEX_MODE=auto \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

**E — both contexts, no tail balancing.** Use the C command but set both
`DOCUMENT_SEMANTIC_CONTEXT=heading-hierarchy` and
`DOCUMENT_BM25_CONTEXT=heading-hierarchy` with 48-token budgets and
`DOCUMENT_TAIL_BALANCING=false`.

**F — combined candidate.** Tail balancing 32 plus both heading-hierarchy
contexts:

```sh
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=datasets/contextual-enrichment/docs \
DATASET_NAME=contextual-enrichment-v1 \
DOCUMENT_CHUNK_STRATEGY=heading \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=0 \
DOCUMENT_TAIL_BALANCING=true \
DOCUMENT_MINIMUM_TAIL_TOKENS=32 \
DOCUMENT_SEMANTIC_CONTEXT=heading-hierarchy \
DOCUMENT_SEMANTIC_CONTEXT_TOKENS=48 \
DOCUMENT_BM25_CONTEXT=heading-hierarchy \
DOCUMENT_BM25_CONTEXT_TOKENS=48 \
DIRECTORY_INDEX_DIR=/tmp/phase13-combined-cache \
DIRECTORY_INDEX_MODE=auto \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

Each configuration has a different compatibility identity and therefore its own
cache entry. To verify compatible reuse, repeat the same command with
`DIRECTORY_INDEX_MODE=cache-only`. To inspect entries:

```sh
backend/target/release/semanticbench index inspect
```

The inspect output now reports tail balancing, semantic/BM25 context and the
passage-transform version. Changing the tail threshold, a context policy or a
context budget changes the index ID; the old entry is not reused. The same
source, model, chunking and transform settings must be supplied to `cache-only`.

Inspect the original passage and the actual retrieval inputs:

```sh
curl -sS -X POST http://127.0.0.1:8080/api/search/semantic \
  -H 'content-type: application/json' \
  -d '{"query":"What must be done at the end of a real restore?","top_k":5}' |
jq '.results[] | {
  passage_id,
  heading_path: .passage_metadata.heading_path,
  original_source: .passage_text,
  semantic_input: .passage_metadata.semantic_input,
  bm25_input: .passage_metadata.bm25_input,
  context: .passage_metadata.context,
  tail_balanced: .passage_metadata.tail_balanced
}'
```

`passage_text` is always the original source passage. `semantic_input` and
`bm25_input` are the optional retrieval inputs. The context object records the
prefix, token counts, truncation/omission flags and BM25 term count. `/api/info`
reports the active settings and aggregate context statistics.

Run the public evaluation harness:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_contextual_enrichment -- \
  --output /tmp/chapter-13-contextual-enrichment.json
```

The harness evaluates the six primary configurations on both public
collections, builds and reloads isolated persistent indexes, and runs the
secondary current-heading/full/title comparison on the supplemental
collection. It validates the labels, computes retrieval/procedural/identifier
metrics, and records query-level results. The committed public evidence is
`benchmarks/chapter-13-contextual-enrichment.json`; the optional public-safe
private evidence can be merged with:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_contextual_enrichment -- \
  --private-acceptance benchmarks/chapter-13-raw/private-acceptance.json \
  --output /tmp/chapter-13-contextual-enrichment.json
```

The private acceptance requires access to the read-only external collection and
is not part of the public reproduction sequence. Its committed file contains no
private text, filenames, relative paths, absolute paths or query text.

Run the focused new tests and the full verification:

```sh
cargo test --manifest-path backend/Cargo.toml --release --locked --offline \
  --test contextual_enrichment
cargo test --manifest-path backend/Cargo.toml --release --locked --offline
cargo fmt --manifest-path backend/Cargo.toml --all -- --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline \
  --all-targets -- -D warnings
cd frontend/semanticbench-ui
npm run typecheck
npm run lint
npm run build
# Start a Next.js server at TEST_BASE_URL before the fixture suite (Section H).
npm run test:fixtures
```

Expected behavior of the focused tests: disabled tail balancing equals the
Phase 11 chunker; short tails are rebalanced within their section; naturally
short sections stay intact; source text, order and line ranges are preserved;
the 48-token context budget and 254/256 model limits are enforced; semantic,
BM25 and combined metadata are separate; exact identifiers stay source-grounded
while context-only identifier results are reported; and a changed tail or
context setting rejects the baseline cache. The Phase 13 collection labels and
the synthetic demonstration must not change.

For a manual comparison, run the server, open the frontend, select a method,
and try public supplemental queries such as:

```text
How do I inspect the Pump A gasket?
What must be done at the end of a real restore?
What warning applies after installing the Pump A seal, and what must be recorded?
What should I do if a locating pin will not engage during a Press B changeover?
VLV-310
What is the shelf life of the emergency seal kit?
```

The semantic and BM25 columns show different behavior for the same enriched
source. The hybrid column keeps the exact-identifier constraint. The result card
labels the original passage separately from source headings and the expandable
**Retrieval context**. Use the **About this lab** panel to confirm the active
tail/context settings and context statistics. Stop the directory server and
restart without the `DOCUMENT_*` variables to restore the synthetic
demonstration.

### Phase 14: incremental indexing and read-only planning

The public incremental collection is `datasets/incremental-indexing/source`, with
dataset name `incremental-indexing-v1`. Use a temporary copy for mutation
experiments. Schema-3 indexes add a document catalog and persisted build
operation. Schema-2 indexes still load but are not incremental reuse candidates.

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
export DOCUMENT_SOURCE=directory
export DOCUMENT_ROOT=datasets/incremental-indexing/source
export DATASET_NAME=incremental-indexing-v1
export DIRECTORY_INDEX_DIR=/tmp/phase14-demo-cache
```

Build a schema-3 baseline once:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline   --bin semanticbench -- index rebuild
```

Run a read-only plan. It loads source and the previous index but not the model,
does not acquire the build lock and publishes nothing:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline   --bin semanticbench -- index plan
```

Start the explicit incremental update:

```sh
DIRECTORY_INDEX_MODE=incremental PORT=18080   cargo run --release --manifest-path backend/Cargo.toml --locked --offline   --bin semanticbench
```

`DIRECTORY_INDEX_MODE` accepts `auto` (exact compatible load or complete rebuild),
`rebuild`, `incremental` (load, safe incremental update or observed fallback) and
`cache-only`. The normal synthetic demonstration is unchanged. Do not use
mutation experiments without an isolated source copy.

`/api/info` shows `index_lifecycle.schema_version` and
`last_index_operation` (mode, previous identity, source revalidation, change
counts, passage/embedding reuse, duration and fallback reason). The **About this
lab** panel labels this as the last persisted operation, distinct from current
startup mode. For a no-change incremental request, the compatible index is
loaded and the last operation remains the full build that produced it.

Focused tests:

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test incremental
```

The clean benchmark is produced at a clean implementation revision:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline   --example evaluate_incremental_indexing --   --output /tmp/phase14-incremental.json
```

The committed artifact is `benchmarks/chapter-14-incremental-indexing.json`.
Phase 14's harness measures library stages, not process startup; see the
[Phase 14 limitations](14-incremental-document-indexing.md#22-limitations).

## D. Manual browser testing

Start both servers as in Section C. Use a browser at `http://localhost:3000`. The following is an acceptance test of the visible behavior.

1. **Open the application.** The page shows the SemanticBench layout, navigation for Search, Documents and About this lab, an empty results placeholder, the active collection line, the example-query list in demonstration mode and a search form with method **Compare both** and results **Top 5**. Expected: no result cards are shown until a search is submitted. A directory collection replaces the synthetic example buttons with a collection note and displays its own collection name.

2. **Verify backend readiness.** The sidebar status reads **Backend ready** and the top bar reads **SYSTEM ONLINE**. Independently confirm with `curl -sS http://127.0.0.1:8080/api/health` (or the configured port); expected `{"bm25_ready":true,"model_ready":true,"semantic_ready":true,"status":"ok"}`. The page fetches health once when it loads; reload after starting a backend that was previously unavailable.

3. **Select comparison mode.** Use the **SEARCH METHOD** dropdown. Expected options: **Compare both**, **Compare all three**, **Semantic**, **BM25**, **Hybrid**. **Compare both** is the default. **Compare both** shows the semantic and BM25 columns with one overlap summary; **Compare all three** adds the hybrid column and pairwise overlap summaries.

4. **Enter a search query.** Type a query in **SEARCH QUERY**, or click an example button. Expected: an example only fills the input and focuses it; it does not run a search. Queries are limited to 2,048 UTF-8 bytes by the API and the input `maxLength` is 2048.

5. **Select top-K.** Use the **RESULTS** dropdown. Expected options: Top 3, Top 5, Top 10, Top 20. The initial value is Top 5. The selected value is sent as `top_k`; the backend rejects values outside 1–50 and the UI only offers 3, 5, 10 and 20.

6. **Execute the search.** Click **Search** or press Enter. Expected: while the request is in flight the button says **Search again** and a status line says `Searching local indexes… Previous results remain visible.` The heading shows `Search results for “<query>”`, and the semantic and BM25 columns are populated.

7. **Inspect semantic and BM25 results.** Expected: two columns, **Semantic** and **BM25**, each with its result count and total timing. Semantic is labeled `Cosine similarity · local embeddings`; BM25 is labeled `BM25 score · lexical matching`. Each card shows a rank, document ID, score to four decimal places, title, passage text, passage ID, and either `In both · other rank N` or `Only Semantic`/`Only BM25`. Directory result cards also show the section breadcrumb and one-based source line range with the token count. Scores use different scales and are not confidence percentages.

8. **Compare document rankings.** Use the example `vendor sent us bad parts`. On the recorded run, semantic ranked `NCR-004`, `QIN-002`, `RCV-001`, `RCV-004`, `SUP-001` while BM25 ranked `MNT-004`, `QIN-002`. For `SPEC-482`, BM25 put `QIN-001` first while semantic placed `QIN-001` third. Expected: the two methods do not have to agree; the cards show their relationship rather than declaring a winner.

9. **Inspect result overlap.** Expected: the **RESULT OVERLAP** panel reports `N shared of M unique documents`, the intersection ÷ union percentage with `descriptive, not accuracy`, and the per-card badges from step 7. When both result sets are empty the panel shows `0 shared of 0 unique documents` and `0% (both empty)` instead of dividing by zero. Overlap counts unique document IDs, not passages.

10. **Open a complete source document.** Click a result title. Expected: the document browser opens with **COMPLETE SOURCE DOCUMENT**, the selected title, its relative source path (or ID for synthetic documents) and its full source text. Alternatively use **Documents**, filter by path, ID or title, and select a document. Demonstration documents are fictional synthetic material; directory documents come read-only from the configured root. Markdown directory documents are rendered without executing embedded HTML or scripts.

11. **Return to search results.** Click **← Back to search results**. Expected: the previous query, method, top-K and result cards are still displayed; the search was not rerun.

12. **Open application information.** Click **About this lab**. Expected: backend version, embedding model, pinned revision, dimensions 384, collection name, source type, supported file types, indexed document and passage counts, index readiness, index build duration if available, active chunking strategy/token budget/overlap, methods, hybrid strategy, BM25 `k1`/`b` and index format versions. For the default demonstration collection the panel identifies the synthetic demonstration dataset and shows the preserved fixed 128/16 chunking; for a directory collection it names the configured collection and its active chunking configuration. If the backend information request failed, the panel says **Backend information unavailable.** The `/example` link runs a small health/info/semantic API demonstration through the same proxy.

13. **Test an empty query.** Submit the form with a blank or whitespace-only query. Expected: an alert says **Enter a search query.** The client rejects it before sending a request. A punctuation-only query such as `!!!` is different: the client sends it, and in BM25 or Compare mode the backend returns a 400 error (`query has no searchable terms`); the UI displays the backend's error text in the alert.

14. **Test an unrelated query.** Search for `how to cook pasta`. Expected: semantic search still returns its nearest passages and BM25 returns any passages containing its terms, because neither method has a relevance threshold. On the recorded run the top five were semantic `RCV-003`, `WI-004`, `TRN-003`, `SAF-001`, `TRN-002` and BM25 `RCV-003`, `SAF-004`, `CAPA-002`, `CAPA-003`, `CAPA-004`; one document was shared. BM25 can return no results for a query with no indexed terms; the empty column says **No results returned by BM25.**

15. **Test an exact identifier.** Search for `SPEC-482`. Expected: BM25 matches the literal token in `QIN-001`; semantic returns `RCV-002`, `CAL-003`, `QIN-001` in the recorded run. Search for `CAL-002`. Expected: BM25 returns nothing because document IDs are metadata and are not part of the indexed document text, while semantic still returns nearest passages. The document itself is still available through **Documents** or a semantic result.

16. **Test backend connection failure.** Stop the Rust terminal with `Ctrl-C`, then reload the browser. Expected: the sidebar shows **Backend unavailable** and the top bar **OFFLINE**. Submit a search; expected alert: **Backend connection unavailable** (the Next.js proxy returns HTTP 503). Restart the backend and reload; expected **Backend ready** again. The health status is not periodically polled, so a page that was already open when the backend stopped can still show the old status until reloaded.

17. **Compare all three with an exact identifier.** Select **Compare all three** and search `SPEC-482`. Expected: three columns appear; hybrid shows `QIN-001` with an **EXACT ID** badge and `Exact identifier match: SPEC-482`; the semantic and BM25 columns remain visible; the overlap panel shows three pairwise summaries. The hybrid card also shows the RRF score and its semantic/BM25 component ranks.

18. **Test a missing identifier.** Search `SPEC-452` in **Compare all three**. Expected: the hybrid column shows `No exact identifier match for SPEC-452 in the indexed collection.` and no cards; the semantic column still shows its nearest results; the BM25 column is empty. The hybrid response has `identifier.found: false`.

19. **Test mixed and document-ID identifiers.** Search `inspection requirements for SPEC-482`; expected: the hybrid column returns `QIN-001` under the mixed-mode identifier constraint. Search `CAL-002`; expected: hybrid returns the `CAL-002` document itself (document ID match) while BM25 returns no results and semantic returns nearest passages. `CAL-SPEC-17` and lowercase `spec-482` are also recognized exactly.

For a directory collection, start the backend with the directory variables from Section C, then repeat the search and document-browser checks using queries for the configured documents. Expected: the active collection name changes, the synthetic example buttons are hidden, result cards include the relative source path, section breadcrumb and source location, and Markdown documents render safely in the complete-document view. Detailed directory acceptance steps and real-world findings are in [the Phase 10 guide](10-configurable-document-directory.md) and [the Phase 11 guide](11-heading-aware-chunking.md).

Representative screenshots from the verified run:

![Desktop comparison of semantic and BM25 results](screenshots/chapter-08-comparison.png)

![Narrow-screen stacked results](screenshots/chapter-08-mobile.png)

![Compare all three for SPEC-482](screenshots/chapter-09-compare-all.png)

![Missing identifier message with semantic results retained](screenshots/chapter-09-missing-identifier.png)

## E. Recommended test queries

The following table lists the original nine example queries. Results are the top five returned by the recorded Chapter 8 integration run (see [chapter-08-observations.json](../benchmarks/chapter-08-observations.json)); an empty cell means the method returned no results. They are exploratory observations, not relevance measurements, and timings/scores are not guaranteed across machines.

| Search query | Purpose | Expected qualitative behavior | Previously observed results (top five) | Known limitations |
|---|---|---|---|---|
| `equipment giving incorrect readings` | Paraphrase of an operational issue | Semantic should bring in instrument-disposition and calibration procedures; BM25 matches the literal words it contains. | Semantic: CAL-002, CAL-001, CAL-004, MNT-003, RCV-001. BM25: CAL-002, MNT-004, SAF-002. | Semantic similarity is not relevance; BM25 misses synonyms. |
| `how to handle defective incoming material` | Longer paraphrase with process vocabulary | Both methods can surface receiving/inspection material; rankings differ. | Semantic: SUP-004, NCR-004, CAPA-001, SUP-001, NCR-003. BM25: SUP-004, QIN-003, RCV-003, NCR-004, INV-002. | Synthetic corpus and preliminary labels; no no-answer threshold. |
| `vendor sent us bad parts` | Informal language with little exact overlap | Semantic should find rework/inspection procedures; BM25 matches “parts” and related terms. | Semantic: NCR-004, QIN-002, RCV-001, RCV-004, SUP-001. BM25: MNT-004, QIN-002. | Informal wording can still match unrelated maintenance text; only two BM25 hits. |
| `calibration failure` | Direct keyword query | Both methods should rank calibration procedures highly. | Semantic: CAL-002, CAL-001, CAL-004, MNT-003, CAL-003. BM25: CAL-004, CAL-002. | A lexical match is not proof of the best answer; scores are not comparable. |
| `SPEC-482` | Exact identifier in document text | BM25 should exactly match the identifier; semantic may rank the containing document lower. | Semantic: RCV-002, CAL-003, QIN-001, RCV-003, WI-001. BM25: QIN-001. | Identifiers are indexed only when present in document text. |
| `PX-482` | Part identifier | BM25 should match `RCV-002`; semantic should also retrieve receiving content. | Semantic: RCV-002, QIN-001, CAL-003, WI-001, NCR-003. BM25: RCV-002. | Same identifier limitation; semantic scores change across environments. |
| `T-118` | Equipment identifier | BM25 should match the procedure containing the tag; semantic may find it semantically. | Semantic: CAL-004, CAL-003, RCV-002, RCV-001, RCV-003. BM25: CAL-004. | Search is over passages, not structured metadata fields. |
| `CAL-002` | Document ID that is not document text | BM25 should return no match; semantic returns nearest passages; the document remains browsable. | Semantic: CAL-003, RCV-002, CAL-004, RCV-003, RCV-001. BM25: none. | Document IDs and titles are not part of BM25’s indexed text. Semantic does not know the ID as an ID. |
| `how to cook pasta` | Unrelated query | Both methods return nearest/lexical results; no relevance threshold means there is no automatic “no answer.” | Semantic: RCV-003, WI-004, TRN-003, SAF-001, TRN-002. BM25: RCV-003, SAF-004, CAPA-002, CAPA-003, CAPA-004. | Low semantic similarity can still look like a result; do not treat retrieval as an answer or as calibrated confidence. |

The interface now also offers `SPEC-452`, `CAL-SPEC-17`, `G-204` and `inspection requirements for SPEC-482`. The Phase 09 identifier-aware scenarios, hybrid rankings, exact-match checks and measured comparison are in [the Phase 09 guide](09-identifier-aware-hybrid-retrieval.md) and [chapter-09-comparison.json](../benchmarks/chapter-09-comparison.json).

## F. Direct API testing

These commands contact the Rust API directly, independently of Next.js. Start the backend as in Section C. The examples use the default backend port 8080; replace the port if you set `PORT` (for example `18080`).

### Endpoints and representative responses

Health:

```sh
curl -sS http://127.0.0.1:8080/api/health
```

```json
{"bm25_ready":true,"model_ready":true,"semantic_ready":true,"status":"ok"}
```

Information:

```sh
curl -sS http://127.0.0.1:8080/api/info
```

```json
{"bm25_parameters":{"b":0.75,"k1":1.2},"chunking":{"max_tokens":128,"overlap":16,"strategy":"fixed"},"collection_name":"synthetic-manufacturing-v1","dataset_id":"synthetic-manufacturing-v1","dimensions":384,"document_count":48,"index_build_ms":null,"index_format_versions":{"bm25":1,"semantic":1},"index_ready":true,"methods":["semantic","bm25","hybrid"],"model":"sentence-transformers/all-MiniLM-L6-v2","passage_count":48,"revision":"1110a243fdf4706b3f48f1d95db1a4f5529b4d41","source_type":"synthetic","supported_file_types":["json"],"version":"0.1.0"}
```

Document list (the actual response is an array of 48 entries; the first two are shown):

```sh
curl -sS http://127.0.0.1:8080/api/documents
```

```json
[{"id":"CAL-001","relative_path":null,"title":"Out-of-Tolerance Instrument Disposition"},{"id":"CAL-002","relative_path":null,"title":"Calibration Failure Procedure"}]
```

One complete document:

```sh
curl -sS http://127.0.0.1:8080/api/documents/CAL-002
```

```json
{"id":"CAL-002","title":"Calibration Failure Procedure","text":"If a measuring device fails a calibration check, isolate the instrument and document the as-found readings. Arrange adjustment and repeat verification before release."}
```

For a directory-loaded document the response also contains `metadata` with `filename`, normalized relative `relative_path`, `extension`, `size_bytes` and `content_hash`; search results include the relative source path. Absolute filesystem paths are not returned in API responses. The synthetic demonstration documents have no metadata, and their result records omit the optional `relative_path`. The Phase 10 guide contains a directory-mode response example.

Semantic search:

```sh
curl -sS -X POST http://127.0.0.1:8080/api/search/semantic \
  -H 'Content-Type: application/json' \
  -d '{"query":"vendor sent us bad parts","top_k":2}'
```

```json
{
  "query": "vendor sent us bad parts",
  "method": "semantic",
  "top_k": 2,
  "returned_count": 2,
  "score_meaning": "cosine similarity",
  "results": [
    {
      "rank": 1,
      "document_id": "NCR-004",
      "passage_id": "NCR-004:0",
      "title": "Rework Authorization",
      "passage_text": "Obtain approved rework instructions before correcting a defective part. Reinspect against the original acceptance criteria.",
      "score": 0.5114675760269165
    },
    {
      "rank": 2,
      "document_id": "QIN-002",
      "passage_id": "QIN-002:0",
      "title": "Final Visual Inspection",
      "passage_text": "Check finished housings for cracks, sharp edges and surface damage before packing. Segregate suspect parts for quality review.",
      "score": 0.5094122290611267
    }
  ],
  "timings": {
    "query_processing_ms": 11.163185,
    "query_embedding_ms": 59.399848999999996,
    "ranking_ms": 0.054335,
    "total_ms": 70.816164
  }
}
```

BM25 search:

```sh
curl -sS -X POST http://127.0.0.1:8080/api/search/bm25 \
  -H 'Content-Type: application/json' \
  -d '{"query":"vendor sent us bad parts","top_k":2}'
```

```json
{
  "query": "vendor sent us bad parts",
  "method": "bm25",
  "top_k": 2,
  "returned_count": 2,
  "score_meaning": "BM25 relevance score",
  "results": [
    {
      "rank": 1,
      "document_id": "MNT-004",
      "passage_id": "MNT-004:0",
      "title": "Emergency Machine Repair",
      "passage_text": "When a machine stops unexpectedly, notify maintenance and isolate the equipment. Record symptoms and repair parts used.",
      "score": 2.965034164933471
    },
    {
      "rank": 2,
      "document_id": "QIN-002",
      "passage_id": "QIN-002:0",
      "title": "Final Visual Inspection",
      "passage_text": "Check finished housings for cracks, sharp edges and surface damage before packing. Segregate suspect parts for quality review.",
      "score": 2.89501313179231
    }
  ],
  "timings": {
    "query_processing_ms": 0.015285,
    "query_embedding_ms": null,
    "ranking_ms": 0.017900000000000003,
    "total_ms": 0.47945000000000004
  }
}
```

Comparison (`top_k=1` keeps the response short; the full comparison contains both complete search responses):

```sh
curl -sS -X POST http://127.0.0.1:8080/api/search/compare \
  -H 'Content-Type: application/json' \
  -d '{"query":"vendor sent us bad parts","top_k":1}'
```

```json
{
  "query": "vendor sent us bad parts",
  "semantic": {
    "query": "vendor sent us bad parts",
    "method": "semantic",
    "top_k": 1,
    "returned_count": 1,
    "score_meaning": "cosine similarity",
    "results": [
      {
        "rank": 1,
        "document_id": "NCR-004",
        "passage_id": "NCR-004:0",
        "title": "Rework Authorization",
        "passage_text": "Obtain approved rework instructions before correcting a defective part. Reinspect against the original acceptance criteria.",
        "score": 0.5114675760269165
      }
    ],
    "timings": {
      "query_processing_ms": 17.494016000000002,
      "query_embedding_ms": 80.070734,
      "ranking_ms": 0.103911,
      "total_ms": 97.894475
    }
  },
  "bm25": {
    "query": "vendor sent us bad parts",
    "method": "bm25",
    "top_k": 1,
    "returned_count": 1,
    "score_meaning": "BM25 relevance score",
    "results": [
      {
        "rank": 1,
        "document_id": "MNT-004",
        "passage_id": "MNT-004:0",
        "title": "Emergency Machine Repair",
        "passage_text": "When a machine stops unexpectedly, notify maintenance and isolate the equipment. Record symptoms and repair parts used.",
        "score": 2.965034164933471
      }
    ],
    "timings": {
      "query_processing_ms": 0.008131000000000001,
      "query_embedding_ms": null,
      "ranking_ms": 0.013538,
      "total_ms": 0.04056
    }
  },
  "total_ms": 104.248224
}
```

Hybrid search for an exact identifier:

```sh
curl -sS -X POST http://127.0.0.1:8080/api/search/hybrid \
  -H 'Content-Type: application/json' \
  -d '{"query":"SPEC-482","top_k":5}'
```

```json
{
  "query": "SPEC-482",
  "method": "hybrid",
  "top_k": 5,
  "returned_count": 1,
  "score_meaning": "RRF score (k=60, higher is better)",
  "identifier": {
    "mode": "identifier_only",
    "identifiers": ["SPEC-482"],
    "found": true,
    "message": null
  },
  "results": [
    {
      "rank": 1,
      "document_id": "QIN-001",
      "passage_id": "QIN-001:0",
      "title": "Incoming Dimensional Inspection",
      "passage_text": "Measure the diameter of received shafts against drawing SPEC-482 and record results on the inspection sheet.",
      "score": 0.032266458495966696,
      "identifier_match": true,
      "semantic_rank": 3,
      "bm25_rank": 1
    }
  ],
  "timings": {
    "query_processing_ms": 8.15584,
    "query_embedding_ms": 51.050021,
    "ranking_ms": 0.104631,
    "total_ms": 65.20978600000001
  }
}
```

Hybrid search for an absent identifier:

```sh
curl -sS -X POST http://127.0.0.1:8080/api/search/hybrid \
  -H 'Content-Type: application/json' \
  -d '{"query":"SPEC-452","top_k":5}'
```

```json
{
  "query": "SPEC-452",
  "method": "hybrid",
  "top_k": 5,
  "returned_count": 0,
  "score_meaning": "RRF score (k=60, higher is better)",
  "identifier": {
    "mode": "identifier_only",
    "identifiers": ["SPEC-452"],
    "found": false,
    "message": "No exact identifier match for SPEC-452 in the indexed collection."
  },
  "results": [],
  "timings": {
    "query_processing_ms": 10.249496,
    "query_embedding_ms": null,
    "ranking_ms": 0.0,
    "total_ms": 15.512291
  }
}
```

Compare all three (`top_k=1` to keep the example short):

```sh
curl -sS -X POST http://127.0.0.1:8080/api/search/compare-all \
  -H 'Content-Type: application/json' \
  -d '{"query":"SPEC-452","top_k":1}'
```

```json
{
  "query": "SPEC-452",
  "semantic": {
    "query": "SPEC-452",
    "method": "semantic",
    "top_k": 1,
    "returned_count": 1,
    "score_meaning": "cosine similarity",
    "results": [
      {
        "rank": 1,
        "document_id": "CAL-003",
        "passage_id": "CAL-003:0",
        "title": "Gauge G-204 Verification",
        "passage_text": "Verify gauge G-204 with certified reference blocks at the start and end of each shift. Record the results under specification CAL-SPEC-17.",
        "score": 0.4301302134990692
      }
    ],
    "timings": {
      "query_processing_ms": 11.06099,
      "query_embedding_ms": 56.744636,
      "ranking_ms": 0.07467299999999999,
      "total_ms": 67.910133
    }
  },
  "bm25": {
    "query": "SPEC-452",
    "method": "bm25",
    "top_k": 1,
    "returned_count": 0,
    "score_meaning": "BM25 relevance score",
    "results": [],
    "timings": {
      "query_processing_ms": 0.00758,
      "query_embedding_ms": null,
      "ranking_ms": 0.005888,
      "total_ms": 0.045524
    }
  },
  "hybrid": {
    "query": "SPEC-452",
    "method": "hybrid",
    "top_k": 1,
    "returned_count": 0,
    "score_meaning": "RRF score (k=60, higher is better)",
    "identifier": {
      "mode": "identifier_only",
      "identifiers": ["SPEC-452"],
      "found": false,
      "message": "No exact identifier match for SPEC-452 in the indexed collection."
    },
    "results": [],
    "timings": {
      "query_processing_ms": 11.067178,
      "query_embedding_ms": null,
      "ranking_ms": 0.0,
      "total_ms": 14.619747
    }
  },
  "total_ms": 88.044128
}
```

The exact `timings` values differ on every run and depend on the machine. They are not prompts for a benchmark. Scores are raw method-specific values.

### Verifying the backend without the frontend

If these direct requests work, the Rust model, indexes and handlers are working; a browser problem is then in the Next.js proxy, URL configuration or client. If a direct request fails, fix the backend first. To check the same path through the frontend without a browser:

```sh
curl -sS http://127.0.0.1:3000/api/backend/health
```

This should return the same health JSON when Next.js is running with the correct `BACKEND_URL`.

### Invalid requests and status codes

The API uses JSON error bodies of the form `{"error":"..."}`. Most of the following were reproduced with `curl` against the real server; the length checks are covered by the API tests, and the capacity/component rows are defined by the handlers and exercised in-process rather than by a manual `curl` run:

| Request | HTTP status | Response body |
|---|---|---|
| Malformed JSON `{` to a search endpoint | 400 | `{"error":"invalid JSON request"}` |
| Empty or whitespace-only query | 400 | `{"error":"query must not be empty"}` |
| `top_k` equal to 0 or greater than 50 | 400 | `{"error":"top_k must be between 1 and 50"}` |
| Unknown JSON field such as `"extra":1` | 400 | `{"error":"invalid JSON request"}` |
| JSON body larger than 8,192 bytes | 413 | `{"error":"request body exceeds 8192 bytes"}` |
| Query longer than 2,048 UTF-8 bytes | 400 | `{"error":"query exceeds 2048 UTF-8 bytes"}` |
| Semantic query longer than 256 model tokens | 400 | `{"error":"semantic query exceeds 256 tokens"}` |
| BM25 query with no searchable terms, e.g. `!!!` | 400 | `{"error":"query has no searchable terms"}` |
| Hybrid query with no searchable terms, e.g. `!!!` | 400 | `{"error":"query has no searchable terms"}` |
| Unknown document ID | 404 | `{"error":"document not found"}` |
| Unknown endpoint | 404 | `{"error":"endpoint not found"}` |
| Wrong method, e.g. POST `/api/health` | 405 | `{"error":"method not allowed"}` |
| Semantic capacity exhausted | 503 | `{"error":"semantic inference capacity is full"}` |
| A search component unavailable | 503 | `{"error":"search component unavailable"}` |

An identifier that is not in the collection is not an HTTP error. `POST /api/search/hybrid` returns 200 with `returned_count: 0`, `identifier.found: false` and an explicit `identifier.message`. `POST /api/search/compare-all` returns the same hybrid object alongside the semantic and BM25 responses.

Examples:

```sh
curl -sS -o /dev/null -w '%{http_code}\n' \
  -X POST http://127.0.0.1:8080/api/search/bm25 \
  -H 'Content-Type: application/json' -d '{'

curl -sS -o /dev/null -w '%{http_code}\n' \
  -X POST http://127.0.0.1:8080/api/search/bm25 \
  -H 'Content-Type: application/json' -d '{"query":"  ","top_k":5}'

curl -sS -o /dev/null -w '%{http_code}\n' \
  -X POST http://127.0.0.1:8080/api/search/bm25 \
  -H 'Content-Type: application/json' -d '{"query":"ok","top_k":0}'

curl -sS -o /dev/null -w '%{http_code}\n' \
  http://127.0.0.1:8080/api/documents/not-found
```

The oversized-body and long-query cases are easiest to reproduce with a generated body; for example:

```sh
python3 - <<'PY' > /tmp/semanticbench-big-body.json
import json
print(json.dumps({"query": "x" * 9000, "top_k": 5}))
PY
curl -sS -o /dev/null -w '%{http_code}\n' \
  -X POST http://127.0.0.1:8080/api/search/bm25 \
  -H 'Content-Type: application/json' --data-binary @/tmp/semanticbench-big-body.json
```

Expected status 413. The API limits are described in [Chapter 7](../tutorial/07-axum-rest-api.md).

## G. Automated backend testing

Run these from the repository root. Most API tests construct the Axum router in-process; the startup tests spawn the compiled binary and make real HTTP requests. The resources needed are noted for each target. The default demonstration startup test needs the cached model and both generated synthetic indexes.

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
```

### Python reference tests

Requires the optional Python environment from Section B and the cached model. Does not need generated indexes or a running server.

```sh
OMP_NUM_THREADS=1 reference-python/.venv/bin/python -m unittest discover -s reference-python -v
```

Observed: **4 tests passed**. The test intentionally tokenizes a 902-token input without truncation and may print a tokenizer warning; that is expected.

### Rust embedding tests

Requires the cached model. Does not need indexes or a server.

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test embeddings
```

Observed: 1 test passed.

### Numerical parity tests

Requires the cached model and the committed Python fixture. Does not need indexes or a server.

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test parity
```

Observed: 2 tests passed.

### Semantic search tests

Requires the cached model; the tests create temporary corpora and indexes. Does not need the repository indexes or a server.

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test search
```

Observed: 3 tests passed, including long unbroken-text segmentation without truncation.

### Chunking tests

Requires the cached model for tokenization. Builds temporary document collections and semantic/BM25/hybrid indexes in memory; it does not need the repository indexes or a server.

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test chunking
```

Observed: 7 tests passed. Coverage includes nested headings, heading hierarchy, oversized sections and long paragraphs, lists/tables/fenced code, plain-text fallback, Unicode, exact identifiers, token limits, deterministic overlap without cross-section leakage, stable passage IDs, source locations, invalid configuration, semantic/BM25 alignment and hybrid compatibility. The Phase 13 test adds disabled-tail equivalence, tail rebalancing, exact source preservation, section-boundary preservation, naturally short sections and source line-range checks.

### Chunking dataset integrity test

Does not require the model, generated indexes or a server.

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test chunking_dataset
```

Observed: 1 test passed. It loads `datasets/chunking/queries.json` and the fictional documentation tree, then verifies query IDs, category coverage, document references, heading-path labels and identifier expectations.

### BM25 tests

Does not require the model, generated indexes or a server. This was verified with an empty temporary `HF_HOME`:

```sh
HF_HOME=/tmp/semanticbench-empty-hf HF_HUB_OFFLINE=1 \
  cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test bm25
```

Observed: 5 tests passed, including BM25 building from passages with an unsearchable segment. (Create the empty directory or use any empty path.)

### Directory loader tests

Does not require the model, generated indexes or a server. Creates temporary directories and checks recursive discovery, file types, duplicate filenames, stable identifiers, metadata, exclusions, hidden paths, empty files, invalid UTF-8, unreadable files and symbolic links.

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test directory
```

Observed: 5 tests passed.

### Directory API tests

Requires the cached model. Builds a temporary directory collection and its semantic/BM25/hybrid indexes in memory; it does not need the repository indexes or a server.

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test directory_api
```

Observed: 3 tests passed. They cover semantic, BM25, hybrid, missing identifiers, collection isolation, source-document retrieval, unsearchable segments, chunking information, heading metadata, and the configured tail/context information and enriched passage metadata.

### Fingerprint tests

Does not require the model, generated indexes or a server. Creates temporary source trees and checks deterministic source fingerprints, traversal-order and root-path independence, changed documents, renames, deletions, exclusions, unsupported-file changes, normalized inclusion rules and compatibility identity separation for model, tokenizer, chunking, BM25 and format versions.

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test fingerprint
```

Observed: 4 tests passed.

### Persistence lifecycle tests

Requires the cached model but not the generated synthetic indexes or a server. It builds temporary directory collections and caches, then checks compatible reuse, cache-only refusal, missing caches, explicit rebuilds, stale source detection, corrupt and truncated files, missing current pointers, abandoned temporary directories, stale and active build locks, preservation of the last valid index, inspection and removal, cache-key separation, and semantic/BM25/hybrid/provenance parity between fresh and loaded indexes.

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test persistence
```

Observed: 11 tests passed.

### Chunking parity test

Requires the cached model and the public `datasets/chunking/docs` collection; it does not need generated indexes or a server. It compares optimized chunk output with the committed Phase 11 snapshot for all five configurations, including text, byte offsets, token counts, section headings, heading paths, line ranges and strategies.

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test chunking_parity
```

Observed: 1 test passed.

### Contextual enrichment tests

Requires the cached model but not generated synthetic indexes or a server. It builds temporary document collections and caches, then checks that disabled tail balancing matches the Phase 11 chunker, short tails are rebalanced within their section, naturally short sections remain single passages, source content and line ranges are preserved, semantic/BM25/combined metadata are distinct, the token budget is enforced, exact identifiers remain source-grounded, context-only identifier matches are visible to semantic/BM25 but not to exact hybrid, and changed tail or context settings reject the baseline cache. It also checks fresh-build/cache-load parity.

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test contextual_enrichment
```

Observed: 4 tests passed.

### Incremental indexing tests

Requires the cached model but not generated synthetic indexes or a server. It
builds temporary directory collections and schema-3 caches, compares incremental
results with an independent complete rebuild, checks no-change load, add/modify/
delete/rename classification, duplicate-content conservative handling, same-size/
same-timestamp content changes, incompatible configuration and corrupt-cache
fallback, source mutation rejection and pointer preservation, legacy schema-2
loading without incremental reuse, Phase 13 tail/context equivalence and context
invalidation, changed-title rename embedding invalidation, and API separation of
current state from last operation.

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test incremental
```

Observed: 12 tests passed.

### Startup acceptance tests

Requires the cached model and both generated synthetic indexes. Spawns the compiled backend, verifies the default demonstration startup with document variables removed, and checks that directory mode without a root or with a missing root fails explicitly rather than falling back.

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test startup
```

Observed: 3 tests passed.

### Hybrid retrieval tests

Does not require the model, generated indexes or a server. It checks identifier extraction, query modes and the identifier map over a small synthetic passage list:

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test hybrid
```

Observed: 5 tests passed. The real `/api/search/hybrid` and `/api/search/compare-all` endpoints, including the missing-identifier path, are covered by `--test api`.

### HTTP API tests

Requires the cached model and both indexes. Does not require a running backend; it uses the router directly.

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test api
```

Observed: 4 tests passed, including startup rejection of missing/incompatible indexes, hybrid identifier and compare-all contracts, and a concurrency-capacity check.

### Complete Rust test suite

Requires the cached model, the fixture and both indexes. No server is required.

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline
```

Observed: **85 tests passed** (14 library: 8 source/config + 6 context; 4 API; 5 BM25; 7 chunking; 1 chunking dataset; 1 chunking parity; 4 contextual enrichment; 5 directory loader; 3 directory API; 1 embeddings; 4 fingerprint; 5 hybrid; 12 incremental; 2 parity; 11 persistence; 3 search; 3 startup). Tests do not skip missing model or index files; they fail instead.

### Formatting and lint checks

Formatting needs the `rustfmt` component; Clippy needs the `clippy` component and cached Cargo dependencies. Neither needs the model, indexes or a server.

```sh
cargo fmt --manifest-path backend/Cargo.toml --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings
```

Observed: both exited 0. `cargo fmt --check` printed no formatting differences; Clippy reported no warnings. The verified Clippy command used the developer profile; it does not require `--release`.

### Hybrid benchmark comparison

Requires the cached model and both indexes; no server is required.

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example benchmark_hybrid
```

The command evaluates semantic, BM25 and hybrid retrieval over `datasets/manufacturing/chapter-09-queries.json` and writes `benchmarks/chapter-09-comparison.json`. It runs 10 iterations per query after a warm-up and records recall, MRR, identifier checks and latency. See [the Phase 09 guide](09-identifier-aware-hybrid-retrieval.md) for the measured results and methodology.

### Chunking evaluation

Requires the cached model but not the generated synthetic indexes or a server:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_chunking
```

The command validates the labels in `datasets/chunking/queries.json`, builds in-memory semantic/BM25/hybrid indexes for each of the five chunking configurations, and writes `benchmarks/chapter-11-chunking.json`. It records document-level and passage-level recall/MRR, identifier behavior, duplicate documents in the top five, passage counts and sizes, index build time, estimated index payload and repeated warm latency. See [the Phase 11 guide](11-heading-aware-chunking.md) for the design, results and recommended heading-aware 128/0 configuration.

### Chunking performance profiling

Requires the cached model and the public `datasets/chunking/docs` collection; it does not need generated indexes or a server. Run from the repository root so the default relative source path resolves:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example profile_chunking > /tmp/chapter-12-profile.json
```

The output is JSON for fixed 128/0 and heading 128/0. Each configuration records source and model loading, chunking wall time and tokenizer counters, passage count and total passage tokens, embedding time, semantic/BM25/hybrid construction, total estimated process work and peak RSS. The command does not modify the source. For chunking-only measurement with a read-only tree, use a placeholder root and the documented private dataset name:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example profile_chunking -- --root /path/to/private/docs \
  --dataset private-docs --chunk-only
```

The output contains no source path. `--chunk-only` omits embedding and index construction. For aggregate digest parity, the `chunking_hashes` example accepts the same `--root`, `--dataset`, `--strategy`, `--tokens` and `--overlap` options. Both examples need the model; neither needs a running backend. See [the Phase 12 guide](12-persistent-directory-indexes-and-performance.md) for the measured results and source-digest comparison.

### Persistence demonstration

Requires the cached model and public `datasets/chunking/docs`; it does not require private development collection or a running server. Build the server-independent example with the release profile:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example persistence_demo
```

The parent copies the public documents into a temporary workspace, builds and persists an index, starts a fresh child process that loads it with `cache-only` and compares four semantic/BM25/hybrid queries, modifies one copied source document, then starts a second fresh child that detects the stale source identity, refuses to rebuild in `cache-only` mode and rebuilds with `auto`. The workspace remains for inspection. Observed: the warm child matched rankings, scores within tolerance, passage provenance and identifier outcomes; the stale child reported source fingerprint and source byte changes. See [the Phase 12 guide](12-persistent-directory-indexes-and-performance.md) for the complete flow and code.

### Persistence benchmark

Build the server binary first because the harness starts it as a child process. The harness does not need private development collection or a pre-existing backend server:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo build --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_persistence -- --output /tmp/chapter-12-public.json
```

The harness measures repeated cold and warm process readiness, stale and corrupt startup behavior, library stage timings, memory, disk footprint and current heading/fixed chunking. It records the Git state and environment. The committed evidence is `benchmarks/chapter-12-persistence.json`; see [the Phase 12 guide](12-persistent-directory-indexes-and-performance.md) for the methodology and results and [the retrospective Paper 03](whitepapers/03-index-persistence-and-performance.md) for the research analysis.

### Contextual enrichment benchmark

Requires the cached model and the two public collections; it does not require
private development collection or a running server:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_contextual_enrichment -- \
  --output /tmp/chapter-13-contextual-enrichment.json
```

The harness validates both public query sets before indexing, builds and
reloads isolated schema-2 persistent indexes for A–F and the secondary
current-heading/full/title policies, verifies cache and query parity, and
records passage length, context overhead, retrieval/procedural/identifier
metrics, duplicates, costs and query-level results. It also performs the known
Phase 11 baseline comparison (including the disclosed 47-byte SHA-fingerprint
representation difference in `semantic_index_json_bytes`). The optional
sanitized private section uses
`--private-acceptance benchmarks/chapter-13-raw/private-acceptance.json`; it
does not read a private collection directly. The committed evidence is
`benchmarks/chapter-13-contextual-enrichment.json`; see
[the Phase 13 guide](13-contextual-passage-enrichment.md) for results and
limitations.

### What needs what

| Test command | Model cache | Generated indexes | Running server | Python environment |
|---|---|---|---|---|
| `unittest` reference tests | Yes | No | No | Yes |
| `--test embeddings` | Yes | No | No | No |
| `--test parity` | Yes | No | No | No |
| `--test search` | Yes | No (uses temp indexes) | No | No |
| `--test bm25` | No | No | No | No |
| `--test chunking` | Yes | No (uses temp indexes) | No | No |
| `--test chunking_dataset` | No | No | No | No |
| `--test chunking_parity` | Yes | No (public docs) | No | No |
| `--test contextual_enrichment` | Yes | No (temporary caches) | No | No |
| `--test incremental` | Yes | No (temporary caches) | No | No |
| `--test directory` | No | No | No | No |
| `--test directory_api` | Yes | No | No (in-process router) | No |
| `--test fingerprint` | No | No | No | No |
| `--test hybrid` | No | No | No | No |
| `--test persistence` | Yes | No (temporary caches) | No | No |
| `--test api` | Yes | Yes | No (in-process router) | No |
| `--test startup` | Yes | Yes (demo acceptance) | No (spawns the binary) | No |
| `benchmark_hybrid` example | Yes | Yes | No | No |
| `evaluate_chunking` example | Yes | No (builds a small labeled collection in memory) | No | No |
| `evaluate_incremental_indexing` example | Yes | No (temporary caches and generated 100-document source) | No | No |
| `profile_chunking` example | Yes | No (public docs or supplied root) | No | No |
| `chunking_hashes` example | Yes | No (public docs or supplied root) | No | No |
| `persistence_demo` example | Yes | No (uses public docs and temporary cache) | No | No |
| `evaluate_persistence` example | Yes | No (spawns its own directory-mode servers) | No (spawns the binary) | No |
| `evaluate_contextual_enrichment` example | Yes | No (temporary persistent caches) | No | No |
| Full `cargo test` | Yes | Yes | No (startup tests spawn the binary) | No |
| `cargo fmt` / `cargo clippy` | No | No | No | No |

## H. Automated frontend testing

Run these from `frontend/semanticbench-ui`. Use a browser executable at `/usr/bin/google-chrome` or set `CHROME_PATH`.

| Command | Purpose | Requires a running server? |
|---|---|---|
| `npm run typecheck` | TypeScript `tsc --noEmit` over the app, components, client and tests. | No |
| `npm run lint` | ESLint over the frontend. | No |
| `npm run build` | Optimized Next.js production build, including type checking and route analysis. Stop `next dev` first because both use `.next/`. | No |
| `npm run test:fixtures` | Playwright unit checks and fixture-based browser tests (`tests/unit.spec.ts`, `tests/fixture.spec.ts`). Mocks `/api/backend/**` in the browser, so the Rust backend is not needed. | **Yes — Next.js at `TEST_BASE_URL`** (default `http://127.0.0.1:13000`) |
| `npm run test:integration` | Two Playwright browser tests (`tests/integrated.spec.ts`) against the real Rust backend. | **Yes — Next.js and Rust backend at the integration ports** |

The commands:

```sh
npm run typecheck
npm run lint
npm run build
```

Observed: typecheck and lint printed no errors; the build printed `✓ Compiled successfully` and the route table. (`npm` itself prints a one-line notice for each script on stderr.)

Fixture and unit tests:

```sh
# With a Next.js server running at TEST_BASE_URL (default http://127.0.0.1:13000)
npm run test:fixtures
```

The browser tests navigate to `/`, intercept requests to `/api/backend/**`, and check fields, ranking cards, method selection, top-K, stale-response handling, the document browser, information panel, empty comparisons, identifier indicators, compare-all columns, directory collection behavior, the distinction between original source, source headings and retrieval context, and error messages. The two `unit.spec.ts` tests check overlap and the typed client; they do not need a server, but the command runs them together with the server-backed fixture tests. Observed: **12 tests passed** (10 fixture + 2 unit) against the production server.

The Next.js development server must allow the browser origin. `next.config.ts` sets `allowedDevOrigins: ["127.0.0.1"]`; without it, Next.js 16's development server can block its own `/_next/hmr` resource when the browser uses `127.0.0.1` instead of `localhost`, so the page never hydrates. This was found and corrected during verification. If you use another hostname for the dev server, add that host to `allowedDevOrigins` and restart it.

Actual backend integration:

```sh
# Backend must be on 18080; Next.js must be on TEST_BASE_URL with BACKEND_URL=http://127.0.0.1:18080.
# Defaults: TEST_BASE_URL=http://127.0.0.1:13000, CHROME_PATH=/usr/bin/google-chrome.
npm run test:integration
```

The first integrated test performs the nine original example searches against the real API, compares displayed result counts/IDs/scores with the API responses, opens a complete source document, checks the direct backend document request, captures screenshots into `docs/screenshots/` and writes observations to `benchmarks/chapter-08-observations.json`. The second integrated test exercises `SPEC-482` and `SPEC-452` through **Compare all three**, verifies that the semantic results remain visible when hybrid rejects an identifier, and exercises hybrid-only `CAL-SPEC-17`; it captures the two Phase 09 screenshots. Neither test silently skips a missing backend. Observed: **2 tests passed**.

**Server requirements for the integrated test are strict:** Rust on `127.0.0.1:18080` (the test contains a direct request to `http://127.0.0.1:18080/api/documents/QIN-001`), Next.js on `127.0.0.1:13000` by default with `BACKEND_URL=http://127.0.0.1:18080`, and Chrome at `CHROME_PATH`. The frontend server can be either development or production; both were verified. `TEST_BASE_URL` only changes where the browser goes; it does not change the hardcoded direct backend URL. The full sequence is in Section I.

Playwright artifacts under `test-results/` and `playwright-report/` are ignored by Git. The integrated tests intentionally update the tracked screenshots and observations files.

## I. Complete integration testing procedure

This sequence resolves the 8080/3000 versus 18080/13000 distinction. Use three terminals, all starting from the repository checkout. Keep the first two running while the third executes.

### Environment variables used

| Terminal | Variable | Value | Notes |
|---|---|---|---|
| 1 — backend | `HF_HOME` | `$PWD/reference-python/.cache/huggingface` | Must contain the downloaded model; see Section B. |
| 1 — backend | `HF_HUB_OFFLINE` | `1` | Prohibits model downloads. |
| 1 — backend | `PORT` | `18080` | Required by the integration test. |
| 2 — Next.js | `BACKEND_URL` | `http://127.0.0.1:18080` | Server-side proxy target. |
| 2 — Next.js | `PORT` | `13000` | Test fixture port. |
| 3 — Playwright | `TEST_BASE_URL` | `http://127.0.0.1:13000` | Browser origin; defaults to this value. |
| 3 — Playwright | `CHROME_PATH` | `/usr/bin/google-chrome` | Or the path to your Chrome/Chromium. |

`HF_HOME` and `HF_HUB_OFFLINE` are read by the Rust backend, not by Next.js or Playwright. `BACKEND_URL` is read by the Next.js server, not by Playwright. `PORT` is read by the Rust backend and the Next.js CLI, not by Playwright. `TEST_BASE_URL` and `CHROME_PATH` are read by `playwright.config.ts`. The test itself does not read `BACKEND_URL`; it uses the hardcoded `http://127.0.0.1:18080` for its direct document request.

### Terminal 1 — start the Rust backend on the integration port

Starting directory: repository root.

```sh
cd /path/to/SemanticBench-RS
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
PORT=18080 cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

Expected startup line (timings vary):

```text
startup: model 120.30 ms; indexes 225.17 ms; total 345.73 ms; listening 127.0.0.1:18080
chunking: fixed; max tokens: 128; overlap: 16
```

Verify from another terminal:

```sh
curl -sS http://127.0.0.1:18080/api/health
```

Expected: `{"bm25_ready":true,"model_ready":true,"semantic_ready":true,"status":"ok"}`.

### Terminal 2 — start Next.js on the integration port

Starting directory: `frontend/semanticbench-ui` (or use the `cd` below). Choose development mode:

```sh
cd /path/to/SemanticBench-RS/frontend/semanticbench-ui
BACKEND_URL=http://127.0.0.1:18080 PORT=13000 npm run dev
```

Expected: `Local: http://localhost:13000` and `✓ Ready`. Verify the proxy from another terminal:

```sh
curl -sS http://127.0.0.1:13000/api/backend/health
```

Expected: the same health JSON.

For an optimized production server instead, stop the dev server, then:

```sh
npm run build
BACKEND_URL=http://127.0.0.1:18080 PORT=13000 npm run start
```

Both variants were verified with the integration test.

### Terminal 3 — execute the Playwright integration test

Starting directory: `frontend/semanticbench-ui`.

```sh
cd /path/to/SemanticBench-RS/frontend/semanticbench-ui
TEST_BASE_URL=http://127.0.0.1:13000 CHROME_PATH=/usr/bin/google-chrome npm run test:integration
```

Expected:

```text
Running 2 tests using 1 worker
  ✓  1 tests/integrated.spec.ts:4:1 › real backend comparison, examples, documents and mobile
  ✓  2 tests/integrated.spec.ts:135:1 › hybrid identifier constraints through compare-all and hybrid-only
  2 passed
```

The tests require all three pieces to be ready; they fail rather than skipping if the backend or the pages are unavailable. If a test fails, use Section J and check both health URLs above.

### Changing ports safely

- **Normal application:** change the backend with `PORT=<port>` and set the frontend's `BACKEND_URL=http://127.0.0.1:<port>` to match; change the frontend with `PORT=<frontend-port>` and open/use that URL. Restart both processes after changing variables.
- **Frontend in integration tests:** change `PORT=13000` in Terminal 2 and `TEST_BASE_URL=http://127.0.0.1:<new-port>` in Terminal 3. This is fully supported by the environment variables.
- **Backend in integration tests:** the repository's `tests/integrated.spec.ts` hardcodes `http://127.0.0.1:18080/api/documents/QIN-001`. There is no environment variable for that direct request. Changing the backend port for the integration test requires editing that test file; for the documented sequence, keep the backend on 18080. This is a remaining test limitation, not a normal-operation limitation.
- **Normal ports versus integration ports:** they are independent. You can run the normal app on 8080/3000 and the integration servers on 18080/13000 at the same time, provided the four ports are free.
- **Hostname in the development server:** use `http://127.0.0.1:<port>` or `http://localhost:<port>`. The config allows `127.0.0.1`; `localhost` is allowed by Next.js by default. Another hostname for `next dev` needs `allowedDevOrigins` in `next.config.ts` and a restart.

## J. Troubleshooting

Check server readiness first:

```sh
curl -sS http://127.0.0.1:8080/api/health
curl -sS http://127.0.0.1:3000/api/backend/health
curl -sS -o /dev/null -w '%{http_code}\n' http://127.0.0.1:3000/
```

Use the configured ports if they are not the defaults. Check occupied ports with:

```sh
ss -ltnp | grep -E ':(8080|3000|18080|13000)\b'
lsof -iTCP:8080 -sTCP:LISTEN -n -P
# or, where installed:
fuser -n tcp 8080
```

`ss` may omit the process name for processes owned by other users; `lsof` provides the process/PID when permissions allow.

### Index already exists

`build` refuses to overwrite. Expected error:

```text
Error: Custom { kind: AlreadyExists, error: "index exists; use rebuild" }
```

Use the existing files for a normal run, or deliberately replace them:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example semantic_search -- rebuild
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example bm25_search -- rebuild
```

Restart the backend after a rebuild so it loads the new files.

### Index missing

Startup cannot load the state and fails with an OS `NotFound`/missing-file error for `backend/indexes/...`. Build both indexes with the commands in Section B. Check that you are running from the repository checkout where `backend/indexes/` exists and that `SEMANTIC_INDEX_PATH`/`BM25_INDEX_PATH` do not point elsewhere.

### Stale index

If the corpus, model revision, chunking settings or index format changed, the backend rejects the old index at startup, typically with `stale or incompatible index; rebuild it` (or a malformed-index error). The corpus fingerprint is computed from the exact bytes of `datasets/manufacturing/documents.json`. Rebuild both indexes after changing the documents, then restart the backend. Do not edit the JSON indexes by hand.

### Directory source configuration

Directory-mode failures occur before the server binds and are reported as startup errors; they do not fall back to the synthetic collection. Check:

- `DOCUMENT_SOURCE` is `synthetic` or `directory` (case-insensitive).
- `DOCUMENT_ROOT` is set, exists, and is a directory. A relative value resolves against the backend process working directory, so verify `pwd` or use an absolute path.
- The root contains at least one non-empty `.md` or `.txt` file with searchable UTF-8 text. Empty or unsearchable files are skipped with warnings; an entirely empty collection fails with `no indexable documents`.
- The process can read the files. Unreadable files and invalid UTF-8 produce explicit errors naming the source path.
- Hidden paths and symbolic links are intentionally ignored. Use `DOCUMENT_EXCLUDE` only for additional path/component patterns.
- `DOCUMENT_CHUNK_STRATEGY` is `fixed` or `heading`; `DOCUMENT_CHUNK_TOKENS` is between 1 and 254; and `DOCUMENT_CHUNK_OVERLAP` is smaller than the token budget. A 256-token budget fails because the model input window includes two special tokens. Invalid values are reported as `DOCUMENT_CHUNK_...` configuration errors.
- `DOCUMENT_TAIL_BALANCING` is a boolean form; it requires the `heading` strategy, and `DOCUMENT_MINIMUM_TAIL_TOKENS` must be between 1 and `DOCUMENT_CHUNK_TOKENS` when enabled. Tail balancing does not merge sections; a naturally short section is left alone.
- `DOCUMENT_SEMANTIC_CONTEXT` and `DOCUMENT_BM25_CONTEXT` are `none`, `current-heading`, `heading-hierarchy` or `title-and-heading-hierarchy`; their budgets are between 1 and 254. An empty or unknown value is a configuration error. A context that is too large for the prefix or model budget is omitted or shortened and recorded; the source passage itself is never truncated.

Directory mode ignores `DATASET_PATH`, `SEMANTIC_INDEX_PATH` and `BM25_INDEX_PATH`, so missing synthetic indexes do not prevent a directory startup. Conversely, directory variables, including `DOCUMENT_CHUNK_STRATEGY`, `DOCUMENT_CHUNK_TOKENS` and `DOCUMENT_CHUNK_OVERLAP`, are ignored in synthetic mode. For large collections, wait for the discovery and indexing lines and the final `startup:` line before checking `/api/health`; the port is not opened before indexing completes. Set `DOCUMENT_SOURCE=synthetic` or unset the directory variables and restart to return to the demonstration collection. The full discovery, exclusion and metadata rules are in [Phase 10](10-configurable-document-directory.md); chunking rules and measured trade-offs are in [Phase 11](11-heading-aware-chunking.md).

### Directory index cache

Directory cache failures also occur before the server binds. Check the exact error, the directory source settings and `DIRECTORY_INDEX_DIR`/`DIRECTORY_INDEX_MODE`:

- `cache-only` with no compatible cache reports `no compatible persisted directory index was found ... cache-only startup refuses to build`. Start once with `auto` or `rebuild`, or point `DIRECTORY_INDEX_DIR` at the intended cache.
- A source change produces a new source fingerprint and index ID. `auto` builds a new generation and reports `stale`; the old entry remains available to `index inspect`. `cache-only` refuses and leaves the source untouched.
- A truncated or corrupt file, missing manifest, missing pointer or wrong format version is reported as an invalid cache. `auto` rebuilds; `cache-only` fails. Use `index inspect` to see validation and compatibility, then `index remove <INDEX_ID>` to delete a selected disposable cache entry. Do not edit cache files by hand.
- A read-only cache directory or a live `.build.lock` prevents publication. The previous valid generation remains active. Wait for a concurrent build, or inspect ownership/permissions. The lock records the process ID; a dead lock is reclaimed and an old lock is treated as stale after six hours.
- `index rebuild` ignores a compatible cache and requires `DOCUMENT_SOURCE=directory`. `index remove` refuses a live lock.
- The cache contains source text and embeddings. Keep it out of version control and protect it with appropriate filesystem permissions. The default `<backend>/indexes/directory` is ignored by Git.
- A running process does not watch source files or `current.json`. Restart it, or run `index rebuild`, to use a new generation. There is no automatic cache eviction across dataset IDs; remove unused entries explicitly.
- A failed replacement never destroys the last valid current pointer. On Windows, replacing a pointer can require removing the old file before the rename; an interrupted replacement can leave no pointer and cause an `auto` rebuild.

The format, identity, validation and publication protocol are described in [Phase 12](12-persistent-directory-indexes-and-performance.md).

### Hugging Face model cache missing

With `HF_HUB_OFFLINE=1`, a missing file produces an error such as:

```text
Error: Custom { kind: NotFound, error: "missing cached model file: config.json" }
```

Check that `HF_HOME` is the same in the terminal that downloaded the model and the terminal starting the backend, and inspect:

```sh
ls -l "$HF_HOME/hub/models--sentence-transformers--all-MiniLM-L6-v2/snapshots/1110a243fdf4706b3f48f1d95db1a4f5529b4d41/"
```

Then download while online:

```sh
unset HF_HUB_OFFLINE
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example simple
```

### Offline model loading failure

Offline mode cannot download. Verify the snapshot directory named with revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41` contains `config.json`, `tokenizer.json` and `model.safetensors`. If not, run the download command without `HF_HUB_OFFLINE=1`. Do not substitute a different model or revision; the backend validates them.

### Cargo dependency cache missing

With `--offline`, Cargo fails if crates were never fetched. Run once with network access (or allow network):

```sh
cargo fetch --manifest-path backend/Cargo.toml --locked
cargo build --release --manifest-path backend/Cargo.toml --locked --offline
```

### Port already in use

A Rust bind conflict appears as:

```text
Error: Os { code: 98, kind: AddrInUse, message: "Address already in use" }
```

This occurred during an earlier verification of the project when an unrelated local service held 8080. For the normal app, choose a free backend port and tell Next.js:

```sh
PORT=18080 cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

```sh
BACKEND_URL=http://127.0.0.1:18080 PORT=3000 npm run dev
```

For the integration test, port 18080 is required by the test's hardcoded direct request; stop the unrelated listener on 18080 or edit the test if you need another port. If 3000 or 13000 is occupied, choose another frontend port and set `TEST_BASE_URL` for Playwright. Check occupancy with the diagnostic commands at the start of this section.

### Backend connection unavailable

The browser status says **Backend unavailable** and a search alert says **Backend connection unavailable**. The Next.js proxy returns HTTP 503 when it cannot reach the Rust API. Confirm the backend is running and healthy using `curl` on its port; confirm `BACKEND_URL` in the Next.js process matches that port. Restart Next.js after changing `BACKEND_URL`, and reload the page because health is not polled. Also check for a local frontend `.env` or `.env.local` file (both are gitignored). Each line must be a `KEY=value` assignment. A line containing a shell command, such as `BACKEND_URL=... PORT=3000 npm run dev`, is not valid in either file; it becomes an invalid backend address while the backend itself remains healthy. The application needs no environment file when the backend is on 8080; if you use `.env.local`, set only `BACKEND_URL=http://127.0.0.1:8080` (or the actual backend port) and restart Next.js.

### Incorrect backend URL

`BACKEND_URL` is the base URL like `http://127.0.0.1:8080`, without `/api` or a route suffix. The proxy adds `/api/...`. If the value includes `/api`, requests become `/api/api/...` and fail. Set the variable in the terminal that starts Next.js, not in the browser. Use the proxy health check to verify.

### Incorrect Playwright test URL

The Playwright default is `http://127.0.0.1:13000`. If Next.js is on 3000 (or another port), set `TEST_BASE_URL` to that origin for both fixture and integration tests. The integration test also requires the Rust backend on 18080 and the frontend's `BACKEND_URL` to point there. A live server at a different port produces connection-refused or timeout failures, not a skipped test. If using a non-default hostname with `next dev`, update `allowedDevOrigins` in `next.config.ts` and restart.

### Browser executable not found

Playwright launches `CHROME_PATH` or `/usr/bin/google-chrome`. If the executable is missing, the test fails at browser launch. Install Google Chrome or Chromium, verify with `google-chrome --version` (or the equivalent), and set:

```sh
CHROME_PATH=/path/to/chrome npm run test:fixtures
```

### npm dependency installation failure

Check `node -v` and `npm -v`; Next.js 16.5.1 requires Node.js `>=20.9.0`. From `frontend/semanticbench-ui`, use `npm ci` with `package-lock.json` present. Network failures during the first install can be retried. Peer warnings about ESLint 10 are observed on this lockfile and do not prevent installation; if the command exits nonzero, read the actual error. If `node_modules/` is in a broken state, remove it and rerun `npm ci` (it is generated and ignored by Git).

### Frontend build failure

Run `npm run typecheck` first to see TypeScript errors. Stop a running `next dev` before `npm run build`; both use `.next/`. If the build failed after an interrupted build, stop the dev server, remove the generated `frontend/semanticbench-ui/.next/` directory, and rerun `npm run build`. Check `next.config.ts` and the frontend environment variables; build does not need `BACKEND_URL` because the proxy reads it when the server starts, but the runtime server does.

### Integration test timeout

The Playwright config sets a 30-second per-test timeout; the integrated test extends its own timeout to 60 seconds. A timeout usually means a server is not ready, the wrong port or URL is being used, or Chrome could not launch. Check both health endpoints (`http://127.0.0.1:18080/api/health` and `http://127.0.0.1:13000/api/backend/health`), confirm `TEST_BASE_URL` and `CHROME_PATH`, and rerun in the foreground to see the browser error. The first dev-mode page compile can be slower than later requests; wait for the `Ready` line before running the test.

## K. Stopping and restarting

### Stop both servers

Press `Ctrl-C` in the Rust terminal and in the frontend terminal. The Rust server uses a graceful-shutdown handler for `Ctrl-C`; Next.js stops on the same signal. Confirm ports are free:

```sh
ss -ltnp | grep -E ':(8080|3000|18080|13000)\b'
```

Do not stop unrelated local services that happen to use one of these ports.

### Restart without rebuilding indexes

Start the same backend and frontend commands again. The backend reads the pinned model and validates the existing indexes; it does not rebuild them. If both indexes exist and the corpus is unchanged, this is the normal restart path.

### Rebuild indexes after changing documents

After editing `datasets/manufacturing/documents.json`, run both rebuild commands, then restart the backend:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example semantic_search -- rebuild
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example bm25_search -- rebuild
```

A rebuild while the backend is running does not update its already-loaded state. Restart the backend after rebuilding.

### Restart after changing backend configuration

The backend reads `PORT`, `LISTEN_ADDRESS`, `SEMANTIC_CONCURRENCY`, `DOCUMENT_SOURCE`, `DOCUMENT_ROOT`, `DATASET_NAME`, `DOCUMENT_EXCLUDE`, `DOCUMENT_CHUNK_STRATEGY`, `DOCUMENT_CHUNK_TOKENS`, `DOCUMENT_CHUNK_OVERLAP`, `DOCUMENT_TAIL_BALANCING`, `DOCUMENT_MINIMUM_TAIL_TOKENS`, `DOCUMENT_SEMANTIC_CONTEXT`, `DOCUMENT_SEMANTIC_CONTEXT_TOKENS`, `DOCUMENT_BM25_CONTEXT`, `DOCUMENT_BM25_CONTEXT_TOKENS`, `DIRECTORY_INDEX_DIR`, `DIRECTORY_INDEX_MODE`, `DATASET_PATH`, `SEMANTIC_INDEX_PATH`, `BM25_INDEX_PATH`, `HF_HOME` and `HF_HUB_OFFLINE` at startup. Stop the process and start it again with the new values. Changing the frontend's `BACKEND_URL` or `PORT` likewise requires restarting the frontend server.

Directory mode also reads `DIRECTORY_INDEX_DIR` and `DIRECTORY_INDEX_MODE`. `auto` reuses a validated compatible generation; `cache-only` requires one; `rebuild` ignores one. The cache path and mode are runtime settings and do not enter the index identity. A source or chunking change creates a new index ID. Stop and restart the backend to load a replacement generation.

### Run the compiled Rust executable directly

After `cargo build --release`, the binary is `backend/target/release/semanticbench` in this checkout. From the repository root:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
PORT=8080 backend/target/release/semanticbench
```

It prints the same `startup: ... listening ...` line and serves the same API. Its default synthetic paths are compiled from the build's `CARGO_MANIFEST_DIR`; if you copy the binary elsewhere, set `DATASET_PATH`, `SEMANTIC_INDEX_PATH` and `BM25_INDEX_PATH` explicitly and ensure `HF_HOME` points at the model cache. Directory mode uses `DOCUMENT_ROOT`, builds or loads its validated cache, and resolves a relative `DIRECTORY_INDEX_DIR` against the process working directory. The default directory cache is compiled from the build's `CARGO_MANIFEST_DIR`; set `DIRECTORY_INDEX_DIR` explicitly if the binary is moved. The cache is not rebuilt in memory on every startup once a compatible valid generation exists.

### Run the production frontend

From `frontend/semanticbench-ui` after installing dependencies once:

```sh
npm run build
BACKEND_URL=http://127.0.0.1:8080 PORT=3000 npm run start
```

Open `http://localhost:3000`. `npm run start` serves the prebuilt `.next/` output and does not rebuild it; run `npm run build` again after changing frontend source or configuration. `PORT` and `BACKEND_URL` are read when the server starts.

## Verification record and remaining limitations

> **Sanitization note.** Historical private-collection verification entries below use anonymous labels
> (`PRIVATE-Q###`, `PRIVATE-SOURCE-###`, `PRIVATE-ID-###`). Private source paths, query text,
> section headings, document descriptions and source-tree identity metadata were removed or
> generalized; the private collection is not distributed. All measured counts, timings and
> conclusions are preserved.

The verification on 2026-12-14 included:

- Creating both indexes from an empty `backend/indexes/` directory, observing the existing-index error on `build`, replacing them with `rebuild`, and starting the backend against the reused files.
- Downloading the pinned model into a fresh temporary `HF_HOME` (88 MB cache) with the `simple` example, then using the cache with `HF_HUB_OFFLINE=1`.
- Compiling the Rust release build and running the full Rust suite (33 tests passed), each individual Rust test target, `cargo fmt --check` and Clippy with `-D warnings`.
- Installing the Python reference dependencies into a fresh temporary virtual environment using the `--without-pip` workaround and running the four Python tests successfully.
- Installing the frontend dependency set with `npm ci` (431 packages added, 432 audited, 0 vulnerabilities; ESLint peer warnings), then running typecheck, lint and the production build successfully.
- Starting the Rust backend in offline mode on `127.0.0.1:18080` and exercising all API endpoints directly, including malformed, empty, oversized, long-token, unknown-document, wrong-method and unknown-endpoint requests.
- Starting directory mode against a temporary three-document collection and verifying discovery counts/duration, in-memory indexing output, active collection identity, source metadata, all three retrieval methods, safe Markdown rendering and explicit empty/invalid-root failures.
- Running the read-only private development collection documentation acceptance: 1,126 documents and 16,612 passages, 414 unsupported file entries skipped, 129.37 ms discovery and 682,763.78 ms in-memory index build; query findings and limitations are in [Phase 10](10-configurable-document-directory.md).
- Starting the normal application with the backend on `127.0.0.1:8080` and Next.js on `127.0.0.1:3000` with `BACKEND_URL` supplied by `.env.local`, then verifying the `SPEC-482` and `SPEC-452` compare-all behavior in a browser.
- Running the Phase 09 benchmark comparison (`benchmark_hybrid`) over the 18 scenario queries and writing `benchmarks/chapter-09-comparison.json`.
- Starting Next.js in development and production modes, verifying the same-origin proxy health endpoint, and running the fixture tests (11 passed) and the real-backend integration tests (2 passed) with the documented ports. Development integration used 18080/13000; production integration also passed on the same ports. The integrated tests regenerated the tracked screenshots and observations.
- Stopping the backend while the frontend was running and observing **Backend unavailable** and the search alert **Backend connection unavailable**, then restoring the backend.
- Confirming that `npm run test:fixtures` initially failed in development mode when the browser used `127.0.0.1` because Next.js blocked its development resources. Adding `allowedDevOrigins: ["127.0.0.1"]` to `frontend/semanticbench-ui/next.config.ts` fixed the verified testing defect; the tests then passed.

Phase 11 verification on 2026-12-15 included:

- Running the full Rust suite (42 tests), `cargo fmt --check` and Clippy with `-D warnings`; all passed. The suite includes the new chunking, dataset-integrity and heading-API tests.
- Running frontend typecheck, lint and production build; all passed. The fixture/unit suite passed 11 tests, and the real-backend integration suite passed two tests against a fresh backend on 18080 and Next.js on 13000.
- Running `evaluate_chunking` over the labeled Larkspur Works collection, validating all labels before indexing, and writing `benchmarks/chapter-11-chunking.json`. The final clean run measured all five required configurations.
- Starting directory mode on the labeled collection without chunking variables (69 passages, heading 128/0), with heading 128/16 (73 passages) and with fixed 128/0 (57 passages), to verify the default, strategy override, overlap and baseline configuration in the running backend.
- Running the selected heading 128/0 candidate against the read-only private development collection documentation tree: 1,126 documents, 19,369 passages, discovery 138.87 ms and in-memory index build 1,132,825.14 ms. The historical Phase 10 fixed baseline was 16,612 passages and 682,763.78 ms; a Phase 11 chunking-only check still measured exactly 16,612 fixed passages and 232,810.4 ms of heading chunking versus 10,563.3 ms of fixed chunking.
- Capturing the six acceptance queries, `PRIVATE-ID-001` and `CAL-002` through compare-all. The candidate returned relevant material in the top five for all six queries with mixed top-rank behavior; `PRIVATE-ID-001` was found and `CAL-002` was absent with no hybrid results.
- Checking the candidate through a temporary production frontend: collection `private-docs`, 1,126 documents, 19,369 passages, active chunking `heading · 128 tokens · overlap 0`, hidden synthetic examples, 15 result cards with passage context and a working complete-document view.
- Restarting the normal application after verification: backend on 8080 and Next.js on 3000, with the preserved synthetic 48-document/48-passage collection and `fixed · 128 tokens · overlap 16`.
- Re-running the synthetic hybrid benchmark to a temporary output and comparing it with the committed Phase 09 comparison: rankings, labels, identifier outcomes and non-timing metadata were unchanged; only timing values differed. The integration suite regenerated the tracked screenshots and observations; their rankings and overlap counts stayed unchanged.

Phase 12 verification on 2026-12-15 included the following. The retrospective research analysis is [Paper 03](whitepapers/03-index-persistence-and-performance.md), published after Paper 04; the historical Phase 12 evidence and commands are preserved.

- Running the complete Rust suite (**58 tests**), `cargo fmt --check` and Clippy with `-D warnings`; all passed. The new targets are fingerprint (4), persistence (11) and chunking parity (1).
- Running frontend typecheck, lint and production build; all passed. The fixture/unit suite passed 11 tests and the real-backend integration suite passed 2 tests against a fresh backend on 18080 and Next.js on 13000. The integration-generated screenshots and `benchmarks/chapter-08-observations.json` were compared with the historical files and restored.
- Running `persistence_demo`: it built a copied public collection, reloaded the persisted index in a separate `cache-only` child, matched semantic/BM25/hybrid rankings, scores within tolerance, provenance and identifier outcomes, modified a copied document, detected the stale source fingerprint, refused to build in `cache-only` mode and rebuilt with `auto`.
- Running `evaluate_persistence` over the public collection: 3 cold and 5 warm server starts. The process-spawn-to-ready medians were **3,818.99 ms** cold and **152.79 ms** warm (about 25×); the stale/corrupt `cache-only` runs failed and their `auto` replacements succeeded. The public index footprint was 295,364 bytes. The harness does not drop OS page cache, so these are application-cold/index-cold and cache-warm measurements; see [the Phase 12 guide](12-persistent-directory-indexes-and-performance.md) for the filesystem-cache caveat.
- Comparing the rerun Phase 9 synthetic benchmark with its committed artifact after removing timing fields: exact match for every non-timing field. Comparing the rerun Phase 11 chunking benchmark after removing timing fields: all fields matched except `semantic_index_json_bytes`, which increased by exactly 47 bytes per configuration because the serialized source fingerprint changed from a 24-character FNV string to a 71-character SHA-256 string. Passage counts, metrics, rankings and queries were unchanged, and historical artifacts were not overwritten.
- Running the heading improvement measurements: private heading chunking fell from 246.29 s to 16.15 s and public heading profiling fell from 96.06 ms to 65.80 ms, with exact passage-digest parity for the five public configurations and the private heading/fixed digests.
- Running the read-only private development collection acceptance: 1,126 documents, 19,369 heading-128/0 passages, index footprint 70,701,410 bytes, cold build 896,630 ms, warm start 2,280 ms, warm cache load 776.10 ms. Cold and warm query results, rankings, scores, provenance and identifier outcomes matched for all six acceptance queries; top source paths matched the Phase 11 record 6/6. `PRIVATE-ID-001` was found and `CAL-002` was absent with no hybrid results. The source content matched the Phase 11 acceptance. No private source content, filenames, relative paths or absolute filesystem paths were added to the public evidence.
- Testing `index inspect`, `index rebuild` and `index remove` against temporary caches, including cache-only refusal, stale detection and validation of selected entries. The commands did not modify source documents.
- Restoring the normal application after verification: backend on `127.0.0.1:8080`, production Next.js on `127.0.0.1:3000`, 48 synthetic documents, 48 synthetic passages and fixed 128/16. The frontend proxy reported healthy and a browser check showed the synthetic collection, search workspace and the lifecycle rows in **About this lab**.

Phase 13 verification on 2026-12-15 included:

- Running the complete Rust suite (**71 tests**), `cargo fmt --check` and
  `cargo clippy --all-targets -- -D warnings`; all passed. The new coverage
  includes the six context unit tests, the tail-balancing/source-preservation
  test, the four contextual-enrichment integration tests, the configured API
  test and the source configuration test. The focused contextual target passed
  all four tests.
- Running frontend typecheck, lint and production build; all passed. The
  fixture/unit suite passed **12 tests** (10 fixture + 2 unit), including the
  context-display test. The real-backend integration suite passed **2 tests**.
  The integration-generated screenshots and
  `benchmarks/chapter-08-observations.json` were compared and restored.
- Running `evaluate_contextual_enrichment` at the tested implementation
  revision with a clean worktree. It validated both label sets, built and
  reloaded 15 isolated schema-2 persistent indexes (12 primary and 3
  secondary), reported cache and query parity true for every experiment, and
  wrote the final artifact with `tested_git_revision: 9b014aa` and
  `git_worktree_dirty: false`. The Phase 11 baseline reproduction matched all
  retrieval metrics and query results; the only difference was the disclosed
  47-byte SHA-fingerprint representation in `semantic_index_json_bytes`. The
  artifact records the context-only identifier audit, BM25 heading-term audit,
  procedural completeness, duplicate counts, passage/context statistics,
  costs, timings and query-level results.
- Running the sanitized read-only private development collection acceptance: the source
  identity matched Phase 12, the collection had 1,126 documents and 19,369 passages,
  and A/F cold and warm results, identifier outcomes and identities matched.
  `PRIVATE-ID-001` was found and `CAL-002` was absent. PRIVATE-Q001 and PRIVATE-Q002
  target regressions improved; the PRIVATE-Q004 top-rank behavior did not. No
  private query text, source text, document titles, filenames, relative paths
  or absolute paths were added to the evidence.
- Restoring the normal synthetic application on backend `127.0.0.1:8080` and
  frontend `127.0.0.1:3000`: 48 documents, 48 passages, fixed 128/16, tail
  balancing disabled and semantic/BM25 context `none`. A browser check
  confirmed the synthetic collection, the active chunking row, disabled tail
  balancing and the `phase13-tail-balancing-context-v1` transform row. The
  public-safety sanitized private file is under
  `benchmarks/chapter-13-raw/private-acceptance.json`.

Phase 14 verification on 2026-12-15 included:

- Running the complete Rust suite (**83 tests**), `cargo fmt --check` and
  `cargo clippy --all-targets -- -D warnings`; all passed. The new target is
  `incremental` with 12 tests; the full suite retains all Phase 09–13 coverage.
- Running frontend typecheck, lint and production build; all passed. The
  fixture/unit suite passed **12 tests** and the real-backend integration suite
  passed **2 tests** against fresh processes on 18080/13000. The integration
  regenerated tracked screenshots and `benchmarks/chapter-08-observations.json`;
  they were restored and historical artifacts were not overwritten.
- Running the clean incremental benchmark at implementation revision
  `400dd96a938a706e64b30d5742788acdba23451f` with `git_worktree_dirty: false`.
  The artifact is `benchmarks/chapter-14-incremental-indexing.json`; 15 scenarios
  (S0–S13 and C1) had `correctness.all_equal: true`. S0 and S2 used three
  repeated library runs; others used one. S11 (100% modified) was the measured
  crossover where the complete rebuild was faster; this is an observation for the
  small generated collection, not an adaptive threshold.
- Running the Phase 9 and Phase 11 historical regression commands to temporary
  outputs: Phase 9 had zero non-timing differences; Phase 11 had only the five
  known `semantic_index_json_bytes` +47 differences from the Phase 12 SHA-256
  source-fingerprint representation. Historical artifacts were not modified.
- Exercising corrupt-cache, incompatible-configuration and source-mutation
  fallback/rejection tests. Failed candidates preserve the previous valid current
  pointer. No private development collection acceptance was rerun; the public dataset and
  generated benchmark are the Phase 14 evidence.
- Restoring the normal synthetic application on `127.0.0.1:8080` and
  `127.0.0.1:3000` with 48 synthetic documents, 48 passages and fixed 128/16
  chunking. The Phase 14 harness does not claim process-startup timings; Phase 12
  remains the process-readiness reference.

Remaining limitations of this verification and documentation:

- The earlier Chapter 8A verification found port 8080 occupied by an unrelated local service. During the Phase 09 verification, the normal backend was started on the default port 8080 and verified; the integration tests continued to use 18080/13000.
- The integration test's direct document request hardcodes `http://127.0.0.1:18080`; changing the backend port for that test is not supported through an environment variable.
- The frontend health status is fetched on page load, not polled continuously.
- The tests use a system Chrome executable from `CHROME_PATH`; Playwright-managed browser downloads are not configured by the test config.
- Timings and small numerical values vary by machine and run. The rankings in this guide are observations for the pinned model and corpus, not guarantees or relevance labels. There is no relevance threshold, no automatic abstention and no production security or load testing.
- Hybrid retrieval uses RRF with fixed `k=60` and hard identifier constraints; the measured comparison and its small-sample limitations are documented in [the Phase 09 guide](09-identifier-aware-hybrid-retrieval.md).
- The Phase 11 labeled collection is small and its relevance labels were authored during this task without independent human cross-annotation. It is evidence for this design decision, not a general retrieval benchmark.
- The Phase 13 supplemental collection is also small and authored during this task; its procedural line spans are not independently human-validated. The private acceptance is a six-query, single-session, unlabeled observation. Phase 13's transformations should be selected against the measured trade-offs: full context increases duplicate-document counts, BM25 length and repeated heading-term frequency, and F trades a small semantic passage-MRR loss against E for the best hybrid ranking and procedural completeness. The baseline directory default remains unchanged.
- The selected heading candidate's full-tree build was measured while other local verification work was active, so the 1,132,825.14 ms real-world build duration is an observed acceptance cost, not a controlled speed comparison. The controlled labeled timing and the separate chunking-only measurement are the better evidence for the trade-off.
- Heading-aware chunking produced at least one very short trailing passage in the real-world sample (the top PRIVATE-Q001 result was a 13-token tail), and its top-rank how-to relevance was mixed. These are recorded in [the Phase 11 guide](11-heading-aware-chunking.md).
- Phase 14 adds document-level incremental indexing and safe passage/embedding reuse, but there is still no filesystem watcher, continuous indexing, cross-dataset eviction/quota policy, reader lease or partial semantic-only/BM25-only component reuse. BM25 is always reconstructed from the current passage collection. Old source-identity entries remain on disk, and source snapshot isolation is not guaranteed. See the [Phase 14 guide](14-incremental-document-indexing.md#22-limitations).
- Windows pointer replacement is weaker than Unix replacement and can require a rebuild after an interrupted replacement. The verification machine was Linux.
- Python is optional for normal operation. The Python lock and virtual environment were verified on the recorded environment; other operating systems, Python versions and GPU configurations are not covered.
- No network-interface-level isolation was performed to prove offline operation; offline model/index/backend commands were verified with `HF_HUB_OFFLINE=1` and Cargo's `--offline`.


## Phase 14C documentation reconciliation record

Phase 14C was a documentation-only reconciliation. It did not change application code, model inference, retrieval algorithms, persistence, incremental indexing, defaults, labels, dependencies or historical benchmark artifacts. The current implementation revision for the audit handoff is `98acd7518736a58763f63295b12d877de7015cae`; the Phase 14C documentation commit that contains this record is its descendant.

Verified in representative form on 2026-12-16:

- **Tests:** `cargo test --release --manifest-path backend/Cargo.toml --locked --offline` passed **83 tests**. This includes the 12 incremental tests. Focused behavior is also documented in the phase/tutorial chapters. This was not a full historical reconstruction of every chapter from scratch.
- **Normal application:** backend on `127.0.0.1:8080` and frontend on `127.0.0.1:3000`; `/api/health` ready; synthetic **48 documents/48 passages**, fixed **128/16**, tail balancing and context disabled; `/api/info` reports `last_index_operation: null` for the synthetic source. The normal demonstration was restored after temporary verification.
- **API searches:** semantic and BM25 for `vendor sent us bad parts`, hybrid `SPEC-482`, `compare-all`, `/api/documents` and `/api/info` were exercised against the normal backend. The semantic top result was `NCR-004`, BM25 top was `MNT-004`, and hybrid found `QIN-001` with `identifier_match: true` for `SPEC-482`. These are representative current observations, not new relevance labels.
- **Python reference:** `reference-python/.venv/bin/python reference-python/simple.py` and `reference.py --output /tmp/phase14c-minilm.json` ran successfully with the cached pinned model. The temporary output was not committed. The model cache and Python environment remain optional.
- **Rust examples:** `simple`, `chunking_demo`, `simple_incremental_index`, `persistence_demo` and `benchmark_hybrid` were executed. `benchmark_hybrid` writes the committed `benchmarks/chapter-09-comparison.json` path; the historical file was restored immediately and was not committed as changed. `persistence_demo` used a temporary workspace, which was removed after inspection. Other benchmark harnesses were not rerun merely for this documentation phase.
- **Directory configuration:** a temporary directory server indexed `datasets/chunking/docs` into **10 documents/69 passages** with heading-aware 128/0, no tail balancing and no context. `/api/info` reported `source_type: directory`; a compare-all query returned `operations/receiving.md`. The temporary cache was removed after the pass.
- **Persistence commands:** `index inspect` showed schema 3, a document catalog, source fingerprint, full operation metadata and footprint; `index rebuild` created a new generation; `index plan` reported source unchanged, compatible and 69 reusable passages/embeddings. A `cache-only` server loaded the index (`initialization: loaded`), and an `incremental` server also loaded the unchanged index; `last_index_operation` retained the last persisted full operation.
- **Quick-start index commands:** `semantic_search -- build` and `bm25_search -- build` correctly returned `index exists; use rebuild` because the synthetic indexes were already present. `-- rebuild` succeeded (48 documents/48 passages) and the normal application still reported the same demonstration. The root README now documents the existing-index case.
- **Examples/commands not rerun:** the full Phase 09/11/12/13/14 benchmark matrix and every tutorial chapter command were not re-executed. Their committed artifacts and prior verification records remain authoritative. No duplicate benchmark evidence was generated.
- **Links:** repository-wide Markdown validation was run after the documentation updates; the result is recorded in [TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md](TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md). Links to missing papers/examples are written as gaps rather than fabricated targets.
- **Privacy:** no private source text, titles, filenames, relative paths or unapproved query text was added. The sanitized private acceptance remains the approved publication boundary.

Remaining limitations for this record: the normal demonstration restoration is current-checkout verification, not a clean-clone reconstruction of every historical chapter; the frontend fixture/integration suites were not re-executed in Phase 14C (the application availability and real-backend searches were checked); the Phase 14 harness does not measure process startup; and the independent Phase 15 audit has not been performed. See the [Phase 14C report](TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md) for the complete inventory, gaps and audit handoff.

## Phase 14A research verification record

Phase 14A produced [Paper 05](whitepapers/05-incremental-indexing.md), its nine reproducible SVG charts and the prompt `prompts/14a-incremental-indexing-whitepaper.md`. It is a research documentation phase; application behavior, model inference, retrieval, persistence, incremental indexing, datasets, labels, defaults and historical benchmark artifacts were not changed. The committed clean Phase 14 artifact remains tested at `400dd96a938a706e64b30d5742788acdba23451f`.

Verified in the Phase 14A documentation worktree at `f96a7ba` on 2026-12-16:

- **Focused tests:** 12 incremental tests passed.
- **Full Rust suite:** 83 tests passed.
- **Public benchmark rerun:** `evaluate_incremental_indexing --output /tmp/phase14a-incremental.json`; the rerun records `tested_git_revision: f96a7ba`, `git_worktree_dirty: true`. All 15 scenarios again reported `correctness.all_equal: true`, index IDs equal, equal deterministic document/passage/provenance/input fields and a maximum embedding difference of `1.1269 × 10⁻⁷`. The storage core (BM25, catalog, documents, passages, embeddings) matched the committed artifact; total entry/pointer bytes varied by a few bytes because manifest timestamps and build-operation metadata differ. Timings varied, including the S11 100%-modified ordering (committed clean: complete slightly faster at 0.96×; rerun: incremental slightly faster at 1.08×), so the exact crossover remains unmeasured and no adaptive policy exists.
- **Charts:** nine `fig-05-*.svg` figures generated from the committed artifact by `docs/whitepapers/charts/generate_incremental_indexing_charts.py` and visually inspected.
- **Links:** repository-wide Markdown link validation and a private-data scan were run after the Paper 05 and register/link updates.
- **Normal demonstration:** backend on `127.0.0.1:8080`, frontend on `127.0.0.1:3000`, synthetic 48 documents/48 passages, fixed 128/16, tail balancing and context disabled, remained intact. Temporary benchmark output and chart-render files were not committed; no application code, dataset, label, default or historical benchmark was changed.
- **Scope:** no Phase 14B or Phase 15 work was started, and Phase 14C was not rerun; only the current Paper 05 status links were updated. No private acceptance was rerun. No push was performed.

## Phase 15A audit-remediation verification record

Phase 15A implemented the product-owner-approved remediation of SB-AUD-001 through SB-AUD-006. It did not change model identity, embedding behavior, retrieval algorithms, relevance labels, retrieval behavior, datasets, persistence/incremental logic or historical benchmark artifacts. The independent audit (Codex) and Phase 15A dispositions/closeout are separate records under [docs/audit](audit/README.md).

Verified in the Phase 15A worktree on 2026-12-16:

- **Rust formatting:** `cargo fmt --manifest-path backend/Cargo.toml --check` exit 0.
- **Clippy:** `cargo clippy --release --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings` exit 0.
- **Full Rust suite:** 85 tests passed, including 5 hybrid tests (2 new identifier/boundary regressions), 12 incremental tests and 2 parity tests.
- **Python reference:** 4 tests passed.
- **Examples:** `simple_hybrid`, `simple_directory` and `simple_contextual_enrichment` ran successfully. The last loads only the tokenizer for its deterministic context demonstration; it does not embed.
- **Frontend checks:** `npm run typecheck`, `npm run lint` and `npm run build` exit 0.
- **Browser tests:** 12 fixture/unit tests and 2 real-backend integration tests passed against the loopback development server and again against the loopback production server.
- **Listeners:** documented development/production scripts bound `127.0.0.1:13000`; temporary synthetic backend bound `127.0.0.1:18080`; the restored normal application bound `127.0.0.1:8080` and `127.0.0.1:3000`. The pre-existing stray `*:3001` development listener was stopped.
- **Chapter 12 workflow:** executed in two clean shells with no ambient directory variables. Initial directory startup built 10 documents/69 passages; `index inspect` read the intended cache; a cache-only process loaded it; an explicit rebuild used the intended source after servers stopped; the temporary cache was removed. No private source collection was used.
- **Preserved Phase 15 scripts:** identifier/BM25 check exit 0; lifecycle check exit 0 with all 12 incremental/full responses equal; persistence adversarial check exit 0; research recalculation exit 0. The independent scripts were not modified.
- **Documentation:** relative link and anchor-aware validation checked **154 Markdown files**, with **0 broken relative links** and **0 broken anchors**. Evidence is in [Phase 15A verification results](audit/PHASE-15A-VERIFICATION-RESULTS.md) and the closeout.
- **Normal application:** synthetic 48 documents/48 passages, fixed 128/16, tail balancing and context disabled; semantic/BM25/hybrid/exact-identifier searches exercised through the loopback frontend proxy.
- **Historical preservation:** no benchmark artifact, label, model revision, chart data or original audit file was changed. The tests regenerated tracked browser screenshots and the chapter-08 observation artifact during verification; those files were restored to the committed versions and were not committed as Phase 15A changes.

Remaining restrictions include the independent Phase 15B verification (not started). The application is intentionally unauthenticated and local; public network deployment remains outside scope. SB-AUD-002 historical provenance remains unverified. The original audit severity for SB-AUD-003 remains High; the product-owner Medium classification is recorded separately. No push was performed.

## Phase 16 publication-preparation verification record

Phase 16 verified the committed baseline `c01a450fab482a559eff96827b6fa141a2880849` from an isolated clone with no target, node_modules, venv, generated indexes or model cache. The pinned model was freshly downloaded into the clone's own `HF_HOME`; the first Python run needed one online run to complete Sentence Transformers metadata (the Rust loader had fetched only its own files). After that, the Python reference, tests, offline reruns and Rust parity passed. The documentation now states this prerequisite explicitly.

Final working-tree checks after the publication corrections: Rust formatting 0; Clippy with warnings denied 0; full Rust suite **85 passed**; Python **4 passed**; full release parity **2 passed**; frontend `npm ci`, typecheck, lint and production build 0 (0 npm vulnerabilities; one peer warning); fixture/unit **12 passed**; real-backend integration **2 passed** on loopback; clean-room browser tests also passed. Preserved identifier/BM25, lifecycle, persistence-adversarial and research-calculation scripts passed. The clean-room directory workflow built 10 documents/69 passages and passed inspect/cache-only/rebuild/cleanup. Final `cargo audit` reported 0 vulnerabilities and 2 unmaintained transitive warnings after the targeted `serde_json` 1.0.157 patch; Python installed-venv `pip-audit` reported 0 across 47 packages. The normal application was restored on `127.0.0.1:8080` (backend) and `127.0.0.1:3000` (frontend), synthetic 48/48, fixed 128/16, tail/context disabled.

The Phase 16 privacy review also found a **High publication blocker**: historical private-collection details remain in current public docs and existing public Git history; the repository is already public. Phase 16 did not rewrite history or delete evidence. Current sanitization claims were corrected and privacy warnings added. Publication, push, tag, release, visibility change and data/model upload were not performed. License/ownership, dataset-license, Next.js favicon/brand and dependency-exception decisions remain owner-controlled; see [Phase 16 publication readiness](PHASE-16-PUBLICATION-READINESS.md), [privacy/license review](PHASE-16-PRIVACY-AND-LICENSE-REVIEW.md) and [release checklist](../RELEASE-CHECKLIST.md).
