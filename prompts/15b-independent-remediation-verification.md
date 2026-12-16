# Phase 15B — Independent Remediation Verification and Audit Closure

## 1. Mission

Independently verify the Phase 15A remediation of SemanticBench-RS.

Codex performed the original independent Phase 15 audit. DeepSeek implemented the product-owner-approved Phase 15A corrections and educational improvements.

Your responsibility is to independently verify those corrections, determine whether the original findings can be closed, identify any introduced regressions and establish readiness for Phase 16 publication preparation.

Do not perform additional implementation or remediation.

## 2. Intended project scope

SemanticBench-RS is:

- A local educational laboratory.
- A technical reference implementation.
- A reproducible experimental research project.
- An open-source learning resource.
- A demonstration of AI-assisted software engineering.

The project provides three learning paths:

1. Traditional tutorial-based development.
2. AI-assisted development using preserved prompts.
3. Experimental research supported by white papers and reproducible evidence.

It is not a production enterprise application or publicly hosted document-search service.

Evaluate the project against its intended educational and experimental scope.

Do not introduce production requirements that are outside that scope.

## 3. Establish the verification baseline

Before beginning:

1. Read `AGENTS.md`.
2. Record the current Git revision, branch and working-tree status.
3. Identify the Phase 15 independent audit commit.
4. Identify all Phase 15A remediation commits.
5. Inspect the complete remediation diff.
6. Confirm that Phase 15A has concluded.
7. Preserve any existing user modifications.
8. Establish the normal application status.

Known historical revisions include:

- Phase 14 implementation: `400dd96a938a706e64b30d5742788acdba23451f`
- Original audited revision: `b16060d6fdf465abca623cd0327fab31ac5e224c`
- Phase 15A starting revision: `c24fff2557d59449c1f8d8e3f5efeb1baa64bb39`
- Phase 15A correction commit: `a571157`
- Phase 15A educational example commit: `8b874ac`

Discover and record the actual final Phase 15A evidence/reconciliation commit.

Do not assume that abbreviated revisions represent the entire remediation.

## 4. Required reading

Read the original independent audit:

- `docs/audit/PHASE-15-INDEPENDENT-AUDIT.md`
- `docs/audit/AUDIT-FINDINGS-REGISTER.md`
- `docs/audit/AUDIT-VERIFICATION-RESULTS.md`
- `docs/audit/RESEARCH-CLAIMS-VERIFICATION.md`
- `docs/audit/EDUCATIONAL-COVERAGE-MATRIX.md`
- `docs/audit/PUBLICATION-READINESS.md`
- `docs/audit/PHASE-15A-PROPOSED-REMEDIATION.md`

Read the remediation evidence:

- `docs/audit/PHASE-15A-FINDING-DISPOSITIONS.md`
- `docs/audit/PHASE-15A-REMEDIATION-CLOSEOUT.md`
- `docs/audit/PHASE-15A-VERIFICATION-RESULTS.md`

Read the Phase 15A prompt and recorded product-owner decisions.

Use the remediation evidence as a guide to verification, not as a substitute for independent verification.

## 5. Operating constraints

- Do not modify application functionality.
- Do not implement additional features.
- Do not remediate newly discovered findings.
- Do not redesign retrieval algorithms.
- Do not change model configuration.
- Do not change relevance judgments.
- Do not replace historical benchmark measurements.
- Do not rewrite historical audit findings.
- Do not modify private document collections.
- Do not introduce authentication or production infrastructure.
- Do not push, publish or create release tags.
- Do not begin Phase 16.

Only verification scripts, independent evidence and audit closeout documentation may be added.

If a remediation fails verification, reopen the finding and explain the failure.

Do not silently correct the defect.

## 6. Verification environment isolation

The previous independent audit used a shared Rust build target with a temporary source checkout.

This caused a compiled executable to retain a compile-time `CARGO_MANIFEST_DIR` referencing a subsequently removed temporary directory.

DeepSeek identified and corrected the resulting environmental failure during Phase 15A.

Do not repeat this problem.

If using an isolated checkout:

