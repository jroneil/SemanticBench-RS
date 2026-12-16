# Third-party notices and provenance

**Scope.** This document summarizes third-party components, the pinned model and dataset provenance for SemanticBench-RS. It is a good-faith attribution summary, not legal advice or a complete license-text audit. The repository's original code and original educational data are released under the root [MIT License](LICENSE); that grant does not replace the terms of third-party components.

## Model and tokenizer

| Item | Provenance | License / status |
|---|---|---|
| `sentence-transformers/all-MiniLM-L6-v2` | Hugging Face model repository at revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41` | Model card declares **Apache-2.0**. The base MiniLM model card currently reports MIT. The model card and license should be re-checked before redistribution. |
| Tokenizer and configuration | Downloadable model repository files (`tokenizer.json`, `config.json`, model card) at the pinned revision | The model card's Apache-2.0 declaration and the underlying tokenizer license apply; the project does not vendor these files. |
| Model weights | Downloaded at run time by `hf-hub` or `sentence-transformers` | **Not committed** to this repository and not redistributed by the source tree. The repository contains only small derived fixture vectors. |
| `sentence-transformers` | Python reference library | Apache-2.0. |

The tutorial downloads model weights rather than redistributing them. A different distribution method (container image, archive, hosted service or bundled model) may require including the Apache-2.0 text, a NOTICE where applicable, and other corresponding material. This source repository does not claim to satisfy obligations for a binary, container or hosted-model distribution.

## Original data and images

- **Synthetic manufacturing collection:** original, fictional educational documents and authored relevance labels under `datasets/manufacturing/`, covered by the root MIT License. The labels are authored and are not an independent annotation study.
- **Public chunking collection:** original, fictional Pemberton/ForgeLogic-style educational documents under `datasets/chunking/`; covered by the root MIT License except where a dataset README states otherwise.
- **Screenshots and diagrams:** project screenshots under `docs/screenshots/` and generated Mermaid/chart material are original or rendered from the project's own code and synthetic data.
- **Private acceptance material:** not distributed as a source tree. Historical records retain some private-collection metadata; the [Phase 16 privacy review](docs/PHASE-16-PRIVACY-AND-LICENSE-REVIEW.md) treats that disclosure as a publication blocker pending owner review. No private source tree is redistributed.

The four dataset READMEs describe fictional/original authorship and scope. The root MIT License is the only repository-level dataset grant; an explicit separate dataset license has not been chosen. That choice is a product-owner decision before a Hugging Face dataset release.

## Rust dependencies

Direct dependencies are pinned in [`backend/Cargo.toml`](backend/Cargo.toml) and locked in [`backend/Cargo.lock`](backend/Cargo.lock). `cargo metadata --locked` reports 291 resolved packages; all packages except the project package carry license metadata. The direct dependencies are:

| Crate | Version | Declared license |
|---|---|---|
| `candle-core` | 0.11.1 | MIT OR Apache-2.0 |
| `candle-nn` | 0.11.1 | MIT OR Apache-2.0 |
| `candle-transformers` | 0.11.1 | MIT OR Apache-2.0 |
| `hf-hub` | 0.4.3 | Apache-2.0 |
| `tokenizers` | 0.22.2 | Apache-2.0 |
| `serde` | 1.0.228 | MIT OR Apache-2.0 |
| `serde_json` | 1.0.157 | MIT OR Apache-2.0 |
| `sha2` | 0.10.9 | MIT OR Apache-2.0 |
| `axum` | 0.8.9 | MIT |
| `tokio` | 1.54.2 | MIT |
| `pulldown-cmark` | 0.13.6 | MIT |
| `tower` (dev) | 0.5.3 | MIT |
| `http-body-util` (dev) | 0.1.3 | MIT |

The dependency graph also contains transitively licensed crates, including MPL-2.0 entries (`option-ext` via `hf-hub`) and dual-licensed target-specific `r-efi`. No GPL or AGPL package license was identified in the audited metadata. The full resolution and checksums are in `Cargo.lock`.

## Python reference dependencies

The reference environment is pinned by [`reference-python/requirements-lock.txt`](reference-python/requirements-lock.txt) (47 exact pins). The main libraries used by the reference are:

| Library | Version | Declared license / note |
|---|---|---|
| `sentence-transformers` | 6.3.0 | Apache-2.0 |
| `transformers` | 5.27.1 | Apache-2.0 |
| `tokenizers` | 0.23.3 | Apache-2.0 |
| `huggingface-hub` | 2.7.0 | Apache-2.0 |
| `safetensors` | 0.8.0 | Apache-2.0 |
| `torch` | 2.15.0+cpu | Composite Apache/BSD/BSL/ISC/MIT/Zlib notices reported by the installed distribution |
| `numpy` | 2.5.5 | BSD-3-Clause plus additional bundled notices |
| `scikit-learn` | 1.10.0 | BSD-3-Clause |
| `scipy` | 1.18.1 | BSD-3-Clause; wheels bundle OpenBLAS/LAPACK and GCC runtime components under their own notices |
| `tqdm` | 4.70.1 | MPL-2.0 AND MIT |

The Python environment is optional, local and not tracked. The exact lockfile is authoritative for versions. The installed distributions carry their own license files; Python wheel/binary redistribution may require additional notices that the source repository does not itself distribute.

## Node.js frontend dependencies

Direct dependencies are pinned in [`frontend/semanticbench-ui/package.json`](frontend/semanticbench-ui/package.json) and [`package-lock.json`](frontend/semanticbench-ui/package-lock.json) (515 dependencies with license metadata). The direct packages are:

| Package | Version | Declared license |
|---|---|---|
| `next` | 16.5.1 | MIT |
| `react` | 19.3.1 | MIT |
| `react-dom` | 19.3.1 | MIT |
| `react-markdown` | 10.1.0 | MIT |
| `tailwindcss` | 4.3.3 | MIT |
| `@tailwindcss/turbopack` | 4.3.3 | MIT |
| `@playwright/test` (dev) | 1.66.0 | Apache-2.0 |
| `eslint` (dev) | 10.17.0 | MIT |
| `eslint-config-next` (dev) | 16.5.1 | MIT |
| `typescript` (dev) | 5.9.3 | Apache-2.0 |
| `@types/node` (dev) | 20.19.43 | MIT |
| `@types/react` (dev) | 19.3.3 | MIT |
| `@types/react-dom` (dev) | 19.3.0 | MIT |

The reduced tree contains transitive entries under MPL-2.0, LGPL-3.0-or-later and CC-BY-4.0. The exact graph is in `package-lock.json`. The audit found no GPL or AGPL package license in the metadata. Installation of optional native packages can vary by platform.

## Next.js starter assets and branding

The Next.js starter's unused `next.svg`, `vercel.svg`, `file.svg`, `globe.svg` and `window.svg` assets were removed during Phase 16. The application favicon [`app/favicon.ico`](frontend/semanticbench-ui/app/favicon.ico) is the Next.js "N" artwork from the starter; its provenance and any trademark/attribution treatment have not been independently cleared. The product owner should replace it with project-owned artwork or obtain an explicit licensing/trademark determination before a formal release. This is not a legal certification.

## Owner and legal review still required

- Confirm authority to license the repository, documentation, datasets and AI-assisted material under MIT, and confirm no employer/client or third-party restriction applies.
- Confirm the private-collection use and the historical privacy disclosures; do not rewrite public history without explicit owner authorization.
- Decide whether the Next.js favicon and any brand assets need replacement or licensing.
- Decide a separate license statement for a Hugging Face dataset release and verify dataset originality independently.
- If binaries, containers or model weights are distributed, include applicable license texts/notices and verify MPL/LGPL/CC-BY and model redistribution obligations.
- Re-check model, tokenizer, base-model and training-data terms at the pinned revision. This review is metadata-based and not a full legal audit.
