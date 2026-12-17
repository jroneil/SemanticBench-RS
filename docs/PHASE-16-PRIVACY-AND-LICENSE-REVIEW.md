# Phase 16 privacy and license review

> **Phase 16A update (2026-12-17).** The current-tree private identities, paths, queries, identifiers and identifying metadata were replaced with anonymous placeholders and the public synthetic data was preserved. This report remains the Phase 16 historical P1/P2/P3 finding. Historical Git commits still contain the former private references; no history rewrite occurred. See [Phase 16A privacy remediation](PHASE-16A-PRIVACY-REMEDIATION.md) and [history assessment](PHASE-16A-HISTORY-ASSESSMENT.md).

**Review date:** 2026-12-16  
**Reviewed revision:** `c01a450fab482a559eff96827b6fa141a2880849` (`main`), plus the Phase 16 working-tree corrections.  
**Status:** Privacy readiness is **BLOCKED** pending product-owner decisions. This document is not legal advice or a legal certification. Sensitive details are described, not reproduced.

## 1. Publication privacy inspection

Method: tracked-file and reachable-history regex/git-grep inspection, review of `.gitignore`, dataset/model/asset provenance, and targeted reads. Dedicated secret scanners (gitleaks/trufflehog/detect-secrets) were not installed. The scan covered 328 tracked files and 40 reachable commits at the baseline; it is not an exhaustive secret or copyright audit.

### Sanitized findings

- **P1 — High; release blocker.** Historical private-collection details remain in current public documentation and public Git history: private acceptance query text, relative source paths, section headings, internal identifiers/checks and related source descriptions appear in the Phase 10/11 guides, white-paper 02, and the historical Phase 10/11 prompts. Related guidance also appears in benchmark summaries. The private values are not repeated here. Public GitHub `main` at `b16060d` already contains the Phase 10/11 material; local HEAD is five commits ahead. A HEAD-only edit would not remove the existing public history. Inventory/reference files: `docs/10-configurable-document-directory.md`, `docs/11-heading-aware-chunking.md`, `docs/whitepapers/02-document-structure-and-chunking-strategy.md`, `prompts/10-configurable-document-directory.md`, `prompts/11-heading-aware-chunking.md` and related benchmark evidence.
- The repository's prior sanitization claims were too broad. Phase 16 corrected the current README, Phase 12 guide and white-paper 02 wording and added privacy limitations to the Phase 10/11 guides and prompt index. Broader "private paths/query text are not published" statements in Papers 03/04 and chart footers are file-specific claims, not a repository-wide sanitization guarantee, because the P1 details occur elsewhere. The historical material itself was **not deleted** and Git history was **not rewritten**.
- **P2 — Medium.** The private collection's name, an exact source fingerprint/source-tree revision and commit timestamp, and exact identifier-check outcomes remain in tracked benchmark/acceptance JSON and review text. The collection name appears in roughly 27 tracked files, including tests and dataset disclaimers. The raw acceptance JSONs otherwise passed path/query-text scans. The owner must confirm whether this metadata was approved for public release.
- **P3 — Low.** All 40 baseline commits use one personal author email; three commit messages mention private acceptance. The repository is already public. No value is reproduced here. Rewriting public history requires explicit owner authorization.
- **Verified clean in the scan:** no credential, API-key, token, private-key or password patterns; no private IPs or internal hostnames in tracked text or the reviewed 40-commit history; no real environment file ever tracked (only the documented example env file); no model weights, model cache, build outputs or generated application indexes tracked; the four screenshots show synthetic data and have no PNG metadata; sanitized logs contain no private paths; the two Word documents have library-default author/company metadata. Ignored local artifacts and the owner's model cache were not altered. These are regex/git-grep findings, not proof of absence.

### `.gitignore` and current-tree corrections

- Added generic `*.env` coverage with explicit example-env exceptions, plus `.npmrc`, `.netrc`, `.pypirc`, `.docker/config.json`, `.ssh`, PKCS/Java key formats, logs, coverage, OS/editor artifacts, Playwright blob reports, Turbo caches and additional model/export extensions.
- The tracked `backend/document-source.example.env` remains intentionally tracked; a real `document-source.env` is now ignored.
- Unused Next.js/Vercel starter SVGs were removed. The Next.js starter `favicon.ico` remains and is discussed below.
- No secrets were printed, no credentials rotated, no private data deleted and no history rewritten.

## 2. Dataset provenance

- `datasets/manufacturing/` is the original synthetic manufacturing collection and authored labels.
- `datasets/chunking/` contains original fictional educational documents and authored queries/labels. The four dataset READMEs describe fictional/original authorship; no external dataset URL or contact data was found.
- No per-dataset license statement exists. The root MIT License is the only repository-level grant. A separate license statement for a Hugging Face dataset release is an owner decision.
- Private acceptance inputs are not distributed as a source tree. Historical summaries retain private source metadata (P1/P2). The private acceptance is not fully reproducible from public inputs.

## 3. Model and tokenizer licensing

