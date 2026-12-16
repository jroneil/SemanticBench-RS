# Phase 15A remediation closeout

**Status:** Phase 15A committed and self-verified; **pending independent Phase 15B verification**. This is not an independent audit closure.

**Starting revision:** `c24fff2557d59449c1f8d8e3f5efeb1baa64bb39` (`main`)  
**Phase 14 implementation revision:** `400dd96a938a706e64b30d5742788acdba23451f`  
**Independent audit:** concluded; original documents under `docs/audit/` preserved  
**Audit-remediation commits:** `a571157` (audit corrections), `8b874ac` (examples/tutorial), and the commit containing this closeout (evidence/reconciliation)  
**Ending revision:** the Phase 15A evidence/reconciliation commit containing this file; the final completion report records its hash.  
**Working tree after that commit:** clean

## Approved scope

The product owner authorized the six findings approved after the independent Phase 15 audit:

- SB-AUD-001 — Unicode-adjacent identifier boundaries (documentation and regression tests; no new matching semantics);
- SB-AUD-002 — Phase 09 prompt availability and current navigation, with honest provenance;
- SB-AUD-003 — explicit local frontend binding and security documentation;
- SB-AUD-004 — three broken Phase 15 handoff anchors;
- SB-AUD-005 — separate model and directory index cache nodes in the architecture diagram;
- SB-AUD-006 — Chapter 12 two-terminal environment reproducibility.

No additional audit findings were approved. No finding beyond the six was remediated.

## Product-owner decisions

- **PO-15A-01 — operating environment.** SemanticBench-RS is intended for local educational and experimental use. Public network deployment is outside the current project scope. Authentication, enterprise identity management and production infrastructure are not required.
- **PO-15A-02 — SB-AUD-003 severity.** The product owner classifies SB-AUD-003 as **Medium** for the intended local educational environment. Codex's original **High** classification and publication-blocker assessment are preserved in the historical audit. The rationale: the default collection is synthetic; the application is local; public network deployment is outside scope; no actual disclosure of private documents was demonstrated; directory mode can nevertheless contain sensitive information; correction is still required before educational publication.
- **PO-15A-03 — identifier semantics.** Preserve exact-identifier extraction behavior. Document the current Unicode adjacency policy and add regression tests. Do not introduce new identifier matching.
- **PO-15A-04 — Phase 09 prompt.** The product owner reports the missing prompt restored. Inspect and reconcile the prompt indexes. The restored text is present as product-owner-restored content. Its historical authenticity is **not** independently verified; this phase does not claim an authenticated original.
- **PO-15A-05 — educational improvements.** Add small standalone examples and focused tutorial improvements. Do not expand the integrated application's functional scope.

## Implementation summary

- **Local frontend binding.** `frontend/semanticbench-ui/package.json` now runs `next dev -H 127.0.0.1` and `next start -H 127.0.0.1`. The root README, frontend README, RUN, configuration, architecture, and Chapter 08 document loopback binding, the unauthenticated same-origin proxy, directory sensitivity and persisted-index sensitivity.
- **Identifier policy.** Existing extraction behavior is unchanged. The ASCII-segment/Unicode-adjacency policy is documented in the API reference, Phase 09 guide and Chapter 09. Two focused regression tests cover the requested identifiers, similar tokens, multiple identifiers, adjacency, double separators, missing identifiers and context-only evidence.
- **Phase 09 prompt.** The restored prompt file is committed as restored content. The prompt index, Phase 09 guide, Chapter 09, tutorial landing page, learning matrix and inventory distinguish current availability from the historical audit finding and do not claim verified historical provenance.
- **Anchors.** The three links now target the generated `#10-phase-15-audit-handoff` fragment. Current entry points also link the Phase 15 audit and Phase 15A records.
- **Caches.** The architecture Mermaid diagram uses separate `ModelCache` and `DirIndexCache` nodes, connects the model cache to inference/tokenizer use and the directory cache to validated loading of vectors, BM25 and identifier structures. The “Two caches, two lifecycles” explanation states their different contents and lifecycles.
- **Chapter 12.** Two-terminal instructions now explicitly export the complete directory environment in each shell, use an isolated temporary cache, inspect the intended entry, demonstrate cache-only, stop servers before rebuild, explain that a running server keeps its loaded generation, and warn against removing an active entry. The Phase 12 guide received the same environment and lifecycle clarification.
- **Examples and teaching.** Added `simple_hybrid`, `simple_directory` and `simple_contextual_enrichment`; Chapters 09, 10 and 13 now give the commands, expected output and the relationship to the full application/benchmarks. Chapters 05–07, 11 and 13 gained focused troubleshooting.
- **Preserved prompt history.** Added the Phase 15 independent audit, both continuation prompts and `15a` to the prompt index, identifying Codex as the independent Phase 15 auditor, DeepSeek as the Phase 15A remediation agent, the product owner as the approving authority and Phase 15B as pending independent verification. The continuation prompts are preserved only because their original contents are available.
- **Audit history.** Independent audit documents were not rewritten. New disposition, verification and closeout records are separate. The original findings, severities and evidence remain.

