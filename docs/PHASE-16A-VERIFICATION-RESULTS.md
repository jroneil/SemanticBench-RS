# Phase 16A verification results

**Starting revision:** `4212cf20e5ab9298c3fbee2ac9267fd3c09783a1` (`main`), clean working tree.  
**Date:** 2026-12-17  
**Result:** Current-tree sanitation verified; public examples and research arithmetic pass. **Historical Git disclosure remains separately blocked.**

## Current-tree privacy scan

- Private project/collection names and aliases: **0** occurrences (including aliases found during inspection).
- Private source paths/filenames: **0** occurrences.
- Private release/audit identifiers: **0** occurrences.
- Source fingerprint/revision/index-ID values and private source-tree commit timestamps: **0** occurrences.
- Machine-specific owner checkout/temporary audit paths: **0** occurrences.
- Private Q labels in private acceptance artifacts: **0** remaining; private benchmark/chart labels use `PRIVATE-Q001..PRIVATE-Q006`.
- Private source paths in history-bearing acceptance/benchmark records are placeholders (`<private-collection>/PRIVATE-SOURCE-###`); private source metadata is redacted; aggregate measurements remain.
- The private project name was present in 45 HEAD files / 47 history paths at baseline. The current tree now has 0.
- **Public-data overlap:** two of the six historical private query strings also occur in the separately authored public synthetic dataset and public benchmark contexts. Those public occurrences were deliberately preserved; four private-only query strings are absent. Public datasets and public query contexts were not modified.
- Generic manufacturing vocabulary (e.g., receipt, inspection, stock count, recovery, roles) that also appears in the public synthetic corpus remains in public and some anonymized historical narrative. Private project names, source paths, identifier checks, source metadata and private-specific associations were removed. This residual generic vocabulary is not a private project identifier.
- No new private literal values were added to the four Phase 16A reports.

## Regression results

| Check | Command / context | Result |
|---|---|---|
| Rust formatting | `cargo fmt --manifest-path backend/Cargo.toml --check` | Exit 0 |
| Rust static analysis | `cargo clippy --release --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings` | Exit 0 |
| Rust release suite | `cargo test --release --manifest-path backend/Cargo.toml --locked --offline` | Exit 0; **85 passed** |
| Python reference | `reference-python/.venv/bin/python -m unittest discover -s reference-python -p 'test_*.py'` | Exit 0; **4 passed** |
| Public educational examples | `simple_hybrid`, `simple_directory`, `simple_contextual_enrichment` | All exit 0; source-only exact-identifier behavior and context-only distinction preserved |
| Research arithmetic | `python3 docs/audit/recalculate-research.py` | Exit 0; Paper 02/03/04/05 assertions passed |
| Frontend typecheck/lint | `npm run typecheck`, `npm run lint` | Exit 0 |
| Frontend fixture/unit | `TEST_BASE_URL=http://127.0.0.1:3000 npm run test:fixtures` | Exit 0; **12 passed** |
| Frontend integration | `TEST_BASE_URL=http://127.0.0.1:3000` with temporary backend `127.0.0.1:18080` | Exit 0; **2 passed** |
| Charts | Regenerated all Paper 00/02/03/04/05 chart scripts after sanitization | All exit 0; private charts use PRIVATE-Q labels |
| Normal app | `127.0.0.1:8080` backend / `127.0.0.1:3000` frontend | Synthetic 48/48, proxy health/info and representative retrieval available |

The Rust/Python/frontend counts match the Phase 15B/16 baseline (85/4/12/2). Repeated clean-room and normal-app executions are not double-counted. Build/typecheck/lint were run after current-tree edits; the app source and retrieval/model behavior were not changed.

## Documentation and charts

- Current-tree documentation links and anchors were rechecked after the Phase 16A records: **173 Markdown files**, **0 broken relative links**, **0 broken anchors**.
- All 12 Mermaid diagrams rendered with `@mermaid-js/mermaid-cli` 11.12.0 and Chrome (0 failures) in the Phase 16/16A validation, including the architecture cache distinction.
- The private contextual chart and persistence chart were regenerated from sanitized inputs; their private labels use PRIVATE-Q identifiers. The public charts/data remained public.
- The public README screenshot section remains synthetic-data-only.
- Five unused Next.js starter SVGs remain removed and the Next.js favicon owner/legal decision remains open.

## Historical verification (separate)

The original 42-commit history still contains private names, source paths, queries, identifiers, source metadata, machine paths and the personal email. A disposable mirror test showed that a filtered rewrite can remove the identified literals while preserving 42 commits, tags and 332 identical tracked paths; it used a generic email and did not touch the original. See [history assessment](PHASE-16A-HISTORY-ASSESSMENT.md). **Historical disclosure is not resolved.**

## Failed, blocked and limited checks

- **History rewrite:** not performed by design; no force-push, branch/tag deletion, remote modification or visibility change.
- **Personal email:** remains in all 42 original commits (P3); owner decision required.
- **License/legal:** ownership/MIT authority, dataset license, model redistribution, Next.js favicon/brand and MPL/LGPL/CC-BY notice obligations remain owner/legal decisions. No legal certification.
- **Dependency warnings:** two unmaintained Rust transitive crates, npm `eslint@10` peer warning and python pip-audit CPU-index fallback remain documented; no new upgrade.
- **Fresh checkout:** performed after the Phase 16A commit on the final committed revision and recorded in the completion report.
- **Scan limitation:** literal/regex inspection, not proof of absence; binaries, GitHub issues/PRs/wiki, package artifacts, external copies and old GitHub object caches were not exhaustively checked. Generic business vocabulary remains as noted.
- **No public datasets, labels, measurements, model/retrieval behavior or private source documents were modified.** No private source directory was accessed.

## Current-tree vs historical conclusion

The current tree passes the privacy/regression checks and is suitable for **local educational use**. Public source release remains **BLOCKED on the historical private-reference decision**, not on current-tree literals. The owner must authorize filtered-history remediation with backups/force-push coordination or accept the historical exposure. Publication, push, tag, release and remote changes were not performed.
