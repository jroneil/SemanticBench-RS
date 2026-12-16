# Phase 15A finding dispositions

**Status of every approved finding:** `Remediated — pending independent verification`

This record is separate from the original independent audit. Codex's observations, evidence and severity classifications remain in [AUDIT-FINDINGS-REGISTER.md](AUDIT-FINDINGS-REGISTER.md) and the other Phase 15 documents. Phase 15A implementation and self-verification do not constitute independent audit closure. **Phase 15B** is the subsequent independent verification.

The product owner approved remediation of the six findings under the scope in [PHASE-15A-PROPOSED-REMEDIATION.md](PHASE-15A-PROPOSED-REMEDIATION.md), with the decisions recorded in [PHASE-15A-REMEDIATION-CLOSEOUT.md](PHASE-15A-REMEDIATION-CLOSEOUT.md). No additional audit finding was approved or remediated.

## SB-AUD-001 — Unicode-adjacent identifiers

- **Original auditor severity:** Low.
- **Product-owner severity:** Low (no change).
- **Approved remediation:** Preserve existing extraction semantics. Document the ASCII-segment policy and Unicode-adjacency behavior. Add focused regression tests. Do not make Unicode-adjacent substrings eligible.
- **Files changed:** `backend/src/hybrid.rs` (documentation only), `backend/tests/hybrid.rs`, `docs/API.md`, `docs/09-identifier-aware-hybrid-retrieval.md`, `tutorial/09-identifier-aware-hybrid-retrieval.md`, `tutorial/README.md`, `docs/LEARNING-PATH-MATRIX.md`, `docs/DOCUMENTATION-INVENTORY.md`.
- **Verification evidence:**
  - Focused hybrid suite: 5 tests passed, including the two new regression tests.
  - Full Rust suite: 85 tests passed.
  - Preserved independent `identifier-bm25-check.rs`: exit 0; `éSPEC-482` and `SPEC-482é` yield `[]`; `SPEC-48`/`SPEC-482`/`SPEC-4820` remain distinct; the independent BM25 calculation remains `0.575442942352`.
- **Remaining limitations:** The extractor is intentionally ASCII and narrow; directly adjacent Unicode alphanumeric characters still prevent recognition by design. This is a documented policy, not a general Unicode entity recognizer.
- **Proposed closure status:** `Remediated — pending independent verification`.
- **Phase 15B requirement:** Verify the documented policy, the focused tests, preservation of similar-identifier behavior and the absence of a matching-semantics change.

## SB-AUD-002 — Phase 09 prompt availability and provenance

- **Original auditor severity:** Low.
- **Product-owner severity:** Low (no change).
- **Approved remediation:** Inspect the product-owner-restored Phase 09 prompt, reconcile current prompt/tutorial/guide navigation and distinguish restored availability from historical authenticity.
- **Files changed:** `prompts/09-identifier-aware-hybrid-retrieval.md` (pre-existing product-owner restoration, committed as restored content), `prompts/README.md`, `docs/09-identifier-aware-hybrid-retrieval.md`, `tutorial/09-identifier-aware-hybrid-retrieval.md`, `tutorial/README.md`, `docs/LEARNING-PATH-MATRIX.md`, `docs/DOCUMENTATION-INVENTORY.md`, `docs/audit/README.md`.
- **Verification evidence:**
  - The current file is non-empty and addresses Phase 09; the prompt index, tutorial and Phase 09 guide link it.
  - The independent audit's historical finding remains accurate: at `b16060d` the committed file was empty.
  - The restored text is identified as product-owner-supplied restored content; historical provenance is not independently verified. No claim of authenticated original recovery is made.
- **Remaining limitations:** Historical authenticity is not established by this phase. The original audit evidence remains preserved. The product owner's report is the only provenance statement; independent verification cannot establish that the restored text is the original historical prompt.
- **Proposed closure status:** **Prompt availability:** `Remediated — pending independent verification`. **Historical provenance:** not independently verified; not represented as audit-closed.
- **Phase 15B requirement:** Verify that the current file is present, non-empty, addresses Phase 09 and is linked correctly; verify that the historical empty-file finding and the restored-state note are distinguishable. If the product owner claims historical authenticity, record the evidence separately rather than inferring it from file presence.

## SB-AUD-003 — Frontend loopback binding and local exposure

- **Original auditor severity:** High; original publication blocker for the documented local quick start.
- **Product-owner severity:** **Medium** for the intended local educational/experimental environment. The original High classification is preserved in the historical audit.
- **Product-owner rationale:**
  - The default collection contains synthetic documents.
  - The application is intended for local use.
  - Public network deployment is outside the current project scope.
  - No actual disclosure of private documents was demonstrated.
  - Directory mode can nevertheless contain sensitive information, and persisted indexes can contain source text and embeddings.
  - Correction remains required before educational publication.
