# Release checklist — product owner

This is the remaining product-owner action list before a formal public source release or announcement. Phase 16A sanitized the current tree; it did not publish, push, tag, create a release, change visibility, rewrite history or upload data/models. The repository is already public on GitHub, and historical commits still contain private references. See [Phase 16 publication readiness](docs/PHASE-16-PUBLICATION-READINESS.md).

## Must resolve before a formal release

- [ ] **P1 privacy disclosure (High, blocker).** The current tree has been sanitized (see [Phase 16A remediation](docs/PHASE-16A-PRIVACY-REMEDIATION.md)), but private references remain in existing public Git history. The owner must decide whether to authorize filtered-history remediation or accept the historical exposure. Do not rewrite history or delete historical evidence without explicit authorization.
- [ ] **P2 private collection metadata.** The current tree now uses anonymous collection labels and redacted metadata; confirm this satisfies the owner. Historical commits still retain the former metadata.
- [ ] **P3 commit metadata.** Decide whether the personal author email and historical private-acceptance references in existing public history are acceptable or require history remediation.
- [ ] **License/ownership.** Confirm MIT licensing authority for code/docs/data/AI-assisted material; confirm no employer/client restriction; choose a dataset license for a Hugging Face dataset; verify model/tokenizer/base-model terms.
- [ ] **Brand assets.** Replace or clear the Next.js starter `favicon.ico`; confirm no unlicensed brand assets remain.
- [ ] **Redistribution mode.** If distributing binaries, containers, weights or a Space, add applicable license texts/notices and verify MPL/LGPL/CC-BY/source-provision obligations.
- [ ] **Dependency exceptions.** Accept the two unmaintained transitive Rust crates and the npm `eslint@10` peer warning, or authorize a later compatible resolution. No force upgrade was applied.
- [ ] **Release approval.** Decide whether to announce the already-public repository, create a release/tag/version, change visibility or deploy. No release version was assigned.

## Release content checks

- [ ] Review this Phase 16 diff and the full history intended for publication.
- [ ] Re-run formatting, Clippy, Rust/Python/frontend tests, advisories and documentation validation if any files change after this preparation.
- [ ] Confirm the draft [release notes](RELEASE-NOTES.md) and [third-party notices](THIRD_PARTY_NOTICES.md) are approved.
- [ ] Confirm the root README, tutorial, audit/Phase 16 records and release notes agree on scope, limitations and private-data status.
- [ ] Confirm the normal local app remains the loopback, unauthenticated, synthetic-default demonstration; do not represent it as production-secure or publicly deployable.
- [ ] Do not create external resources, upload models/datasets or publish without explicit product-owner approval.

## Operational reminder

Keep private documents outside this repository. Caches and persisted indexes contain source text and embeddings. The supported configuration is loopback. Explicit network exposure requires separate review.
