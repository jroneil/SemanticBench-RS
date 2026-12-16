# Audit findings register

Severity and publication impact are separate. Findings are based on the audited revision; absence of a finding does not prove an area secure or correct. Historical source and user changes were preserved.

## SB-AUD-001 — Unicode-adjacent identifiers are not recognized

- **Severity:** Low. **Publication impact:** Recommended before publication.
- **Component:** `backend/src/hybrid.rs`, `extract_identifiers`.
- **Evidence:** `is_alphanumeric()` accumulates Unicode letters into the candidate, but `valid_identifier` accepts only ASCII alphanumeric segments. A temporary independent test returned no identifier for `éSPEC-482` and `SPEC-482é`, while recognizing `SPEC-482` and distinguishing `SPEC-4820`.
- **Reproduction:** In an isolated checkout, copy [identifier-bm25-check.rs](identifier-bm25-check.rs) to `backend/examples/audit_adversarial.rs` and run `cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example audit_adversarial`. See [verification results](AUDIT-VERIFICATION-RESULTS.md).
- **Expected:** The documentation should make Unicode adjacency and exact-match eligibility clear, or the product owner should choose and specify a different token-boundary rule.
- **Observed:** Adjacent Unicode letters form one invalid candidate; the ASCII-looking substring is not recognized and therefore does not activate the hybrid exact-identifier constraint.
- **Technical impact:** Such inputs are treated as ordinary lexical/conceptual searches rather than enforced identifier queries. This observation does not demonstrate a false exact-match badge.
- **Educational/research impact:** Readers may assume an ASCII identifier embedded in arbitrary Unicode text is always detected.
- **Recommendation:** Explicitly document this boundary and add a regression example; change behavior only after deciding the intended matching semantics.
- **Acceptance criteria:** The chosen Unicode boundary policy is stated, examples match implementation, and tests cover adjacent Unicode letters and similar identifiers.
- **Status:** Open. **Owner approval:** Required for a behavior change; documentation clarification is a normal remediation decision.

## SB-AUD-002 — Phase 09 prompt history is incomplete

- **Severity:** Low. **Publication impact:** Acceptable documented limitation.
- **Component:** `prompts/09-identifier-aware-hybrid-retrieval.md`, prompt learning path.
- **Evidence:** The file at audited revision `b16060d` is zero bytes; the prompt index and tutorial index disclose the gap. The current working tree contains a later user modification that this audit preserves and does not evaluate as historical evidence.
- **Reproduction:** `git show b16060d:prompts/09-identifier-aware-hybrid-retrieval.md | wc -c` prints zero.
- **Expected:** Readers should be able to distinguish an unavailable original prompt from reconstructed material.
- **Observed:** The original prompt is unavailable, but the implementation guide, chapter and benchmark remain available and the index labels the missing record.
- **Technical impact:** None on runtime behavior.
- **Educational/research impact:** The AI-assisted development path cannot reproduce this phase from the original prompt.
- **Recommendation:** Retain the disclosure; optionally add a clearly labeled retrospective exercise without representing it as historical.
- **Acceptance criteria:** The missing prompt remains explicit, and any retrospective text is labeled and linked separately.
- **Status:** Documented limitation. **Owner approval:** Required to authorize a new retrospective prompt.

## SB-AUD-003 — Documented frontend startup exposes the proxy on all interfaces

- **Severity:** High. **Publication impact:** Publication blocker for the current local quick-start instructions; it remains open pending owner authorization and remediation.
- **Component:** `README.md` quick start, `docs/RUN-AND-TEST.md`, `frontend/semanticbench-ui/package.json`, frontend backend proxy.
- **Evidence:** The quick start says `npm run dev`; the installed Next.js CLI reports its default hostname is `0.0.0.0`. `docs/RUN-AND-TEST.md` says the frontend serves on `127.0.0.1:3000`. In a temporary checkout, `npm run dev -- --port 13002` produced a listener shown by `ss -ltn` as `*:13002`, and an unauthenticated request to `/api/backend/info` returned the active synthetic collection information. The proxy also permits document list and retrieval endpoints. The backend's own default loopback binding does not confine the frontend proxy.
- **Reproduction:** Start a backend with the public synthetic dataset on loopback, start the frontend using the documented command on an unused port, inspect `ss -ltn`, and request `/api/backend/info` and `/api/backend/documents` without credentials. The audit used only synthetic data and did not connect from a remote machine.
- **Expected:** A local tutorial should accurately describe its listen address and make the default frontend reachable only from the intended interface, or clearly warn that a network-reachable unauthenticated proxy exposes the selected collection.
- **Observed:** The frontend listens on all interfaces by default, while the guide describes loopback. Whether a remote host can reach it depends on the host's firewall and network.
- **Technical impact:** Other hosts that can reach the frontend port can access the unauthenticated proxy and the active collection's document endpoints, potentially including locally configured directory text.
- **Educational/research impact:** The discrepancy teaches a misleading security boundary and could expose nonpublic source material during a local experiment.
- **Recommendation:** Correct the documented startup to explicitly bind the frontend to loopback and state the unauthenticated exposure and cache sensitivity; verify both dev and production start instructions. Do not imply that a loopback backend alone protects a network-exposed frontend.
- **Acceptance criteria:** Fresh documented dev and production commands bind to loopback by default, and accurately disclose network exposure; verify listeners and unauthenticated proxy behavior with synthetic data.
- **Status:** Open. **Owner approval:** Required for remediation under the Phase 15 scope boundary; a decision is also needed on whether public network deployment is ever intended.

