# Phase 16 publication readiness

> **Phase 16A update (2026-12-17).** The current tree has been sanitized; historical Git commits still retain private references. See [Phase 16A release readiness](PHASE-16A-RELEASE-READINESS.md). This file remains the Phase 16 historical decision.

**Decision date:** 2026-12-16  
**Prepared revision:** Phase 16 working tree on `c01a450fab482a559eff96827b6fa141a2880849`; commit prepared separately.  
**Decision:** Local educational use is ready. A formal public source release is **BLOCKED** by a confirmed privacy finding and pending product-owner/legal decisions. The repository is already public on GitHub; Phase 16 did not publish, push, tag, release, change visibility or upload anything.

## Final decisions by intended use

| Intended use | Decision | Supporting evidence |
|---|---|---|
| Local educational use | **READY** | Clean-room clone, fresh isolated model download, Rust build/start and synthetic retrieval, Python/Rust parity, frontend build/tests, loopback listeners, public directory/persistence/incremental/audit scripts. Normal app restored on 127.0.0.1:8080/3000. |
| Public GitHub source publication | **BLOCKED** | P1 High privacy disclosure in current public docs and existing public history; repo already public; owner authorization or a history/current-tree remediation decision required. Additional owner/legal decisions remain. |
| Tutorial completeness | **READY WITH DOCUMENTED LIMITATIONS** | Chapters 01–14 cover the sequence and link evidence; clean-room first-time walkthrough and chapter review completed. Limitations: Chapters 09–14 are guided studies, no chapter-07/09–14 tags, no numbered Paper 01, optional BGE/E5 models not implemented, private acceptance not fully reproducible. |
| Technical portfolio presentation | **READY WITH DOCUMENTED LIMITATIONS** | README explains the educational purpose, technologies, three paths, AI contribution, honest negative results, limits and local-only scope. P1 privacy and owner/legal questions must be disclosed/resolved before a formal release or broad promotion. |
| Experimental reproducibility | **READY WITH DOCUMENTED LIMITATIONS** | Public synthetic/chunking collections, labels, benchmark artifacts, calculations and scripts are available; clean-room scripts passed. Private acceptance is not reproducible from public inputs; labels are authored; historical timings are hardware-dependent; no historical measurement was replaced. |
| Privacy readiness | **BLOCKED** | P1 High private-collection details in current docs and public history; P2 Medium collection identity/metadata; P3 Low commit metadata. No history rewrite or evidence deletion was performed. |
| License readiness | **READY WITH DOCUMENTED LIMITATIONS** | MIT root license, Apache-2.0 pinned model card, dependency metadata and new third-party notices are documented. Owner/legal decisions remain: MIT authority, dataset license, model/tokenizer redistribution terms, Next.js favicon/brand treatment, and MPL/LGPL/CC-BY notices if distributing binaries/containers/weights. Not legal certification. |
| Dependency readiness | **READY WITH DOCUMENTED LIMITATIONS** | Direct `serde_json` advisories cleared by targeted 1.0.157 patch; final `cargo audit` 0 vulnerabilities, `npm audit` 0, Python installed-venv fallback 0 across 47 packages. Two unmaintained Rust transitive warnings, the npm `eslint@10` peer warning and the pip-audit CPU-index fallback remain documented. |

## Execution evidence

- [Clean-install verification](PHASE-16-CLEAN-INSTALL-VERIFICATION.md): isolation, first fresh model download, Rust/Python/Next.js setup, startup, browser operations, examples, directory/persistence workflows and failed-attempt resolution.
- [Verification results](PHASE-16-VERIFICATION-RESULTS.md): final 85 Rust + 4 Python + 12 frontend fixture + 2 integration tests (103 distinct), clean-room reruns, listeners, advisories and limitations.
- [Educational acceptance](PHASE-16-EDUCATIONAL-ACCEPTANCE.md): chapter-by-chapter review, three learning paths and corrections.
- [Privacy and license review](PHASE-16-PRIVACY-AND-LICENSE-REVIEW.md): sanitized P1/P2/P3 findings, dataset/model/dependency licensing, advisories and owner decisions.
- [Third-party notices](../THIRD_PARTY_NOTICES.md), [release checklist](../RELEASE-CHECKLIST.md) and draft [release notes](../RELEASE-NOTES.md).

## Publication blockers and owner decisions

1. **P1 privacy blocker.** The current tree and existing public Git history contain private-collection query text, source paths, headings, identifiers and related descriptions. The repository is already public, so a HEAD-only edit cannot remove the historical exposure. The owner must either confirm authorization for those disclosures or explicitly authorize a remediation plan. Phase 16 did not rewrite history or delete historical evidence. Current-facing claims were corrected and warnings added.
2. **P2/P3 privacy decisions.** Confirm whether the private collection name, source fingerprint/revision/timestamps and the historical commit author metadata are approved for public release. History rewrites require explicit authorization.
3. **License/ownership decisions.** Confirm MIT licensing authority (including AI-assisted material and no employer/client restriction), choose a dataset license, decide the Next.js favicon/brand treatment, verify model/tokenizer redistribution terms and add notices if weights/binaries/containers/a Space are distributed.
4. **Dependency exceptions.** Accept the two unmaintained transitive Rust crates and the npm peer warning, or authorize a later compatible resolution. No force upgrade was performed.
5. **Release approval.** Decide whether to announce the already-public repository, create a release/tag/version, change visibility or deploy. No release version was assigned; Phase 16 did not publish or push.

## Explicit interpretation

The application is a local, unauthenticated educational system. It is not a production-secure or unrestricted public-network document service. The Phase 15 audit findings remain independently closed with documented limitations; Phase 16's P1 is a new publication-privacy finding, not a reversal of those findings. The clean-room and final suites demonstrate the code and public workflows, not the privacy, legal or historical-provenance questions.
