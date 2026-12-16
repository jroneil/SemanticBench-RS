# Phase 15A — Approved Audit Remediation and Educational Improvements

## 1. Mission

Implement the product-owner-approved remediation resulting from the independent Phase 15 Codex audit of SemanticBench-RS.

SemanticBench-RS is a local educational laboratory, technical reference implementation and reproducible research project.

It is not a production enterprise application or a publicly hosted search service.

Preserve the existing architecture, research evidence, retrieval behavior and three complementary learning paths.

## 2. Establish the baseline

Before making changes:

1. Read `AGENTS.md`.
2. Record the current Git revision, branch and working-tree status.
3. Read the complete Phase 15 audit documentation.
4. Review all six registered findings and their supporting evidence.
5. Review existing user modifications, particularly the restored Phase 09 prompt.
6. Confirm that the independent Phase 15 audit has concluded.
7. Establish the current application and test baseline.

Read:

- `docs/audit/PHASE-15-INDEPENDENT-AUDIT.md`
- `docs/audit/AUDIT-FINDINGS-REGISTER.md`
- `docs/audit/AUDIT-VERIFICATION-RESULTS.md`
- `docs/audit/EDUCATIONAL-COVERAGE-MATRIX.md`
- `docs/audit/RESEARCH-CLAIMS-VERIFICATION.md`
- `docs/audit/PUBLICATION-READINESS.md`
- `docs/audit/PHASE-15A-PROPOSED-REMEDIATION.md`

If additional findings beyond the six approved below exist, record them and request separate authorization before remediating them.

Do not overwrite existing user changes.

## 3. Product-owner decisions

The following decisions govern Phase 15A.

### PO-15A-01 — Intended operating environment

SemanticBench-RS is intended for local educational and experimental use.

Public network deployment is outside the current project scope.

Authentication, authorization, enterprise identity management and production infrastructure are not required.

### PO-15A-02 — Frontend exposure severity

The product owner classifies SB-AUD-003 as Medium rather than High for the intended local educational operating environment.

Preserve Codex's original High classification in the historical audit.

Record the product-owner classification separately, including the rationale that:

- The default collection contains synthetic documents.
- The application is intended for local use.
- Public network deployment is outside scope.
- No actual disclosure of private documents was demonstrated.
- Directory mode can nevertheless contain sensitive information.

Correction remains required before educational publication.

### PO-15A-03 — Identifier semantics

Preserve existing exact-identifier extraction behavior.

Document the current Unicode adjacency policy and add regression tests.

Do not introduce new identifier matching semantics.

### PO-15A-04 — Historical Phase 09 prompt

The product owner reports that the missing Phase 09 prompt has been restored.

Inspect the restored file and reconcile the prompt indexes.

Preserve the distinction between a recovered historical prompt and a retrospective reconstruction.

Do not claim historical authenticity without supporting evidence or explicit owner confirmation.

### PO-15A-05 — Educational improvements

Authorize small standalone examples and focused documentation improvements addressing the educational gaps identified by the audit.

Do not expand the integrated application's functional scope.

## 4. Operating constraints

- Do not redesign the application.
- Do not introduce new retrieval algorithms.
- Do not change model identity or revision.
- Do not change embedding behavior.
- Do not change existing relevance labels.
- Do not modify historical benchmark measurements.
- Do not rewrite historical research conclusions.
- Do not introduce authentication.
- Do not introduce production deployment infrastructure.
- Do not add unnecessary dependencies.
- Do not modify private document collections.
- Do not publish or push.
- Do not begin Phase 15B or Phase 16.

Preserve historical audit evidence.

Remediation results must be documented separately from the original independent findings.

## 5. SB-AUD-001 — Unicode identifier boundaries

Preserve the existing identifier extraction policy.

Document that identifier candidates consist of ASCII-compatible alphanumeric segments and that directly adjacent Unicode alphanumeric characters can prevent recognition of an otherwise identifier-shaped substring.

Explain the distinction between:

- Recognized exact identifiers.
- Similar identifiers.
- Ordinary lexical queries.
- Conceptual queries.
- Identifier-like text that does not satisfy extraction rules.

Add focused regression tests covering:

- `SPEC-482`
- `spec-482`
- `SPEC-4820`
- `SPEC-48`
- `éSPEC-482`
- `SPEC-482é`
- Multiple identifiers.
- Adjacent punctuation.
- Double separators.
- Missing identifiers.
- Context-only identifiers.

Verify that the tests preserve existing intended behavior.

Do not modify the extraction algorithm merely to make Unicode-adjacent substrings eligible.

