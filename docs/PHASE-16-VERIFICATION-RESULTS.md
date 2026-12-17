# Phase 16 verification results

> **Phase 16A update (2026-12-17).** Current-tree sanitization, history assessment and regression results are recorded in [Phase 16A verification results](PHASE-16A-VERIFICATION-RESULTS.md). This file remains the Phase 16 historical verification.

**Starting revision:** `c01a450fab482a559eff96827b6fa141a2880849` (`main`), clean except the untracked Phase 16 prompt.  
**Date:** 2026-12-16  
**Phase 15B baseline:** 85 Rust tests, 4 Python tests, 12 frontend fixture/unit tests, 2 frontend integration tests.  
**Phase 16 final distinct automated tests:** 85 Rust + 4 Python + 12 fixture/unit + 2 integration = **103**. Repeated clean-room, development and production executions are not counted again.

## Final regression commands and results

| Area | Command | Result |
|---|---|---|
| Rust formatting | `cargo fmt --manifest-path backend/Cargo.toml --check` | Exit 0 |
| Rust static analysis | `cargo clippy --release --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings` | Exit 0 |
| Rust release suite | `cargo test --release --manifest-path backend/Cargo.toml --locked --offline` | Exit 0; **85 passed** |
| Python reference | `reference-python/.venv/bin/python -m unittest discover -s reference-python -p 'test_*.py'` | Exit 0; **4 passed** |
| Parity subset | `cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test parity` | Exit 0; **2 passed** |
| Frontend dependency install | `cd frontend/semanticbench-ui && npm ci` | Exit 0; 431 packages; **0 vulnerabilities**; peer warning recorded |
| Frontend typecheck | `npm run typecheck` | Exit 0 |
| Frontend lint | `npm run lint` | Exit 0 |
| Frontend production build | `npm run build` | Exit 0 |
| Frontend fixture/unit | `npm run test:fixtures` | Exit 0; **12 passed** |
| Frontend integration | `npm run test:integration` | Exit 0; **2 passed** |
| Browser/HTTP regression | Temporary backend `127.0.0.1:18080`, production frontend `127.0.0.1:13000` | Health, synthetic 48/48, document and search proxy checks passed |
| Rust advisories | `cargo audit` after `serde_json` 1.0.157 | Exit 0; **0 vulnerabilities**; 2 unmaintained transitive warnings |
| npm advisories | `npm audit` | Exit 0; **0 vulnerabilities** |
| Python advisories | `uvx --from pip-audit pip-audit --path reference-python/.venv/lib/python3.14/site-packages` | Exit 0; **0 vulnerabilities** across 47 packages |

The Phase 16 code/dependency change was a targeted direct `serde_json` patch from 1.0.149 to 1.0.157 to clear the three direct advisories. No retrieval, model, dataset, label or architecture behavior changed. The frontend build and tests were rerun after removing the five unused Next.js starter SVGs and updating package metadata.

## Clean-room verification

A full isolated clone at `c01a450` was verified in [clean-install verification](PHASE-16-CLEAN-INSTALL-VERIFICATION.md). Highlights:

- No target, node_modules, venv, generated indexes or model cache in the clone. Fresh model download produced 88 MB in the isolated cache; cached offline inference passed.
- Rust build, synthetic index build, backend health/info and semantic/BM25/hybrid/exact-id requests passed.
- Python venv and locked dependencies installed. An initial offline Python run failed because the Rust loader had fetched only Rust-needed model files; one online Python run completed the Sentence Transformers metadata, after which `simple.py`, `reference.py`, the 4 Python tests, 2 parity tests and offline reruns passed. This documentation prerequisite was corrected.
- Clean `npm ci` installed 431 packages with 0 vulnerabilities (peer warning), and typecheck/lint/build passed. Clean production/dev listeners were loopback; fixture 12 and integration 2 passed against the clean production server.
- Clean examples, chunking examples, public directory inspect/cache-only/rebuild, and the preserved lifecycle/persistence/research/identifier scripts passed.
- The clean-room's 85 Rust/4 Python/12+2 browser passes are repeats, not extra distinct tests.