## SB-AUD-004 — Phase 15 handoff links target a nonexistent anchor

- **Severity:** Low. **Publication impact:** Recommended before publication.
- **Component:** `README.md`, `docs/IMPLEMENTATION.md`, `tutorial/14-incremental-document-indexing.md`.
- **Evidence:** All three links target `#phase-15-audit-handoff`, while the actual heading in `docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md` is `## 10. Phase 15 audit handoff`, whose GitHub-style generated anchor includes the `10-` prefix. No matching explicit anchor was found.
- **Reproduction:** Run the anchor scan described in the verification record; inspect the three links and the target heading.
- **Expected:** Each link navigates to the intended handoff section.
- **Observed:** The file opens, but the target fragment has no corresponding generated heading anchor.
- **Technical impact:** No runtime impact.
- **Educational/research impact:** Navigation from the main entry point and Chapter 14 to the handoff is impaired.
- **Recommendation:** Update links to the actual heading fragment or add a stable explicit anchor.
- **Acceptance criteria:** Anchor-aware validation succeeds and each of the three links lands on the intended section.
- **Status:** Open. **Owner approval:** Remediation requires the owner's Phase 15A authorization.

## SB-AUD-005 — Architecture diagram conflates distinct caches

- **Severity:** Low. **Publication impact:** Recommended before publication.
- **Component:** `docs/ARCHITECTURE.md` component Mermaid diagram.
- **Evidence:** The diagram uses Mermaid node ID `Cache` for both the Hugging Face model cache and validated directory index cache, causing the graph to represent them as a single node despite distinct storage and lifecycles in the implementation.
- **Reproduction:** Inspect the `flowchart TD` block and search for both `Cache[...]` declarations and their incoming/outgoing edges.
- **Expected:** Model files and persisted document indexes have distinct diagram nodes and connections.
- **Observed:** The same node identifier is reused for both caches.
- **Technical impact:** None on application execution.
- **Educational/research impact:** Readers may infer that model artifacts and source-bearing index bundles share one cache or lifecycle.
- **Recommendation:** Give the two caches separate nodes and clarify their roles in the diagram.
- **Acceptance criteria:** Rendered Mermaid diagram has separate model and directory-index caches and matches the source pipeline.
- **Status:** Open. **Owner approval:** Remediation requires the owner's Phase 15A authorization.

## SB-AUD-006 — Chapter 12 inspection commands omit their required environment

- **Severity:** Medium. **Publication impact:** Recommended before publication.
- **Component:** `tutorial/12-persistent-directory-indexes-and-performance.md`, “Complete commands”.
- **Evidence:** The directory settings are inline assignments scoped to the first `cargo run`; subsequent commands are introduced as running from another terminal but do not set `DOCUMENT_SOURCE`, `DOCUMENT_ROOT`, `DATASET_NAME`, or `DIRECTORY_INDEX_DIR`. `index inspect` reads the default cache and `index rebuild` requires directory mode in `backend/src/main.rs`.
- **Reproduction:** Follow the Chapter 12 command block in a clean shell without exported directory variables. The server uses the custom cache for its own process, while the subsequent CLI processes inherit default synthetic configuration and the default cache.
- **Expected:** The inspection commands address the cache created by the demonstrated server, and rebuild has the required directory configuration.
- **Observed:** Shell assignment prefixes apply only to the first command; later CLI commands do not inherit them, especially in a separate terminal.
- **Technical impact:** The learner may inspect an unrelated or empty cache, or receive a directory-mode error.
- **Educational/research impact:** The key persistence workflow is not independently reproducible by copying the block as written.
- **Recommendation:** Explicitly export the settings in each terminal or repeat them for each command, while retaining a temporary cache.
- **Acceptance criteria:** In two clean shells, the documented commands build, inspect and rebuild the same public directory cache without reliance on ambient variables; avoid removing an index used by a running server.
- **Status:** Open. **Owner approval:** Remediation requires Phase 15A authorization.