Update the relevant tutorial, implementation guide and API documentation where necessary.

### Acceptance criteria

- Existing identifier semantics are preserved.
- Unicode boundary behavior is accurately documented.
- New regression tests pass.
- Existing hybrid and exact-identifier tests pass.
- Historical benchmark results remain unchanged.

## 6. SB-AUD-002 — Restore Phase 09 prompt coverage

Inspect:

`prompts/09-identifier-aware-hybrid-retrieval.md`

The audited revision contained an empty file, but the product owner has subsequently restored its contents.

Verify:

- The file is no longer empty.
- Its contents address Phase 09.
- Its relationship to the implemented hybrid retrieval functionality is understandable.
- The prompt is linked from the prompt index.
- The corresponding tutorial and implementation guide are linked.
- The learning-path matrix reflects its current availability.

If historical authenticity is established, identify the prompt as recovered.

Otherwise, accurately describe it as restored content whose historical provenance is not independently verified, or as retrospective material if that is established.

Do not invent provenance.

Update current documentation to distinguish the historical audit finding from the current restored state.

### Acceptance criteria

- Phase 09 prompt content is available.
- Navigation links are correct.
- Historical audit evidence remains accurate.
- Prompt provenance is described honestly.
- Any remaining provenance uncertainty is explicitly recorded.

## 7. SB-AUD-003 — Local frontend network binding

Correct the frontend startup configuration so that normal development and production startup bind explicitly to:

`127.0.0.1`

Review:

- `frontend/semanticbench-ui/package.json`
- Root README.
- Frontend README.
- `docs/RUN-AND-TEST.md`
- `docs/CONFIGURATION.md`
- `docs/ARCHITECTURE.md`
- Chapter 08.
- Other frontend startup instructions.

Prefer a simple implementation using supported Next.js hostname configuration.

Ensure the normal frontend remains available at:

`http://localhost:3000`

Preserve the backend default:

`127.0.0.1:8080`

Document that:

- The application is unauthenticated.
- The frontend proxies backend requests.
- Loopback binding is the intended default security boundary.
- Directory collections may contain sensitive documents.
- Persisted indexes may contain original source text and embeddings.
- Explicit network exposure is outside the supported educational configuration.
- A loopback backend alone does not protect an externally accessible frontend proxy.

Do not introduce authentication, reverse-proxy infrastructure or enterprise security mechanisms.

### Acceptance criteria

Independently verify development and production startup using temporary ports.

Confirm:

- Frontend listeners bind to loopback.
- Backend listeners bind to loopback.
- The frontend proxy remains functional.
- Synthetic search works.
- Document retrieval works.
- Browser integration tests pass.
- The documented commands match actual behavior.

Record the listener evidence.

Preserve the original audit severity and record the product-owner Medium classification separately.

## 8. SB-AUD-004 — Broken documentation anchors

Correct the three identified links targeting:

`#phase-15-audit-handoff`

Review:

- `README.md`
- `docs/IMPLEMENTATION.md`
- `tutorial/14-incremental-document-indexing.md`

Use the correct generated heading fragment or a stable explicit anchor.

Prefer a consistent navigation approach.

Run anchor-aware documentation validation.

### Acceptance criteria

- All three identified links resolve correctly.
- Existing documentation navigation remains intact.
- No new broken relative links or anchors are introduced.

## 9. SB-AUD-005 — Architecture diagram cache separation

Correct the Mermaid component diagram in:

`docs/ARCHITECTURE.md`

Represent the following as distinct components:

1. Hugging Face model artifact cache.
2. Persisted directory index cache.

Explain their different purposes:

### Model artifact cache

Contains model configuration, tokenizer files and model weights required for local neural inference.

### Directory index cache

Contains persisted document catalogs, passages, embeddings, lexical indexes, provenance and compatibility metadata.

Ensure the diagram accurately represents their independent lifecycles and relationships to the application.

Review other architecture diagrams for the same ambiguity.

### Acceptance criteria

- Distinct Mermaid node identifiers are used.
- Model and document index caches are visually separate.
- Diagram connections match actual implementation.
- No architectural behavior is changed.

## 10. SB-AUD-006 — Chapter 12 reproducibility

Correct the persistence tutorial:

`tutorial/12-persistent-directory-indexes-and-performance.md`

The current instructions configure the directory environment for one process but omit the required configuration from subsequent commands executed in another terminal.

Provide complete executable instructions for:

### Terminal 1

- Set the directory source.
- Set the public document root.
- Set the dataset name.
- Set an isolated temporary index directory.
- Configure the required model environment.
- Start the application.

