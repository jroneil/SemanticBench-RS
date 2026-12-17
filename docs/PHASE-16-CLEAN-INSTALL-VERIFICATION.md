# Phase 16 clean-room installation verification

> **Phase 16A update (2026-12-17).** Current-tree sanitization and the final Phase 16A verification are recorded separately in [Phase 16A verification results](PHASE-16A-VERIFICATION-RESULTS.md). This file remains the Phase 16 clean-room record.

**Starting checkout:** `c01a450fab482a559eff96827b6fa141a2880849` (`main`), clean except the pre-existing untracked Phase 16 prompt.  
**Verification date:** 2026-12-16  
**Status:** Clean-room installation and representative workflows verified; two Python/documentation findings resolved and recorded. Fresh-download limits are stated below.

## Environment and isolation

- The repository was cloned with `git clone --no-hardlinks` to `/tmp/phase16-clean-room`; the clone had no `backend/target`, `node_modules`, Python virtual environment, generated indexes, model cache or environment configuration. It was created from the committed baseline, not the owner's working tree.
- The clone used its own `reference-python/.cache/huggingface` (88 MB after the first model download). The owner's normal model cache was not modified or deleted. The clone's synthetic indexes were built into its own ignored `backend/indexes/`.
- Temporary ports 18084/18085/18086 and 18080/13000 were used for verification. The normal application was preserved on `127.0.0.1:8080` and `127.0.0.1:3000`.
- Global Cargo, npm and pip download caches were available; the clean checkout still had no project target, node_modules or venv. The model download was genuinely fresh into the isolated cache. This was not a completely empty machine or a fresh download of every Cargo/npm/Python package.
- Toolchain: Ubuntu 26.04.1 LTS, rustc/Cargo 1.100.0, Python 3.14.4, Node.js 24.18.0, npm 12.1.0, Git 2.53.0, Chrome. The pinned model is `sentence-transformers/all-MiniLM-L6-v2` at `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`.

## Commands and observed results

### Rust backend and model

```sh
git clone --no-hardlinks <project-root> /tmp/phase16-clean-room
cd /tmp/phase16-clean-room
cargo fetch --manifest-path backend/Cargo.toml --locked
export HF_HOME="$PWD/reference-python/.cache/huggingface"
unset HF_HUB_OFFLINE
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example simple
```

- `cargo fetch --locked` exited 0 with no target directory created.
- The first `simple` run compiled release dependencies in about 1 m 36 s and downloaded 88 MB into the isolated model cache. The pinned snapshot contained `config.json`, `model.safetensors` and `tokenizer.json`.
- The first run printed dimensions `(3, 384)` and the documented cosine-similarity matrix. A second run with `HF_HUB_OFFLINE=1` exited 0 with the same values.
- `cargo build --release ... --locked --offline` exited 0. `semantic_search -- build` built 48 documents/48 passages; `bm25_search -- build` built the same collection (vocabulary 415).
- The clean backend bound `127.0.0.1:18086` (later `18080`), `/api/health` was ready, `/api/info` reported synthetic 48/48, fixed 128/16, tail balancing disabled and both context policies none. Semantic, BM25, hybrid and exact-identifier `SPEC-482` requests succeeded.

### Optional Python reference

```sh
python3 -m venv reference-python/.venv
reference-python/.venv/bin/python -m pip install --extra-index-url https://download.pytorch.org/whl/cpu -r reference-python/requirements-lock.txt
```

- The venv was created and 47 locked distributions installed (about 1.4 GB installed environment; the wheels came from the local pip cache).
- A first offline Python run after only the Rust model download **failed** (`sentence-transformers` reported missing cached files). The subsequent Python tests failed one truncation assertion because the incomplete cache defaulted to length 512 instead of the documented 256. The Rust loader had fetched only the files Rust uses; the Sentence Transformers pipeline needs additional repository metadata.
- Running `simple.py` once online downloaded the additional model files (`modules.json`, pooling, tokenizer config, README and related metadata). After that, `simple.py`, `reference.py`, the four Python tests and the Rust parity test passed with `HF_HUB_OFFLINE=1`.
- This is a documented installation prerequisite, not a model or retrieval defect. The Phase 16 correction now states it explicitly in the root README, Chapter 02, and the optional Python section of RUN-AND-TEST. The clean-room failed attempt and rerun are preserved in [Phase 16 verification results](PHASE-16-VERIFICATION-RESULTS.md).
- The Rust/Python parity tests passed (2/2); the Python tests passed (4/4).

