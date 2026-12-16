# Phase 15 independent audit

The audit concerns committed revision `b16060d` and does not authorize remediation or publication. The product-owner-modified Phase 09 prompt in the working tree was preserved and excluded from the audit commit.

- [Independent audit](PHASE-15-INDEPENDENT-AUDIT.md): scope, architecture, correctness, security, research and release assessment.
- [Findings register](AUDIT-FINDINGS-REGISTER.md): severity, evidence, reproduction and proposed acceptance criteria.
- [Verification results](AUDIT-VERIFICATION-RESULTS.md): commands, observed failures and passing reruns, environment and limits.
- [Research claims](RESEARCH-CLAIMS-VERIFICATION.md): traceability and independent calculations against recorded evidence.
- [Educational coverage](EDUCATIONAL-COVERAGE-MATRIX.md): chapter, paper and learning-path review.
- [Publication readiness](PUBLICATION-READINESS.md): conditional release decision and blocker.
- [Proposed Phase 15A](PHASE-15A-PROPOSED-REMEDIATION.md): work packages, not approval to implement them.
- [Lifecycle test](lifecycle-check.py), [cache adversarial test](persistence-adversarial.py), [identifier/BM25 example](identifier-bm25-check.rs) and [research recalculation](recalculate-research.py): sanitized independent experiments.

Historical evidence and newly executed checks are distinguished throughout. Checks have limited input and environment coverage; absence of a finding is not proof of security or universal correctness.