### Terminal 2

- Establish the same directory configuration.
- Inspect the correct persisted index.
- Demonstrate cache-only behavior.
- Demonstrate rebuild using the correct configuration.
- Verify that the expected cache is being accessed.

Use actual supported commands and configuration variables.

Clearly distinguish operations that require model inference from operations that only inspect persisted metadata.

Do not instruct readers to remove or replace an index currently being used by a running application without explaining the lifecycle implications.

Provide expected output and common troubleshooting guidance.

### Acceptance criteria

Execute the corrected instructions using two clean shell environments.

Verify:

- The initial directory index is created.
- The correct index is inspected.
- Cache-only loading succeeds.
- Rebuild uses the intended directory source.
- No ambient directory variables are required.
- No private source collections are used.
- Temporary artifacts are removed safely.

Record actual commands and results.

## 11. Standalone educational example improvements

Address the educational gaps identified by the independent audit.

These examples are instructional additions, not new application features.

### Chapter 09 — Minimal hybrid retrieval example

Create:

`backend/examples/simple_hybrid.rs`

Demonstrate:

- Two small ranked result lists.
- Semantic and lexical ranking.
- Reciprocal rank fusion.
- The effect of an item appearing in both lists.
- Deterministic ordering.
- The conceptual distinction between fusion and identifier enforcement.

Use the existing implementation where appropriate.

If a simplified formula is demonstrated separately, explicitly distinguish it from the complete application algorithm.

Provide a short hand-checkable example.

Update Chapter 09 with:

- Complete source explanation.
- Execution command.
- Expected output.
- Relationship to the reusable hybrid implementation.
- Relationship to the larger benchmark.

### Chapter 10 — Minimal directory loading example

Create:

`backend/examples/simple_directory.rs`

Demonstrate:

- Loading a small public document directory.
- Supported file types.
- Relative source paths.
- Document identities.
- Source provenance.
- Exclusion behavior.
- Deterministic document ordering.

Prefer existing reusable source-loading functions.

Use committed public fixtures or safely generated temporary documents.

Do not require a private document directory.

Do not perform unnecessary model inference.

Update Chapter 10 with complete execution instructions and expected output.

### Chapter 13 — Minimal contextual enrichment example

Create:

`backend/examples/simple_contextual_enrichment.rs`

Demonstrate the difference between:

- Original passage text.
- Heading hierarchy.
- Semantic retrieval input.
- BM25 retrieval input.
- Context token budgets.
- Source-grounded identifier evidence.

Use a small deterministic example.

Explain why adding heading context is not generative AI.

Demonstrate that the original source passage remains unchanged.

Update Chapter 13 with complete execution instructions and expected output.

### Example constraints

- Keep examples small and readable.
- Prefer existing public APIs.
- Do not refactor core modules merely to support an example.
- Do not add new dependencies.
- Do not duplicate substantial application logic.
- Do not present simplified examples as complete production implementations.
- Verify every example by executing it.

If an example cannot be implemented cleanly within these constraints, document the limitation and request approval rather than redesigning the application.

## 12. Tutorial troubleshooting improvements

Review the audit observations for Chapters 05–07 and 11–13.

Add concise troubleshooting guidance covering relevant issues such as:

- Missing model files.
- Incorrect offline configuration.
- Missing indexes.
- Existing indexes requiring explicit rebuild.
- Incorrect working directories.
- Backend connection failures.
- Incorrect document-root configuration.
- Cache incompatibility.
- Missing environment variables.
- Expected differences between semantic and lexical results.

Avoid duplicating the entire run-and-test guide.

Link to the authoritative documentation for detailed instructions.

## 13. Preserve the AI-assisted learning history

Update:

`prompts/README.md`

Preserve the actual Phase 15 execution sequence:

1. `15-independent-architecture-research-and-educational-audit.md`
2. `15-continuation-01.md`
3. `15-continuation-02.md`
4. `15a-audit-remediation.md`

Include continuation prompt files only when their original contents are available.

Do not invent missing historical continuation prompts.

Explain that continuation prompts resumed incomplete audit work without changing the original audit scope.

Identify:

- Codex as the independent Phase 15 reviewer.
- DeepSeek as the Phase 15A remediation agent.
- The product owner as the authority approving scope and risk decisions.
- Phase 15B as the subsequent independent verification phase.

Update the learning-path matrix and documentation inventory.

## 14. Research preservation

Verify that Phase 15A does not change:

