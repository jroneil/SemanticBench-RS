# Proposed Phase 15A remediation — not authorized

Packages are independently reviewable and may be sequenced after owner approval. Preserve the historical prompt and benchmark records.

| Package | Findings and scope | Dependencies / expected areas | Acceptance and regression verification | Effort / owner decisions |
|---|---|---|---|---|
| A: safe local frontend | SB-AUD-003: implement and document an explicit loopback default for dev and production startup; explain proxy and cache exposure. | Frontend scripts/configuration, README, run/configuration guides; no dependency on other packages. | Inspect actual dev and production listeners, prove normal 48/48 demonstration and browser/API tests, and document the security boundary. | Small–moderate; owner approves binding and intended network scope. **Publication blocker.** |
| B: identifier boundaries | SB-AUD-001: document or revise Unicode adjacency handling according to chosen policy. | Hybrid extractor, tests and identifier docs if changed; independent of A. | Cover adjacent Unicode letters, near identifiers, multiple constraints, missing and context-only references; rerun hybrid tests. | Small; owner chooses semantics. |
| C: tutorial commands | SB-AUD-006: make directory source/cache configuration explicit in each terminal and document safe cache inspection. | Chapter 12 and related guide if needed; independent of A/B. | Execute documented commands in clean shells against a temporary public collection; verify selected cache and rebuild and avoid unsafe removal. | Small; no architecture decision expected. |
| D: navigation and architecture diagram | SB-AUD-004/005: correct handoff anchors and distinguish model from directory index cache nodes. | README, implementation guide, Chapter 14, architecture diagram. | Anchor-aware link validation and rendered graph inspection; no source changes. | Small; no architecture decision expected. |
| E: historical education record | SB-AUD-002: preserve the missing original prompt and existing disclosure; optionally create a separate explicitly retrospective exercise. | Prompt index and optional new tutorial material; preserve user changes and historic records. | Clearly distinguish original missing record from any reconstruction; verify chronology and navigation. | Small; owner decides whether optional material is wanted. |

No package has been implemented or approved. Future experiments with independent labels, fresh model downloads, portability and controlled deployment are separate research or release decisions.