- Use a separate `CARGO_TARGET_DIR`.
- Keep the isolated checkout available throughout its tests.
- Do not overwrite executables in the normal project's build target.
- Reuse read-only dependency and model caches where appropriate.
- Use separate frontend build output and dependencies.
- Use temporary ports.
- Use temporary document-index directories.
- Do not contaminate normal application artifacts.

Record the isolation strategy.

If execution permissions prevent local port binding, Chrome execution or required subprocesses, request appropriate local execution permission.

Do not terminate the entire verification because one command encounters an environmental restriction.

Continue unrelated verification work and record unresolved restrictions.

## 7. Verify remediation scope

Inspect the complete Phase 15A diff.

Confirm that changes are limited to:

- Approved finding remediation.
- Frontend loopback startup configuration.
- Identifier documentation and regression tests.
- Educational examples.
- Tutorial corrections.
- Prompt restoration and navigation.
- Audit evidence.
- Documentation reconciliation.

Specifically inspect the visibility change to:

`search::directory_passages_for_document`

Confirm that making this existing helper public for the contextual enrichment example did not change its implementation or introduce unintended behavior.

Verify that no unrelated runtime behavior was changed.

## 8. SB-AUD-001 — Unicode identifier boundaries

Original severity: Low.

The approved remediation preserves existing identifier semantics and documents the ASCII-segment and Unicode-adjacency policy.

Independently verify:

- `SPEC-482`
- `spec-482`
- `SPEC-48`
- `SPEC-4820`
- `éSPEC-482`
- `SPEC-482é`
- Multiple identifiers.
- Adjacent punctuation.
- Double separators.
- Missing identifiers.
- Context-only identifiers.

Confirm:

- Similar identifiers remain distinct.
- Unicode-adjacent candidates remain unrecognized under the documented policy.
- Context-only identifiers do not satisfy source-grounded exact matching.
- Existing extraction semantics were not changed.
- New regression tests accurately represent the intended behavior.
- Tutorial and API explanations agree with the implementation.

Run the preserved independent identifier/BM25 check.

Determine whether SB-AUD-001 can be closed.

## 9. SB-AUD-002 — Phase 09 prompt restoration

Original severity: Low.

The product owner restored the previously empty Phase 09 prompt.

Verify:

- The prompt exists and is non-empty.
- Its contents address identifier-aware hybrid retrieval.
- The prompt is linked from the prompt index.
- Chapter 09 links to the appropriate material.
- The implementation guide and learning-path matrix reflect current availability.
- The historical audit correctly retains the observation that the audited revision contained an empty file.
- Current documentation distinguishes restored availability from authenticated historical provenance.

Do not attempt to establish historical authenticity merely from file contents.

The owner reports that the prompt has been restored.

Treat current prompt availability and historical provenance as separate questions.

Close the availability finding if its acceptance criteria are met.

Record historical provenance as unverified unless actual supporting evidence exists.

Do not make the provenance uncertainty a publication blocker when it is accurately disclosed.

## 10. SB-AUD-003 — Local frontend binding

Original auditor severity: High.

Product-owner severity: Medium for the intended local educational operating environment.

Preserve both classifications.

The original finding concerned the unauthenticated frontend proxy listening on all interfaces despite documentation describing local-only operation.

Independently inspect:

`frontend/semanticbench-ui/package.json`

Verify that development and production scripts explicitly bind to:

`127.0.0.1`

Using temporary ports and the public synthetic collection:

1. Start the backend.
2. Start the frontend development server.
3. Inspect actual listening sockets.
4. Verify frontend proxy health.
5. Verify collection information.
6. Verify document listing and retrieval.
7. Verify semantic search.
8. Verify BM25 search.
9. Verify hybrid search.
10. Verify exact-identifier search.
11. Execute frontend fixture and integration tests.
12. Stop the development server.
13. Start the production frontend.
14. Repeat listener and representative proxy verification.
15. Execute production browser verification.
16. Stop temporary processes.

Use actual socket inspection rather than relying exclusively on startup messages.

Confirm that neither normal documented startup command listens on all interfaces.

Review the documentation for accurate statements concerning:

- Unauthenticated operation.
- Local-only intended use.
- Frontend proxy behavior.
- Directory document sensitivity.
- Persisted source text and embeddings.
- Unsupported public network deployment.

Do not require authentication as a condition of local educational publication.

Determine whether the original frontend exposure finding and associated educational publication blocker can be closed.