- **Approved remediation:** Bind documented development and production frontend startup explicitly to `127.0.0.1`; preserve the backend loopback default; document the unauthenticated proxy, directory/cache sensitivity and unsupported network exposure; verify listeners and browser behavior.
- **Files changed:** `frontend/semanticbench-ui/package.json`, `frontend/semanticbench-ui/README.md`, `README.md`, `docs/RUN-AND-TEST.md`, `docs/CONFIGURATION.md`, `docs/ARCHITECTURE.md`, `tutorial/08-nextjs-search-interface.md`, `docs/audit/PHASE-15A-REMEDIATION-CLOSEOUT.md`, this record.
- **Verification evidence:**
  - `npm run dev` and `npm run start` now invoke `next dev -H 127.0.0.1` and `next start -H 127.0.0.1`.
  - Development listener: `127.0.0.1:13000`; synthetic backend: `127.0.0.1:18080`.
  - Production listener: `127.0.0.1:13000`; synthetic backend: `127.0.0.1:18080`.
  - Normal restored application: backend `127.0.0.1:8080`, frontend `127.0.0.1:3000`.
  - Proxy health, synthetic `/api/info` (48 documents/48 passages), document retrieval and `SPEC-482` hybrid search worked on loopback.
  - Frontend fixtures: 12/12 passed on dev and production; real-backend browser integration: 2/2 passed on dev and production.
  - The pre-existing stray development listener on `*:3001` was stopped during the frontend restart.
- **Remaining limitations:** The application is unauthenticated. Loopback is the intended local boundary, not authentication. Directory collections may contain sensitive documents and persisted indexes contain source text and embeddings. Public network deployment and public-source release review remain outside the approved remediation scope. The product-owner Medium classification does not erase the original High/publication-blocker record.
- **Proposed closure status:** `Remediated — pending independent verification`.
- **Phase 15B requirement:** Independently verify development and production loopback listeners, proxy behavior, synthetic search/document retrieval, browser tests and the normal 8080/3000 application; confirm the original High and product-owner Medium are both recorded.

## SB-AUD-004 — Broken Phase 15 handoff anchors

- **Original auditor severity:** Low.
- **Product-owner severity:** Low (no change).
- **Approved remediation:** Correct the three links to the generated heading fragment for `## 10. Phase 15 audit handoff`; run anchor-aware validation.
- **Files changed:** `README.md`, `docs/IMPLEMENTATION.md`, `tutorial/14-incremental-document-indexing.md`. The Phase 14C report target is unchanged.
- **Verification evidence:** Anchor-aware repository validation found no missing anchors after the update; the three links resolve to `#10-phase-15-audit-handoff`. The Phase 15 audit and Phase 15A records are also linked from current entry points.
- **Remaining limitations:** The Phase 14C handoff remains a historical record; the original SB-AUD-004 finding remains in the historical audit. External links using the old fragment were not a supported contract.
- **Proposed closure status:** `Remediated — pending independent verification`.
- **Phase 15B requirement:** Independently run anchor-aware validation and confirm all three links land on the intended section.

## SB-AUD-005 — Architecture diagram cache separation

- **Original auditor severity:** Low.
- **Product-owner severity:** Low (no change).
- **Approved remediation:** Give the Hugging Face model artifact cache and the validated directory index cache distinct Mermaid nodes and explain their independent purposes and lifecycles.
- **Files changed:** `docs/ARCHITECTURE.md`.
- **Verification evidence:** The component diagram uses `ModelCache[(Local Hugging Face model artifact cache)]` and `DirIndexCache[(Validated directory index cache)]`; the model cache feeds Candle/tokenizer, the directory cache is written by the persistence lifecycle and validates into in-memory vectors, BM25 and identifier structures. The “Two caches, two lifecycles” explanation was added. No duplicate `Cache[...]` node remains.
- **Remaining limitations:** The diagram is an explanatory view, not a complete deployment diagram. Directory-index cache data contains source text and requires protection. There was no runtime behavior change.
- **Proposed closure status:** `Remediated — pending independent verification`.
- **Phase 15B requirement:** Render the Mermaid diagram and independently confirm distinct caches, accurate connections and no remaining model/index conflation.

## SB-AUD-006 — Chapter 12 environment in subsequent commands

- **Original auditor severity:** Medium.
- **Product-owner severity:** Medium (no change).
- **Approved remediation:** Replace the incomplete single-shell command block with two-terminal, explicitly exported directory configuration; inspect the intended cache; demonstrate cache-only; rebuild with the correct configuration; distinguish metadata-only inspection from model inference; explain lifecycle implications before removal/replacement.
- **Files changed:** `tutorial/12-persistent-directory-indexes-and-performance.md`, `docs/12-persistent-directory-indexes-and-performance.md`.
- **Verification evidence:** The corrected workflow was executed in two clean shells (`env -u` for ambient document variables) with a temporary cache:
  - initial directory start built 10 documents/69 passages (index ID `2aa649529f...`);
  - a separate clean-shell `index inspect` showed the intended cache and source;
  - cache-only started on 18085 with `initialization: loaded` and the same index ID;
  - after stopping servers, `index rebuild` built the intended directory collection from the exported configuration;
  - the temporary cache was removed; the normal application remained on 8080/3000.
  - No ambient directory variables were relied on.
- **Remaining limitations:** The walkthrough remains local and illustrative. A running server keeps its loaded generation; replacing/removing entries while processes need them has lifecycle consequences. No automatic eviction or reader lease exists.
- **Proposed closure status:** `Remediated — pending independent verification`.
- **Phase 15B requirement:** Independently repeat the two-clean-shell workflow with a temporary public cache and confirm inspect, cache-only, rebuild and cleanup.

## Overall disposition

All six approved findings are proposed for closure as **`Remediated — pending independent verification`**, subject to the qualification that SB-AUD-002's historical provenance is not independently verified and SB-AUD-003's product-owner Medium classification is recorded separately from the original High. No additional findings were approved or remediated. DeepSeek's implementation and self-verification are not independent audit closure; Phase 15B is required.