### Next.js frontend

```sh
cd frontend/semanticbench-ui
npm ci
npm run typecheck
npm run lint
npm run build
```

- `npm ci` exited 0, installed 431 packages and reported 0 vulnerabilities. It emitted a peer-dependency warning because `eslint@10` is newer than the peer range declared by the nested `eslint-plugin-react`; lint still passed. This is recorded as a dependency limitation.
- Typecheck, lint and production build all exited 0. The clean production server bound `127.0.0.1:13000` and proxied to `127.0.0.1:18080`; the clean development server also bound `127.0.0.1:13000`.
- Browser fixture/unit tests passed 12/12 and real-backend integration tests passed 2/2 against the clean production server. Proxy health, synthetic info, document retrieval and `SPEC-482` hybrid search were exercised.

### Representative workflows and independent checks

- Examples `simple_hybrid`, `simple_directory` and `simple_contextual_enrichment` executed successfully from the clean tree. The context example loaded only the tokenizer to print deterministic context and did not embed.
- `chunking_demo` and `chunking_whitepaper` executed from the clean tree. The tutorial's incorrect statement that `chunking_demo` does not load the model was corrected; it loads the cached model for its tokenizer.
- The clean public directory workflow built 10 documents/69 passages, inspected the intended cache in a clean shell, loaded the same index ID in cache-only mode, rebuilt a new generation from the exported configuration, and removed the temporary cache.
- Preserved scripts: identifier/BM25 exit 0 (Unicode-adjacent identifiers still not recognized); lifecycle exit 0 with all 12 incremental/full responses equal; persistence-adversarial exit 0 with all checks passed; research recalculation exit 0. The scripts were not modified.
- The clean clone's 85-test Rust suite, 4-test Python suite and 12+2 browser suite passed. These are repeats of the final suites, not additional distinct tests.

## Failures, corrections and resolution

| Failure/limitation | Resolution |
|---|---|
| First Python run with `HF_HUB_OFFLINE=1` after a Rust-only model download failed; tests observed length 512 instead of 256. | Follow the documented first online Python run; corrected the root README, Chapter 02 and RUN wording to state that Rust and Python need different model-cache completeness. After the online Python run, offline tests passed. |
| `npm ci` peer warning from `eslint@10` and nested `eslint-plugin-react`; `npm audit` 0. | Kept the existing locked versions; lint and build pass. Recorded as a dependency limitation; no force upgrade. |
| Cargo/npm/pip packages came from local download caches. | The checkout had no project target/node_modules/venv; model files were freshly downloaded. A fresh download of every package was not performed; recorded as a limitation. |
| No dedicated secret scanner was available; Mermaid rendering was attempted only in final validation. | Regex/git-grep privacy review performed. Final validation rendered all 12 Mermaid diagrams with `mermaid-cli` 11.12.0 and Chrome (0 failures). |
| Phase 16 later applied a targeted `serde_json` 1.0.149 → 1.0.157 security patch. | Final regression reran after the patch; the clean-install path is unchanged. The final dependency audit is recorded in the Phase 16 verification results. |

## Remaining limitations

- The clean-room was performed at revision `c01a450`; Phase 16 then made documentation, license, asset, `.gitignore` and targeted direct-dependency security changes. The final Rust/JavaScript/Python suites were rerun in the working tree but not a second fresh clone after every publication edit.
- Python setup needs a first online run; the private acceptance is not independently reproducible; optional models (BGE/E5) are not implemented runtime choices.
- The owner's normal application and model cache were preserved. The clean clone is a disposable verification artifact.