## Development and production listeners

| Process | Address | Evidence |
|---|---|---|
| Clean development frontend | `127.0.0.1:13000` | `ss`; proxy health/info/search |
| Clean production frontend | `127.0.0.1:13000` | `ss`; Playwright fixture/integration |
| Temporary clean backend | `127.0.0.1:18080` | Health/info/search |
| Normal backend (preserved) | `127.0.0.1:8080` | Health/info |
| Normal frontend (restored) | `127.0.0.1:3000` | Loopback listener/proxy |

The normal app was restored after the final frontend build/test cycle. It remains synthetic 48 documents/48 passages, fixed 128/16, tail balancing disabled, semantic/BM25 context none. Semantic, BM25 and hybrid `SPEC-482` searches were verified through the loopback proxy. The pre-existing development listener on `*:3001` was absent throughout Phase 16.

## Failed attempts and reruns

- **Python first offline run failed** in the clean room because the Rust-only model cache was incomplete for Sentence Transformers. The Python tests also failed a 256-token truncation assertion under that incomplete cache (observed 512). A first online Python run downloaded the additional metadata; all Python tests, parity and offline reruns then passed. The documentation was corrected; this is recorded as an installation prerequisite, not hidden as a pass.
- **npm peer warning:** `eslint@10.17.0` against nested `eslint-plugin-react` support `^9.7`. `npm ci`, lint and build passed. No forced upgrade was applied.
- **Rust advisories before patch:** three direct `serde_json 1.0.149` advisories. The targeted 1.0.157 patch cleared them; two unmaintained transitive warnings remain.
- **pip-audit direct lock attempt:** `pip-audit -r requirements-lock.txt` could not resolve `torch==2.15.0+cpu` without the CPU index. The installed-venv fallback (47 packages exactly matching the lock) reported 0 vulnerabilities. This was not a literal lockfile audit.
- **No dedicated secret scanner:** gitleaks/trufflehog/detect-secrets were unavailable; the privacy review used tracked-file and history regex/git-grep checks.
- **Mermaid rendering:** all 12 Mermaid blocks rendered to PNG with `@mermaid-js/mermaid-cli` 11.12.0 and Chrome; 0 render failures. The two architecture diagrams were visually inspected for cache separation, data flow and layout.

## Documentation validation

The final repository-wide validation was run after all Phase 16 documents and index updates: **168 Markdown files**, **0 broken relative links**, **0 broken anchors**, 52 local image targets, 0 unbalanced code fences. External links (244) were not network-checked. All 12 Mermaid blocks rendered with `mermaid-cli` 11.12.0 and Chrome, with 0 failures; the two architecture diagrams were visually inspected for cache separation, data flow and layout. The Phase 16 educational review also performed an inline relative-link/anchor scan of reviewed Markdown with no broken links found.

## Blocked or not verified

- **Publication privacy:** P1 remains a release blocker (see [privacy review](PHASE-16-PRIVACY-AND-LICENSE-REVIEW.md)). Git history was not rewritten; current docs were not scrubbed of historical private evidence.
- **License/legal:** ownership/MIT authority, dataset license, Next.js favicon/brand treatment, model redistribution terms and MPL/LGPL/CC-BY notice obligations require owner/legal decisions. This is not a legal certification.
- **Environment coverage:** fresh downloads for every Cargo/npm/pip package were not performed (local caches were used); clean-room model download and fresh clone were. Windows/macOS and GPU were not tested. No optional BGE/E5 runtime model exists.
- **Historical/private reproducibility:** private acceptance cannot be independently reproduced from public inputs.
- **Publication itself:** not performed; no push, tag, release, visibility change or model/data upload occurred.

## Normal application and historical preservation

The normal 8080/3000 application was preserved through verification and restored after the frontend build/test cycle. Test-regenerated tracked browser screenshots and `benchmarks/chapter-08-observations.json` were restored from Git; no historical measurement was replaced or committed as a Phase 16 change. No original Phase 15 audit evidence was overwritten. No Phase 17 work was started.