- `sentence-transformers/all-MiniLM-L6-v2` is pinned at revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`. The Hugging Face API/model card at that revision declares **Apache-2.0**. The base MiniLM model card currently reports MIT. No standalone LICENSE/NOTICE was found in the pinned model tree; the model card and base terms should be re-checked before redistribution.
- Model weights are **not committed**; the project downloads them at runtime. The repository contains small model-derived fixture vectors. Downloading locally differs from redistributing the weights, tokenizer files or a packaged model; the latter may require Apache-2.0/NOTICE material and other base-model terms.
- The tokenizer/config files are not tracked; the tutorial creates an isolated cache. The pinned revision and model-card license are recorded in the repository.

## 4. Dependency and attribution licensing

- Root `LICENSE` is MIT. [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md) now summarizes direct Rust/npm/Python libraries, model/tokenizer provenance, dataset scope, Next.js starter assets and remaining owner/legal decisions. `backend/Cargo.toml` and the frontend package now declare `MIT`; the frontend package remains `private`.
- `cargo metadata --locked` resolves 291 Rust packages (all except the project package carry license metadata). `package-lock.json` has 515 dependencies with license metadata; `requirements-lock.txt` has 47 exact pins matching the reviewed environment. Most direct and transitive licenses are MIT/Apache-2.0/BSD/ISC.
- No GPL/AGPL package license was identified in the audited Rust/npm/Python metadata. The Python `scipy`/`torch` wheels include additional bundled notices (including GCC runtime components under their own terms); a source repository does not itself redistribute those wheels. Attribution/copyleft-sensitive transitive entries include Rust MPL-2.0 (`option-ext`), target-specific dual-licensed `r-efi`, npm optional LGPL-3.0-or-later native packages, dev MPL-2.0 `axe-core`/`lightningcss`, CC-BY-4.0 `caniuse-lite`, and Python `tqdm` MPL-2.0 AND MIT.
- No third-party source code was found vendored except the Next.js starter assets. The five unused starter SVGs were removed. The `app/favicon.ico` is the Next.js starter "N" artwork; its provenance and trademark/attribution treatment are not independently cleared. The owner should replace it or obtain a licensing/trademark determination.
- If binaries, containers, model bundles or a Space are distributed, additional license texts/notices and MPL/LGPL/CC-BY/source-provision obligations may apply. This is a metadata-based review, not legal advice.

## 5. Advisory review

| Ecosystem | Tool / result | Notes |
|---|---|---|
| Rust baseline | `cargo audit` with cargo-audit 0.23.0 | Three direct `serde_json 1.0.149` advisories: RUSTSEC-2026-0649, -0650, -0659. Two unmaintained transitive warnings (`number_prefix 0.4.0`, `paste 1.0.15`). |
| Rust after Phase 16 | `cargo audit` after a targeted patch to `serde_json 1.0.157` | **0 vulnerabilities**; the same two unmaintained warnings remain. `serde_json` was a direct pinned dependency; the patch was minimal and verified by the final suite. No automatic blanket upgrade was run. |
| npm | `npm audit` with npm 12.1.0 | **0 vulnerabilities** across 515 dependencies. `npm ci` reports a peer warning from `eslint@10` versus nested `eslint-plugin-react` (`^9.7`); lint passes. |
| Python | `uvx --from pip-audit pip-audit --path reference-python/.venv/lib/python3.14/site-packages` | **0 vulnerabilities** across 47 lock-matching packages. The direct `-r requirements-lock.txt` audit failed because `torch==2.15.0+cpu` is not on PyPI without the documented CPU index; the installed-venv fallback exactly matches the lock. pip-audit was not preinstalled. |

The residual Rust warnings are informational; no fixed upgrade is available. The npm peer warning is a dependency-compatibility limitation, not a failed build or audit finding. The Python audit was a lock-equivalent venv fallback. The local loopback operating model reduces but does not eliminate applicability of a future dependency issue.

## 6. Residual risks and owner review requirements

**Blockers / owner decisions:**

1. **P1 privacy disclosure.** Confirm authorization for the historical private-collection details or explicitly approve a remediation plan. The repository is already public; removing content from current HEAD does not remove history. Do not rewrite history or delete evidence without explicit authorization.
2. **P2 private-collection identity/metadata** in benchmarks/tests/readmes: confirm intended publication or plan a sanitization.
3. **P3 commit metadata.** The public history contains one personal author email and three private-acceptance references. Decide whether that is acceptable; history rewrites require explicit approval.
4. **Licensing/ownership:** confirm authority to MIT-license all code, docs, data and AI-assisted material; confirm dataset originality and a separate dataset license if released; decide Next.js favicon/brand treatment; confirm model/tokenizer/base-model terms and any redistribution obligations. Add notices if weights/binaries/containers/Space are distributed.
5. **Dependency exceptions:** accept the two unmaintained transitive Rust crates and the npm peer warning, or authorize a compatible resolution later. No auto-upgrade was performed.
6. **Release approval:** decide whether to publish/announce, create a release or tag, change visibility or deploy. Phase 16 did none of these.

**Documented limitations:** regex/git-grep rather than dedicated secret scanning; no exploit testing; license review from package/model metadata rather than full license texts or counsel; RustSec provides no CVSS; platform-specific native dependency variants; no legal certification.

**Conclusion:** Local educational use can proceed. Public-source/release readiness is **BLOCKED** by P1 until the owner makes the privacy/history decision; license and dependency decisions must also be closed. The repository's existing public state is a fact recorded here, not an authorization to expand publication.