## Finding-by-finding outcome

| Finding | Original severity | Product-owner severity | Approved outcome | Proposed status |
|---|---|---|---|---|
| SB-AUD-001 | Low | Low | Unicode boundary documented; regression tests added; extraction semantics preserved | `Remediated — pending independent verification` |
| SB-AUD-002 | Low | Low | Prompt availability restored/inspected and indexed; historical provenance not independently verified | **Availability:** `Remediated — pending independent verification`; **provenance:** not independently verified |
| SB-AUD-003 | High | **Medium** | Explicit loopback frontend binding; local exposure documented; dev/prod/browser/listener verification | `Remediated — pending independent verification` |
| SB-AUD-004 | Low | Low | Three handoff anchors corrected; anchor-aware validation | `Remediated — pending independent verification` |
| SB-AUD-005 | Low | Low | Distinct model-cache and directory-cache nodes; lifecycle explanation | `Remediated — pending independent verification` |
| SB-AUD-006 | Medium | Medium | Two-clean-shell Chapter 12 lifecycle and environment instructions; executed | `Remediated — pending independent verification` |

No additional finding was approved. The original audit's High classification for SB-AUD-003 and its publication-blocker assessment remain in the historical record; the product-owner Medium classification is recorded separately. DeepSeek's implementation verification is not independent closure.

## Educational improvements

- `simple_hybrid`: no model; two ranked lists, RRF formula, deterministic tie-break, the real source-only `HybridIndex`, missing-identifier behavior and the distinction between fusion and identifier enforcement.
- `simple_directory`: no model; public fixture loading, supported types, exclusion behavior, relative paths, IDs, provenance, deterministic ordering and fingerprint change.
- `simple_contextual_enrichment`: tokenizer only, no embedding; original passage, heading hierarchy, semantic/BM25 inputs, budgets, source-grounded evidence and a parent-heading identifier that is not an exact source match.
- Chapters 09, 10 and 13 explain each example and its relation to the full benchmark/application. Chapters 05–07, 11 and 13 gained concise troubleshooting with links to the authoritative RUN guide.
- Two tutorial landing-page and learning-matrix updates make the examples discoverable.

## Test and verification summary

Full details, commands and evidence are in [PHASE-15A-VERIFICATION-RESULTS.md](PHASE-15A-VERIFICATION-RESULTS.md).

- Rust formatting: exit 0. Clippy with `-D warnings`: exit 0.
- Full Rust suite: **85 passed**; hybrid 5, parity 2, incremental 12.
- Python reference: **4 passed**.
- New examples: all three executed successfully.
- Frontend typecheck, lint and production build: exit 0.
- Frontend fixture/unit: **12 passed** on development and production. Real-backend integration: **2 passed** on development and production.
- Preserved Phase 15 scripts: identifier/BM25, lifecycle, persistence adversarial and research recalculation all exit 0. Lifecycle all 12 responses equal; persistence all adversarial checks passed; the independent scripts were not modified.
- Chapter 12 two clean shells: initial 10-document/69-passage index, cache-only load, inspect, explicit rebuild and cleanup verified. No ambient directory variables were relied on.
- Documentation: relative-link and anchor-aware validation results are recorded below and in the closeout commit.
- The original audit documents and the historical benchmark artifacts were not modified. The test-generated chapter-08 observation artifact and screenshots were restored to Git; no historical measurement was replaced.

## Listener verification