Do not interpret closure as approval for public network deployment.

## 11. SB-AUD-004 — Documentation anchors

Original severity: Low.

Independently verify the three corrected links in:

- `README.md`
- `docs/IMPLEMENTATION.md`
- `tutorial/14-incremental-document-indexing.md`

Confirm they resolve to the intended Phase 15 handoff section.

Run relative-path and anchor-aware documentation validation.

Include the newly added remediation records and educational examples.

Record:

- Markdown files examined.
- Relative links examined.
- Anchors examined.
- Broken paths.
- Broken anchors.
- Validation limitations.

Determine whether SB-AUD-004 can be closed.

## 12. SB-AUD-005 — Architecture cache separation

Original severity: Low.

Inspect the updated Mermaid architecture diagram.

Confirm distinct components for:

- Hugging Face model artifact cache.
- Persisted directory index cache.

Verify that the diagram correctly represents:

- Model configuration, tokenizer and weights.
- Neural inference dependencies.
- Directory catalogs and source passages.
- Persisted embeddings.
- BM25 and identifier structures.
- Compatibility validation.
- Independent cache lifecycles.

Render the Mermaid diagram if a suitable local renderer is available.

If rendering is unavailable, perform structural validation and explicitly record that limitation.

Confirm that the documentation does not imply that both caches share one lifecycle.

Determine whether SB-AUD-005 can be closed.

## 13. SB-AUD-006 — Chapter 12 tutorial reproducibility

Original severity: Medium.

Independently execute the corrected Chapter 12 instructions.

Use:

- Two clean shell environments.
- Public document fixtures.
- Explicit environment configuration.
- An isolated temporary directory index.
- Temporary ports.
- The pinned model cache.

Do not rely on ambient document configuration.

Verify:

1. Initial directory index creation.
2. Expected document and passage counts.
3. Inspection from the second shell.
4. Correct index identity.
5. Cache-only startup.
6. Loaded rather than rebuilt initialization.
7. Explicit rebuild using the intended directory configuration.
8. Publication of the expected generation.
9. Correct distinction between metadata inspection and inference.
10. Safe process shutdown.
11. Temporary cache cleanup.

Review whether a learner can follow the documented commands without assistance from an AI agent.

Record actual commands, outputs and any discrepancies.

Determine whether SB-AUD-006 can be closed.

## 14. Verify the three new educational examples

Independently execute and review:

### `backend/examples/simple_hybrid.rs`

Confirm that it demonstrates:

- Two ranked result lists.
- Reciprocal rank fusion.
- Deterministic ordering.
- Hand-checkable scores.
- Identifier enforcement.
- Missing identifier behavior.
- The distinction between a teaching example and the complete retrieval pipeline.

Confirm that no model inference is required.

### `backend/examples/simple_directory.rs`

Confirm that it demonstrates:

- Public directory loading.
- Supported file types.
- Relative paths.
- Document identities.
- Provenance.
- Exclusion behavior.
- Deterministic ordering.
- Source fingerprint changes.

Confirm that it does not require private documents or neural inference.

### `backend/examples/simple_contextual_enrichment.rs`

Confirm that it demonstrates:

- Original passage text.
- Heading hierarchy.
- Semantic retrieval input.
- BM25 retrieval input.
- Context budgets.
- Source-grounded identifier evidence.

Confirm that:

- The original source passage remains unchanged.
- Heading-only identifiers do not become exact source matches.
- Tokenizer use is distinguished from neural embedding inference.
- The example does not perform unnecessary embedding inference.

For each example:

- Execute the documented command.
- Compare observed output with the tutorial.
- Review the explanation for accuracy.
- Confirm that the example is linked from the appropriate learning path.

Record any educational discrepancies.

## 15. Tutorial and prompt-history verification

Review the Phase 15A tutorial improvements.

Confirm that troubleshooting guidance is accurate and appropriately linked to the authoritative run-and-test guide.

Verify the preserved Phase 15 prompt sequence:

1. `15-independent-architecture-research-and-educational-audit.md`
2. `15-continuation-01.md`
3. `15-continuation-02.md`
4. `15a-audit-remediation.md`
5. `15b-independent-remediation-verification.md`

