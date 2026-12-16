# Phase 15A remediation verification results

**Date:** 2026-12-16  
**Starting revision:** `c24fff2557d59449c1f8d8e3f5efeb1baa64bb39` (`main`)  
**Independent audit:** concluded; see [docs/audit/README.md](README.md)  
**Remediation agent:** DeepSeek; independent verification remains **Phase 15B** (not started)

This record reports commands and observations actually performed for Phase 15A. It is implementation self-verification, not independent audit closure. Environmental restrictions and pre-existing state are distinguished from implementation defects.

## Baseline and environment

- Starting HEAD `c24fff2557d59449c1f8d8e3f5efeb1baa64bb39`, branch `main`.
- Preserved user changes at start: modified restored `prompts/09-identifier-aware-hybrid-retrieval.md`; untracked `prompts/15-continuation-01.md`, `prompts/15-continuation-02.md` and `prompts/15a-audit-remediation.md`. These were not overwritten.
- The independent Phase 15 audit had concluded and was committed at `c24fff255`. The audit's six findings were the approved scope.
- Initial normal application: backend `127.0.0.1:8080`, synthetic 48 documents/48 passages, fixed 128/16, tail balancing and context disabled. The frontend was the previously running `next start` at `*:3000`, plus a pre-existing stray `next dev` at `*:3001`. Both frontend processes were stopped before rebuilding; the backend was not restarted.
- Toolchain on the verification machine: Linux x86_64, rustc/Cargo 1.100.0, Python 3.14.4, Node 24.18.0, npm 12.1.0, Google Chrome; existing dependency and pinned model caches were used. This was not a clean dependency/model download.

### Baseline environmental defect (not an application defect)

The first Phase 15A baseline `cargo test --release` ran 82 of 83 tests; `startup::demonstration_mode_starts_without_document_configuration` exited early with `No such file or directory`. Investigation showed that `backend/target/release/semanticbench` had been compiled by the independent audit's isolated `/tmp/semanticbench15.sv1oVj` checkout using the shared Rust target, so its compile-time `CARGO_MANIFEST_DIR` pointed at that now-removed temporary checkout. `strings` confirmed the stale `/tmp/semanticbench15...` paths. The normal running process was old, but the target binary was contaminated.

The target was rebuilt from the actual checkout (`touch` of source forced relinking). The startup test then passed (3/3), and the full baseline suite passed 83/83 before Phase 15A changes. Phase 15A used `cargo test` and separate temporary processes; no source code was changed to work around this.

## Final automated verification

| Check | Command | Result |
|---|---|---|
| Rust formatting | `cargo fmt --manifest-path backend/Cargo.toml --check` | Exit 0 |
| Clippy | `cargo clippy --release --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings` | Exit 0 |
| Full Rust suite | `cargo test --release --manifest-path backend/Cargo.toml --locked --offline` | Exit 0; **85 passed** |
| Focused hybrid | `cargo test --release ... --test hybrid` | Exit 0; **5 passed** |
| Parity | `cargo test --release ... --test parity` | Exit 0; **2 passed** |
| Incremental | `cargo test --release ... --test incremental` | Exit 0; **12 passed** |
| Python reference | `reference-python/.venv/bin/python -m unittest discover -s reference-python -p 'test_*.py'` | Exit 0; **4 passed** |

The full suite includes the five hybrid tests: the existing three plus `identifier_extraction_boundaries_match_the_documented_policy` and `missing_and_context_only_identifiers_keep_exact_source_evidence`.

## New examples

Commands were run from the repository root with the pinned model cache and `HF_HUB_OFFLINE=1` where a tokenizer was needed.

| Example | Model inference | Observed result |
|---|---|---|
| `simple_hybrid` | None (no model) | Exit 0. RRF k=60; semantic A>B>C; lexical B>A>D; A/B 0.032522475, C/D 0.015873016; fusion A>B>C>D; identifier query SPEC-482 matched A,B; SPEC-452 missing; context-only identifiers not exact. |
| `simple_directory` | None | Exit 0. Public fixture 10 documents; with `operations/returns-and-credits.md` excluded, 9; deterministic relative-path order; IDs and provenance printed; source fingerprints differ; no writes to source. |
| `simple_contextual_enrichment` | Tokenizer load only; **no embedding** | Exit 0. Original source passage has no identifier; semantic and BM25 inputs contain `VLV-310` from the parent heading context; exact `HybridIndex` contains `VLV-310`: false; no embedding call executed. |

These examples use or illustrate existing public behavior. `search::directory_passages_for_document` was made public solely to expose the existing passage-construction helper used by the educational context example; its logic was not changed.

## Frontend verification

- `npm run typecheck`: exit 0.
- `npm run lint`: exit 0.
- `npm run build`: exit 0; Next.js 16.5.1 production build with routes `/`, `/_not-found`, `/api/backend/[...path]`, `/example`.
- `npm run test:fixtures`: exit 0, **12 passed**, run against the loopback development server and again against the loopback production server.
- `npm run test:integration`: exit 0, **2 passed**, run against each server with a real synthetic backend on `127.0.0.1:18080`.