| Process | Binding |
|---|---|
| Development frontend | `127.0.0.1:13000` |
| Temporary synthetic backend | `127.0.0.1:18080` |
| Production frontend | `127.0.0.1:13000` |
| Restored normal backend | `127.0.0.1:8080` |
| Restored normal frontend | `127.0.0.1:3000` |

The previous `*:3001` development listener was stopped. The normal frontend was restarted from the production build using the corrected script. Proxy health, synthetic info (48/48), document retrieval and hybrid `SPEC-482` search worked through the loopback frontend. The application remains unauthenticated; the loopback default is a boundary, not authentication. Explicit network exposure is outside the approved scope.

## Chapter 12 tutorial reproduction

The corrected instructions were executed using two clean shells (`env -u` for ambient directory/model/port variables, then explicit exports). The public `datasets/chunking/docs` collection was used with a temporary cache and ports 18084/18085. The terminal 1 build produced 10 documents/69 passages. Terminal 2 `index inspect` selected the same cache without ambient variables; cache-only loaded the same index ID; after stopping the servers, `index rebuild` produced a new generation from the intended directory; the temporary cache was removed. The normal 8080/3000 application remained intact.

## Documentation verification

- The three SB-AUD-004 links use the generated numeric heading fragment and resolve. The audit's original finding remains in the historical register.
- The prompt/audit index, learning matrix, documentation inventory, root README, tutorial, implementation roadmap, Phase 14C historical report (with a Phase 15A addendum), RUN guide, AGENTS current-scope note and Phase 15A records are linked.
- Repository-wide relative-link and anchor validation covers the Markdown collection, including the new examples, prompt history and audit records. Final validation checked **154 Markdown files**, with **0 broken relative links** and **0 broken anchors**.
- No historical audit document or original finding was edited to imply it never existed. The Phase 15A records are explicitly separate.

## Historical evidence preservation

Confirmed:

- **No historical benchmark measurement was changed.** The only test-regenerated tracked artifacts were the browser screenshots and `chapter-08-observations.json`; they were restored from Git and not committed as changes.
- **No retrieval algorithm was redesigned.** Identifier extraction semantics were preserved; no ranking, BM25, RRF, vector, labeling or hybrid constraint behavior changed.
- **No model configuration changed.** The pinned model, revision, tokenizer behavior, CPU float32 path, pooling and normalization remain.
- **No relevance labels or research conclusions were changed.** Research artifacts and conclusions remain; the research recalculation script passes.
- **No production infrastructure or authentication was introduced.** The application remains local and unauthenticated; loopback binding is explicit.
- **No independent audit evidence was overwritten.** The new Phase 15A records are separate; SB-AUD-003's original High and the product owner's Medium are both recorded.
- **No private document collection was accessed or modified.** The examples use public fixtures or deterministic in-memory text.
- **No Phase 15B work was started. No Phase 15C or Phase 16 work was started. No publication or push occurred.**

## Remaining limitations and Phase 15B handoff

- SB-AUD-002's historical provenance remains not independently verified. Availability is restored and navigable; authenticity is not established by file presence.
- The restored Phase 09 prompt contains no independently verified historical signature, timestamp or upstream record. Phase 15B should verify the current availability/navigation and keep the provenance distinction.
- SB-AUD-003 remains Medium by product-owner classification for local educational use while the original audit's High/publication-blocker record stays preserved. Public network deployment and public-source release review remain future owner decisions.
- The local application is unauthenticated. Directory collections and persisted indexes can be sensitive. The documented loopback default is the supported configuration.
- The Chapter 12 walkthrough is illustrative and not a security or production-readiness guarantee; the cache has no eviction, reader-lease or filesystem-snapshot guarantee.
- The minimal examples are teaching aids, not the complete model/BM25 pipeline or benchmarks. The Simple Hybrid example supplies its own ranked lists.
- The independent Phase 15B verification remains required. Areas: Unicode policy/tests and no semantics change; restored-prompt availability and provenance distinction; listener/proxy/browser/local security; anchor validation; Mermaid cache separation; two-clean-shell Chapter 12; preservation of original audit findings, research artifacts and historical benchmarks.

**Phase 15B is the subsequent independent verification phase and has not started.** DeepSeek's implementation and self-verification do not constitute independent audit closure.