Confirm that continuation prompts are identified as continuations rather than separate implementation phases.

Verify that the documentation distinguishes:

- Codex independent audit.
- DeepSeek remediation.
- Product-owner scope and severity decisions.
- Codex independent remediation verification.

Do not fabricate missing historical prompt records.

Confirm that the three learning paths remain coherent.

## 16. Full regression verification

Run:

### Rust

- Formatting verification.
- Clippy with warnings denied.
- Full release test suite.
- Focused hybrid tests.
- Embedding parity tests.
- Incremental indexing tests.
- All three new educational examples.

### Python

- Full reference test suite.
- Representative reference fixture verification.

### Frontend

- Type checking.
- Linting.
- Production build.
- Fixture/unit tests.
- Real-backend browser integration tests.

Phase 15A reported:

- 85 Rust tests.
- 4 Python tests.
- 12 frontend fixture/unit tests.
- 2 frontend integration tests.

These represent 103 distinct automated tests.

Independently establish actual counts.

Do not assume that expected counts prove successful execution.

Distinguish unique tests from repeated executions against development and production servers.

## 17. Preserved independent verification scripts

Execute the original Phase 15 independent verification scripts without changing their assertions:

- `docs/audit/identifier-bm25-check.rs`
- `docs/audit/lifecycle-check.py`
- `docs/audit/persistence-adversarial.py`
- `docs/audit/recalculate-research.py`

Confirm:

- BM25 hand-calculated score agreement.
- Exact-identifier behavior.
- Incremental/full-rebuild response equality.
- Cache-only loading.
- Conservative ambiguous-rename handling.
- Corrupted metadata rejection.
- Incompatible model revision rejection.
- Invalid generation rejection.
- Active lock protection.
- Previous valid pointer preservation.
- Research calculation agreement.

If an execution adjustment is required because of isolation, use a temporary copy and document the adjustment.

Do not weaken the original checks.

## 18. Historical evidence preservation

Compare the Phase 15A revision against the original audit baseline and remediation starting revision.

Verify that Phase 15A did not change:

- Model identity or pinned revision.
- Tokenizer behavior.
- Embedding mathematics.
- Semantic ranking algorithms.
- BM25 ranking algorithms.
- Hybrid fusion algorithms.
- Exact-identifier semantics.
- Chunking algorithms.
- Context enrichment algorithms.
- Persistence and incremental indexing behavior.
- Relevance judgments.
- Historical benchmark measurements.
- Research chart data.
- Research conclusions.

Verify that original independent audit evidence and severity classifications remain preserved.

Distinguish current navigation updates from changes to historical audit observations.

Prevent test-generated screenshots and benchmark artifacts from replacing committed historical evidence.

Use isolated copies where practical.

## 19. Research integrity verification

This is a focused remediation verification, not a complete repetition of all historical experiments.

Verify that the committed research artifacts remain unchanged and that the preserved research calculation script passes.

Check that current documentation continues to distinguish:

- Numerical parity from retrieval relevance.
- Historical measurements from new observations.
- Public experiments from private acceptance evidence.
- Controlled comparisons from uncontrolled observations.
- Experimental findings from universal performance claims.
- Local educational readiness from production readiness.

Do not rerun expensive historical experiments merely to obtain new timing numbers.

Record remaining research limitations accurately.

## 20. Normal demonstration verification

Confirm that the normal application remains available at:

- Backend: `127.0.0.1:8080`
- Frontend: `127.0.0.1:3000`

Verify:

- Synthetic document source.
- 48 documents.
- 48 passages.
- Fixed-token chunking.
- 128-token windows.
- 16-token overlap.
- Tail balancing disabled.
- Semantic context disabled.
- BM25 context disabled.
- Representative semantic search.
- Representative BM25 search.
- Representative hybrid search.
- Exact-identifier retrieval.
- Document retrieval through the frontend proxy.

Inspect actual listening sockets.

Do not restart normal application processes unnecessarily.

Remove all temporary verification processes and artifacts.

Confirm that no temporary build or cache contaminated the normal application.

## 21. Finding closure policy

For each original finding assign one status:

- `Closed — independently verified`
- `Closed — documented limitation accepted`
- `Partially verified`
- `Reopened — remediation failed`
- `Blocked — independent verification unavailable`

