# Phase 15 independent audit

The original audit concerns committed revision `b16060d` and did not itself authorize remediation or publication. The product owner subsequently authorized Phase 15A. The product-owner-modified Phase 09 prompt in the working tree was preserved and excluded from the audit commit; it is now part of the Phase 15A record as restored content. The original findings and severities remain unchanged.

- [Independent audit](PHASE-15-INDEPENDENT-AUDIT.md): scope, architecture, correctness, security, research and release assessment.
- [Findings register](AUDIT-FINDINGS-REGISTER.md): severity, evidence, reproduction and proposed acceptance criteria.
- [Verification results](AUDIT-VERIFICATION-RESULTS.md): commands, observed failures and passing reruns, environment and limits.
- [Research claims](RESEARCH-CLAIMS-VERIFICATION.md): traceability and independent calculations against recorded evidence.
- [Educational coverage](EDUCATIONAL-COVERAGE-MATRIX.md): chapter, paper and learning-path review.
- [Publication readiness](PUBLICATION-READINESS.md): conditional release decision and blocker.
- [Proposed Phase 15A](PHASE-15A-PROPOSED-REMEDIATION.md): work packages, not approval to implement them.
- [Lifecycle test](lifecycle-check.py), [cache adversarial test](persistence-adversarial.py), [identifier/BM25 example](identifier-bm25-check.rs) and [research recalculation](recalculate-research.py): sanitized independent experiments.

Historical evidence and newly executed checks are distinguished throughout. Checks have limited input and environment coverage; absence of a finding is not proof of security or universal correctness.

## Phase 15A remediation (separate from the independent audit)

The product owner approved remediation of the six findings after the audit. The independent audit concluded; Phase 15B independently verified the remediation. The Phase 15A records are separate from and do not replace the original audit:

- [Phase 15A finding dispositions](PHASE-15A-FINDING-DISPOSITIONS.md): status `Remediated — pending independent verification`; original and product-owner severities, changed files, evidence and Phase 15B checks.
- [Phase 15A verification results](PHASE-15A-VERIFICATION-RESULTS.md): commands, actual counts, listener evidence, clean-shell instructions and limitations.
- [Phase 15A remediation closeout](PHASE-15A-REMEDIATION-CLOSEOUT.md): approved scope, product-owner decisions, educational improvements, historical preservation and Phase 15B handoff.

SB-AUD-003 remains **High** in the original audit; the product owner separately classifies it **Medium** for the intended local educational/experimental environment, with the rationale recorded in the dispositions. SB-AUD-002 distinguishes prompt availability from historical provenance. DeepSeek's implementation verification is not independent audit closure.

## Phase 15B independent verification

- [Independent verification](PHASE-15B-INDEPENDENT-VERIFICATION.md)
- [Finding closure](PHASE-15B-FINDING-CLOSURE.md)
- [Verification results](PHASE-15B-VERIFICATION-RESULTS.md)
- [Publication readiness](PHASE-15B-PUBLICATION-READINESS.md)

## Phase 16 publication preparation (separate from the audit)

The audit and all six finding dispositions are closed with the documented limitations. Phase 16 is the owner-authorized publication preparation phase; it is not an audit re-run. The [Phase 16 publication readiness](../PHASE-16-PUBLICATION-READINESS.md), [verification results](../PHASE-16-VERIFICATION-RESULTS.md), [clean-install verification](../PHASE-16-CLEAN-INSTALL-VERIFICATION.md), [educational acceptance](../PHASE-16-EDUCATIONAL-ACCEPTANCE.md) and [privacy/license review](../PHASE-16-PRIVACY-AND-LICENSE-REVIEW.md) are separate records. It records a High publication privacy blocker pending owner/legal decisions. Publication itself remains subject to product-owner approval.

## Phase 16A privacy remediation (separate from the audit)

Phase 16A sanitized current-tree private references after the owner authorized removal and sanitization. It records a [privacy remediation](../PHASE-16A-PRIVACY-REMEDIATION.md), [history assessment](../PHASE-16A-HISTORY-ASSESSMENT.md), [verification results](../PHASE-16A-VERIFICATION-RESULTS.md) and [release readiness](../PHASE-16A-RELEASE-READINESS.md). Historical Git commits still retain prior private references; the original audit findings and all six finding closures remain historical records.
