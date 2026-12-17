# Phase 16A privacy remediation

**Starting revision:** `4212cf20e5ab9298c3fbee2ac9267fd3c09783a1` (`main`), clean working tree.  
**Date:** 2026-12-17  
**Owner authorization:** The private document collection belongs to the product owner and originated in the owner's personal development environment. The owner authorized removal and sanitization of private project references from the current repository while preserving educational value, research integrity and historical measurements.  
**Scope:** current-tree remediation only. No Git history was rewritten, no remote was changed, no private source documents were modified, and no application feature/retrieval/model change was made.

## Private-information categories found

The Phase 16 privacy review's P1/P2/P3 findings were re-inventoried across tracked documentation, historical prompts, white papers, benchmark JSON/CSV-like artifacts, chart inputs/generators/SVGs, tests, source comments and documentation indexes.

| Category | Current-tree treatment |
|---|---|
| Private project/collection name | Replaced throughout the current tree with generic labels (`private development collection`) or the generic dataset id `private-docs`. |
| Private source paths and filenames | Replaced with `<private-collection>/PRIVATE-SOURCE-001` … `PRIVATE-SOURCE-012` placeholders in the historical acceptance records and prompts. |
| Private search queries in private acceptance records | Replaced with `PRIVATE-Q001` … `PRIVATE-Q006` in the private acceptance tables, prompts and private benchmark artifacts. |
| Private release/audit identifiers | Private identifier checks replaced with `PRIVATE-ID-001`/`PRIVATE-ID-002`; the public synthetic `CAL-002` negative control remains public. |
| Private section headings and source descriptions | Replaced with generic section/source labels; private business-specific case descriptions were removed from the private acceptance narrative while rank outcomes and conclusions were retained. |
| Private source metadata | Source fingerprint/revision/index-id values replaced with redaction sentinels; the private source commit timestamp was redacted. |
| Machine-specific paths | Owner repository path and temporary audit checkout paths replaced with `<project-root>`/`<temporary-checkout>`. |
| Personal commit metadata | Not present in the current tree; it remains in historical commits (P3) and is addressed only in the history assessment. |
| Public synthetic examples | Preserved. The public manufacturing/chunking/incremental query sets, labels and examples are separate authored public data and were not altered. |

## What changed

- Current documentation, historical prompts and research records now use anonymous private-collection labels. Public synthetic examples remain clearly distinguished from historical private-collection evidence.
- Source identifiers and paths were removed from tables, prose, prompts and chart/benchmark metadata; the historical measurements, ranks, aggregate counts, timing/storage observations and negative findings remain.
- The exact private source-tree identity was removed from current benchmark metadata; aggregate counts, cache sizes, timings, ranks and pass/fail conclusions remain.
- Private identifiers were replaced; the public synthetic negative-control identifier and its behavior were retained.
- Machine-specific verification paths were replaced with placeholders.
- Current sanitization claims and publication statements were corrected to distinguish **current tree**, **historical Git history**, public synthetic data and historical private-collection evidence.
- A Phase 16A prompt was preserved; the prompt index and current navigation were updated.
- No public dataset, label, retrieval algorithm, model, index format, incremental algorithm, historical measurement or private source tree was modified. No current private source documents exist in the repository.

## Research-integrity handling

- The public reproducible experiments remain the source for public numerical claims and the normal quick-start.
- Historical private-collection evidence remains identified as historical/private and not independently reproducible; it is not presented as a public benchmark or as if the original private queries were synthetic.
- Private query text in historical acceptance tables is now `PRIVATE-Q001` … `PRIVATE-Q006`. Two of the six historical private query strings also occur in the separately authored public synthetic dataset and public benchmark contexts; those public occurrences were preserved. The overlap does not restore the private source association. The four private-only query strings were removed/replaced in private acceptance records.
- Private source descriptions and section headings were anonymized, not replaced with fabricated measurements. Aggregate measurements and rank conclusions are preserved.
- The private collection itself was not edited, copied or redistributed. The owner's actual private directories were not modified.
- No new report repeats the private literal values; the reports use categories and redaction labels.

## Current-tree vs history

The **current tree** has been sanitized as described. **Historical Git commits still contain the prior private references**, including the private project name, source paths, query text, identifiers and source metadata. A current-tree commit cannot remove existing public history. The separate [history assessment](PHASE-16A-HISTORY-ASSESSMENT.md) records the affected commits/paths, tests a disposable mirror approach, and enumerates the owner authorization needed before any rewrite/force-push.

## License and dependency closeout

- Root MIT license preserved; model card Apache-2.0 (base MiniLM card currently MIT) and third-party notices retained from Phase 16.
- No new application dependency and no unnecessary dependency upgrade was introduced. The Phase 16 targeted `serde_json` 1.0.157 security patch remains.
- Remaining dependency warnings and owner/legal decisions are recorded in [Phase 16A release readiness](PHASE-16A-RELEASE-READINESS.md); no legal certification is claimed.
- The public synthetic dataset provenance and the private-collection non-distribution are distinct and remain documented.

## Verification and remaining work

Current-tree privacy inspection, public example/retrieval checks, research arithmetic, documentation validation, Mermaid diagrams and the final regression are recorded in [Phase 16A verification results](PHASE-16A-VERIFICATION-RESULTS.md). History remediation is not complete; see [Phase 16A history assessment](PHASE-16A-HISTORY-ASSESSMENT.md) and [release readiness](PHASE-16A-RELEASE-READINESS.md).

DeepSeek performed the remediation and self-verification. This is not a legal certification or a history rewrite authorization. Publication remains subject to product-owner approval.