- Historical benchmark artifacts.
- Relevance judgments.
- Experimental configurations.
- Reported measurements.
- Research conclusions.
- Existing research chart data.
- Tested historical revisions.

Do not rerun historical benchmarks simply to replace existing measurements.

If current verification produces different timing observations, record them separately.

Verify that documentation improvements do not accidentally strengthen unsupported research claims.

## 15. Independent audit preservation

Do not rewrite Codex's original observations or severity classifications.

Create a separate remediation disposition record:

`docs/audit/PHASE-15A-FINDING-DISPOSITIONS.md`

For each finding include:

- Finding ID.
- Original auditor severity.
- Product-owner severity, if different.
- Approved remediation.
- Files changed.
- Verification evidence.
- Remaining limitations.
- Proposed closure status.
- Phase 15B verification requirement.

Use the status:

`Remediated — pending independent verification`

Do not claim that DeepSeek's implementation verification constitutes independent audit closure.

For SB-AUD-002, distinguish restoration of prompt availability from verification of historical provenance.

## 16. Regression verification

Run:

- Rust formatting verification.
- Clippy with warnings denied.
- Full Rust release test suite.
- Python reference tests.
- Rust embedding parity tests.
- New identifier regression tests.
- New standalone examples.
- Frontend type checking.
- Frontend linting.
- Frontend production build.
- Frontend fixture tests.
- Real-backend browser integration tests.
- Corrected Chapter 12 workflow.
- Development and production listener verification.
- Relative documentation link validation.
- Anchor-aware documentation validation.

Run the preserved Phase 15 independent verification scripts where relevant:

- Identifier and BM25 check.
- Incremental lifecycle check.
- Persistence adversarial check.
- Research calculation check.

Do not modify those scripts to hide failures.

Record all actual test counts and exit statuses.

Distinguish environmental restrictions from implementation defects.

## 17. Normal demonstration preservation

Confirm the normal application remains available with:

- Backend port 8080.
- Frontend port 3000.
- Loopback frontend binding.
- Loopback backend binding.
- Synthetic document source.
- 48 documents.
- 48 passages.
- Fixed-token chunking.
- 128-token windows.
- 16-token overlap.
- Tail balancing disabled.
- Semantic contextual enrichment disabled.
- BM25 contextual enrichment disabled.

Restart the frontend only if necessary to apply the corrected binding.

Do not unnecessarily restart the backend.

Verify representative semantic, BM25, hybrid and exact-identifier searches.

Remove temporary verification processes and artifacts.

## 18. Documentation reconciliation

Update current documentation where affected by the approved remediation:

- Root README.
- Tutorial index.
- Prompt index.
- Architecture guide.
- Configuration guide.
- Run-and-test guide.
- API documentation.
- Implementation roadmap.
- Learning-path matrix.
- Documentation inventory.
- Relevant tutorial chapters.

Keep historical reports identifiable as historical records.

Do not rewrite the independent audit to imply that findings never existed.

## 19. Required closeout deliverables

Create:

### `docs/audit/PHASE-15A-REMEDIATION-CLOSEOUT.md`

Include:

- Starting revision.
- Approved scope.
- Product-owner decisions.
- Implementation summary.
- Finding-by-finding remediation.
- Educational improvements.
- Test results.
- Listener verification.
- Tutorial reproduction results.
- Documentation verification.
- Historical evidence preservation.
- Remaining limitations.
- Phase 15B handoff.

### `docs/audit/PHASE-15A-FINDING-DISPOSITIONS.md`

Include the complete disposition of all six approved findings.

### `docs/audit/PHASE-15A-VERIFICATION-RESULTS.md`

Record commands, actual outputs, test counts, environment and evidence supporting remediation.

Update the audit navigation index to link these new documents.

## 20. Git and completion report

Create appropriately scoped commits separating:

1. Audit-related application and documentation corrections.
2. Standalone educational examples and tutorial improvements.
3. Remediation evidence and documentation reconciliation.

Preserve existing user changes and do not include unrelated modifications.

Report:

- Starting revision.
- Ending revision.
- Commit identifiers.
- Working-tree status.
- Files created and modified.
- Findings remediated.
- Findings requiring additional owner decisions.
- New examples.
- Automated test totals.
- Independent verification-script results.
- Documentation validation results.
- Normal application status.
- Remaining limitations.

Explicitly confirm:

- No historical benchmark measurements were changed.
- No retrieval algorithms were redesigned.
- No model configuration was changed.
- No production infrastructure was introduced.
- No independent audit evidence was overwritten.
- No publication or push occurred.

Stop after Phase 15A.

Await independent Codex verification in Phase 15B.