### Listener evidence

The `next dev` and `next start` commands each invoked the package scripts with `-H 127.0.0.1`.

| Process | Listen address | Evidence |
|---|---|---|
| Temporary development frontend | `127.0.0.1:13000` | `ss -ltnp`; Playwright base URL |
| Temporary synthetic backend | `127.0.0.1:18080` | `ss -ltnp`; health/API tests |
| Temporary production frontend | `127.0.0.1:13000` | `ss -ltnp`; Playwright base URL |
| Restored normal backend | `127.0.0.1:8080` | `ss -ltnp`; `/api/health` |
| Restored normal frontend | `127.0.0.1:3000` | `ss -ltnp`; browser proxy |

The pre-existing `*:3001` development listener was stopped. The normal frontend was restarted from the production build with the corrected script. Proxy `/api/backend/health`, `/api/backend/info` (synthetic, 48/48), document `QIN-001`, and hybrid `SPEC-482` search all succeeded. A loopback frontend/backend does not authenticate the application or make explicit network exposure safe; see the root README and RUN guide.

## Chapter 12 two-clean-shell reproduction

Executed with `env -u` for ambient `DOCUMENT_*`, `DIRECTORY_*`, `HF_HOME`, `HF_HUB_OFFLINE` and `PORT`, then explicit exports in each shell. Used temporary cache `/tmp/phase15a-chapter12-cache`, public source `datasets/chunking/docs`, temporary ports 18084/18085. The normal 8080/3000 application was not used or modified.

1. Terminal 1 `DIRECTORY_INDEX_MODE=auto` built **10 documents/69 passages**, index ID `2aa649529f9ab1ba44396a3020ead6858575e067fb5c20b689fc9d4d1443d065`, `initialization: built`.
2. Terminal 2 clean-shell `index inspect` (no model) showed valid/compatible schema-3 metadata, the same index ID, dataset `persistence-tutorial`, heading 128/0, catalog present, 10 documents/69 passages, 292.7 KiB; `index inspect <ID>` repeated it.
3. A separate clean-shell cache-only process on `127.0.0.1:18085` reported `initialization: loaded` and the same index ID. It did not build.
4. The auto and cache-only servers were stopped. A clean-shell `index rebuild` built the intended directory collection, reported `compatibility forced-rebuild`, generated 69 passages from 10 documents and published the same index ID with a new generation. `index inspect` showed the new generation.
5. The temporary cache was removed. The normal 8080/3000 application remained running. No private source collection was used.

## Preserved Phase 15 independent scripts

The scripts under `docs/audit/` were executed without modification:

| Script | Result |
|---|---|
| `identifier-bm25-check.rs` (copied to a temporary example and removed) | Exit 0. `éSPEC-482` and `SPEC-482é` extract as `[]`; `SPEC-48`, `SPEC-482`, `SPEC-4820` remain distinct; `SPEC-482--PART-99` splits into two identifiers; independent BM25 expected/actual `0.575442942352`. |
| `lifecycle-check.py` | Exit 0. Initial build/cache-only load/incremental rebuild; all 12 semantic/BM25/hybrid responses equal across incremental and full rebuild. |
| `persistence-adversarial.py` | Exit 0. Ambiguous rename conservatively added/deleted; rehashed catalog/model mismatch, invalid current generation and blocked replacement all rejected; previous pointer preserved; all adversarial checks passed. |
| `recalculate-research.py` | Exit 0. Paper 04/Paper 05 recorded ratios, labels, reuse counts and `all_equal` flags recalculated; Paper 05 tested revision remains `400dd96`. |

No historical benchmark was rerun as a replacement for its committed measurements. The integration tests regenerated tracked browser screenshots and `benchmarks/chapter-08-observations.json`; these files were restored byte-for-byte from Git and were not part of Phase 15A changes.

## Documentation and normal application

- The three SB-AUD-004 handoff links now use the generated `#10-phase-15-audit-handoff` fragment. Final relative-link and anchor-aware validation checked **154 Markdown files**, with **0 broken relative links** and **0 broken anchors**.
- The restored Phase 09 prompt and its provenance note, the new examples, the Phase 15 prompt sequence, the audit records, README, tutorial, configuration, RUN and architecture links were updated.
- The normal application after all verification: backend `127.0.0.1:8080`, frontend `127.0.0.1:3000`, synthetic 48 documents/48 passages, fixed 128/16, tail balancing disabled, semantic and BM25 context disabled, hybrid `SPEC-482` exact-identifier path working through the proxy.
- No historical benchmark measurement, relevance label, model revision, embedding behavior, retrieval algorithm, persistence/incremental implementation, original audit document or private collection was changed. The only application-facing change was explicit frontend loopback binding; test support additions do not alter retrieval behavior.
- No Phase 15B work was started. No push occurred.