Provide evidence supporting every disposition.

For SB-AUD-002, distinguish current availability from historical provenance.

For SB-AUD-003, preserve the original High severity and the product-owner Medium severity.

Do not erase original audit evidence.

Do not close a finding solely because DeepSeek reported successful remediation.

## 22. Newly discovered issues

If independent verification identifies a new defect:

- Assign a new finding identifier.
- Describe the affected component.
- Provide reproducible evidence.
- Assign severity.
- Assign publication impact separately.
- Explain the educational or technical consequences.
- Recommend remediation.
- Define acceptance criteria.

Do not implement the correction.

Do not classify ordinary educational limitations as production defects.

Evaluate severity and publication impact against the intended local educational scope.

## 23. Publication-readiness assessment

Provide separate decisions for:

### Local educational laboratory

Determine whether the documented application and examples are suitable for local learning.

### Technical portfolio project

Determine whether the repository accurately demonstrates the implementation, architecture and development process.

### Reproducible experimental research

Determine whether research claims remain appropriately supported and qualified.

### Public source publication

Determine whether the project is ready to enter Phase 16 final publication preparation.

Identify remaining release-review obligations, including any incomplete privacy, licensing, dependency or clean-install verification.

### Public network deployment

Explicitly identify this as outside the supported project scope.

Do not imply production or public-network readiness.

## 24. Required deliverables

Create:

### `docs/audit/PHASE-15B-INDEPENDENT-VERIFICATION.md`

Include:

- Starting revision.
- Verification scope.
- Environment and isolation strategy.
- Remediation diff assessment.
- Finding-by-finding independent verification.
- Educational example verification.
- Regression results.
- Historical evidence preservation.
- Remaining limitations.
- Final independent assessment.

### `docs/audit/PHASE-15B-FINDING-CLOSURE.md`

For each original finding include:

- Finding ID.
- Original severity.
- Product-owner severity.
- Approved remediation.
- Independent verification evidence.
- Closure status.
- Remaining limitations.
- Publication impact.

### `docs/audit/PHASE-15B-VERIFICATION-RESULTS.md`

Include:

- Commands actually executed.
- Exit statuses.
- Actual test counts.
- Listener evidence.
- Chapter 12 reproduction.
- Example outputs.
- Independent script results.
- Documentation validation.
- Environmental failures and resolutions.

### `docs/audit/PHASE-15B-PUBLICATION-READINESS.md`

Include:

- Final disposition of original publication blockers.
- Any new findings.
- Accepted educational limitations.
- Outstanding release-review obligations.
- Readiness decision for Phase 16.
- Explicit unsupported deployment scope.

Update `docs/audit/README.md` and the prompt index to link the Phase 15B records.

Preserve the original Phase 15 audit and Phase 15A remediation records.

## 25. Completion criteria

Phase 15B is complete when:

- All six original findings have independent dispositions.
- Approved remediation has been independently examined.
- Regression verification has been completed or limitations explicitly recorded.
- The three new examples have been independently executed.
- Chapter 12 reproducibility has been independently verified.
- Local frontend binding has been independently verified.
- Historical research and audit evidence preservation has been confirmed.
- The normal demonstration remains intact.
- Publication readiness has been assessed.
- Required verification documents have been committed.

If a check is blocked, continue all other feasible verification work.

Do not repeatedly execute successful checks without a specific reason.

Persist meaningful verification progress in the audit documentation if continuation is required.

## 26. Git and final report

Create an audit-only commit containing the independent verification evidence and navigation updates.

Preserve existing user modifications.

Report:

- Starting revision.
- Ending revision.
- Commit identifier.
- Working-tree status.
- Files created.
- Findings closed.
- Findings accepted as documented limitations.
- Findings reopened.
- New findings.
- Actual automated test counts.
- Independent script results.
- Educational example results.
- Documentation validation results.
- Normal application status.
- Remaining limitations.
- Phase 16 readiness decision.

Explicitly confirm:

- No application remediation was performed.
- No historical benchmark measurements were changed.
- No original audit evidence was overwritten.
- No private document collection was modified.
- No publication or push occurred.
- Phase 16 has not started.

Stop after completing Phase 15B.

Await product-owner authorization for Phase 16.