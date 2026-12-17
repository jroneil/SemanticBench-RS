# SemanticBench-RS development prompts

This directory preserves the human-authored objectives, scope boundaries,
acceptance criteria and verification requirements used to direct AI coding
assistants during the project. It is a **historical development record**, not a
live instruction manual and not a set of automatically executable scripts.

The finished application does not depend on these prompts or on a hosted AI
assistant at runtime. It uses a local pretrained embedding model for document
and query embeddings, deterministic retrieval and conventional application
software. The prompts are the basis of the **AI-assisted learning path**; they
are not required for the [traditional tutorial](../tutorial/README.md) or for
using the completed application.

## How to use this history

A reader reproducing the development journey should:

1. Read the chapter/guide and the [learning-path matrix](../docs/LEARNING-PATH-MATRIX.md).
2. Check out the appropriate historical revision or tag in an isolated worktree.
3. Read the prompt's objective, scope boundaries, acceptance criteria and
   verification sections before running an assistant.
4. Provide the prompt to the assistant in a controlled checkout, with the
   existing source and test state preserved.
5. Review the diff, run the stated verification and reject changes outside the
   prompt's scope.
6. Commit only after human review. Preserve the prompt itself unchanged.

The prompts assume the earlier phases exist. They are not independent greenfield
instructions. AI execution is not a substitute for human decisions about scope,
architecture, licensing, data protection, research claims or release.

## Prompt types

The preserved files mix several kinds of work:

- **Implementation prompts** build a chapter or phase (for example, Chapters
  01–08 and Phases 09–14).
- **Follow-up/corrective prompts** explain or improve an existing chapter or
  example (for example, `02A`, `03A`, `05A` and `08a`).
- **Research prompts** produce white papers or analyses (`11a`, `12a`, `13a`
  and `14b`).
- **Documentation reconciliation prompts** bring the tutorial, README and
  supporting documentation into agreement with the implemented application
  (`14c`).
- **Independent audit prompts** created the Phase 15 review, executed by Codex.
  The two continuation prompts resumed that incomplete audit without changing
  its scope. **Phase 15A remediation** was performed by DeepSeek under a
  product-owner-approved prompt after the audit; **Phase 15B** independently verified the remediation. **Phase 16** is the
  product-owner-authorized publication preparation; publication itself remains
  subject to owner approval.

## Execution order

The table below is the preserved execution order, not simply alphabetical or
numeric filename order. The key exceptions are called out explicitly:

| Order | Prompt | Phase/output | Type | Notes |
|---:|---|---|---|---|
| 1 | [`01-project-foundation.md`](01-project-foundation.md) | Foundation and Chapter 1 | Implementation | Initial repository baseline and tutorial chapter |
| 2 | [`02-python-reference.md`](02-python-reference.md) | Chapter 2 | Implementation | Python reference embeddings |
| 3 | [`02A-python-reference-simple.md`](02A-python-reference-simple.md) | Chapter 2 follow-up | Corrective/educational | Adds the small `simple.py` explanation; not a new phase |
| 4 | [`03-rust-candle-inference.m`](03-rust-candle-inference.m) | Chapter 3 | Implementation | The preserved filename has a `.m` extension; it is not renamed |
| 5 | [`03A-rust-candle-inference-simple.md`](03A-rust-candle-inference-simple.md) | Chapter 3 follow-up | Corrective/educational | Expands the reusable Rust embedder explanation |
| 6 | [`04-numerical-parity.md`](04-numerical-parity.md) | Chapter 4 | Implementation/verification | Python/Rust parity |
| 7 | [`05-semantic-search.md`](05-semantic-search.md) | Chapter 5 | Implementation | Semantic search |
| 8 | [`05A-semantic-search-explain`](05A-semantic-search-explain) | Chapter 5 follow-up | Corrective/educational | Preserved without an extension; not renamed |
| 9 | [`06-bm25-keyword-search.md`](06-bm25-keyword-search.md) | Chapter 6 | Implementation | BM25 |
| 10 | [`07-axum-rest-api.md`](07-axum-rest-api.md) | Chapter 7 | Implementation | Axum API |
| 11 | [`08-nextjs-search-interface.md`](08-nextjs-search-interface.md) | Chapter 8 | Implementation | Next.js frontend |
| 12 | [`08a-run-and-test-documentation.md`](08a-run-and-test-documentation.md) | Startup/testing documentation | Documentation follow-up | Expands installation and testing instructions |
| 13 | [`09-identifier-aware-hybrid-retrieval.md`](09-identifier-aware-hybrid-retrieval.md) | Phase 09 | Implementation | **Restored content supplied by the product owner**; historical provenance not independently verified. The independent audit at `b16060d` found the committed file empty (SB-AUD-002) |
| 14 | [`10-configurable-document-directory.md`](10-configurable-document-directory.md) | Phase 10 | Implementation | Directory source |
| 15 | [`11-heading-aware-chunking.md`](11-heading-aware-chunking.md) | Phase 11 | Implementation | Heading-aware chunking |
| 16 | [`11a-chunking-strategy-whitepaper.md`](11a-chunking-strategy-whitepaper.md) | Phase 11A | Research | Paper 02 |
| 17 | [`12-persistent-directory-indexes-and-performance.md`](12-persistent-directory-indexes-and-performance.md) | Phase 12 | Implementation | Persistent indexes |
| 18 | [`13-contextual-passage-enrichment.md`](13-contextual-passage-enrichment.md) | Phase 13 | Implementation | Tail balancing and context |
| 19 | [`13a-contextual-passage-enrichment-whitepaper.md`](13a-contextual-passage-enrichment-whitepaper.md) | Phase 13A | Research | Paper 04 |
| 20 | [`12a-index-persistence-and-performance-whitepaper.md`](12a-index-persistence-and-performance-whitepaper.md) | Phase 12A | Retrospective research | Paper 03; executed **after** the Phase 13A work, despite the 12A filename |
| 21 | [`14-incremental-document-indexing.md`](14-incremental-document-indexing.md) | Phase 14 | Implementation | Schema 3 and incremental indexing |
| 22 | [`14b-introductory-ai-architecture-whitepaper.md`](14b-introductory-ai-architecture-whitepaper.md) | Paper 00 | Retrospective research | **Paper 00 is reading order 00, not execution order.** This is the prompt that created it, executed after Phase 14 |
| 23 | [`14c-tutorial-and-readme-reconciliation.md`](14c-tutorial-and-readme-reconciliation.md) | Phase 14C | Documentation reconciliation | Tutorial/README/documentation alignment and Phase 15 handoff; not an application feature phase |
| 24 | [`14a-incremental-indexing-whitepaper.md`](14a-incremental-indexing-whitepaper.md) | Phase 14A | Research | Paper 05, written after Phase 14C; retrospective research, not application behavior |
| 25 | [`15-independent-architecture-research-and-educational-audit.md`](15-independent-architecture-research-and-educational-audit.md) | Phase 15 | Independent audit | Executed by **Codex**; audit findings and verification evidence, no remediation |
| 26 | [`15-continuation-01.md`](15-continuation-01.md) | Phase 15 continuation | Audit continuation | Resumed incomplete audit work; did not change the original audit scope or remediate findings |
| 27 | [`15-continuation-02.md`](15-continuation-02.md) | Phase 15 continuation | Audit continuation | Continued the same audit; preserved findings and verification; did not change scope |
| 28 | [`15a-audit-remediation.md`](15a-audit-remediation.md) | Phase 15A | Approved remediation | Executed by **DeepSeek** after product-owner approval; Phase 15B independently verified the remediation |
| 29 | [`15b-independent-remediation-verification.md`](15b-independent-remediation-verification.md) | Phase 15B | Independent verification | Codex independently verified Phase 15A and recorded finding dispositions |
| 30 | [`16-final-publication-preparation.md`](16-final-publication-preparation.md) | Phase 16 | Publication preparation | Clean-room, educational, privacy, license, dependency, documentation and release-preparation verification |
| 31 | [`16a-privacy-remediation-and-release-closeout.md`](16a-privacy-remediation-and-release-closeout.md) | Phase 16A | Privacy remediation | Sanitize current-tree private project references, assess Git history, preserve research evidence and prepare release closeout |
| 32 | [`16B-final-documentation-consistency-and-publication-review.md`](16B-final-documentation-consistency-and-publication-review.md) | Phase 16B | Documentation review | Resolve documentation inconsistencies and assess publication readiness |

The numeric prefixes are a preservation convention, not a guarantee of
chronology. Git history, completion reports and the white-paper register are
authoritative when they disagree with a filename. In particular, `12a` is a
retrospective prompt executed after the Phase 13A work, and `14b` belongs after
Phase 14 even though its output is numbered Paper 00.

## Paper 00 and the 00a/14b rename

Paper 00 is a conceptual introduction; its reading order is **00**. The prompt
that created it is **14b**, executed after the Phase 14 implementation. When
Paper 00 was first committed, that same prompt content was preserved at
`prompts/00a-ai-architecture-whitepaper.md`. The current tree tracks it under
the execution-order name [`14b-introductory-ai-architecture-whitepaper.md`](14b-introductory-ai-architecture-whitepaper.md).

The content is unchanged. The Paper 00 links use the execution prompt, and the
[white-paper register](../docs/whitepapers/README.md) records the reading-order
versus execution-order distinction. The historical prompt itself still refers
to the `00a` filename it requested; that instruction is preserved rather than
rewritten.

## Phase 15 audit and Phase 15A remediation

The independent Phase 15 audit was performed by **Codex** and recorded in
[docs/audit/](../docs/audit/README.md). Its findings and original severity
classifications are preserved. The two continuation prompts resumed incomplete
audit work; they preserved completed verification, did not change the original
audit scope and did not remediate findings.

The **product owner** reviewed the audit, approved the six remediation findings,
and set the operating scope and risk decisions. **DeepSeek** implemented Phase
15A under [15a-audit-remediation.md](15a-audit-remediation.md). The original
audit record and the Phase 15A disposition/closeout records are separate. Phase
Phase 15B independently verified the remediation; its [prompt](15b-independent-remediation-verification.md), closure and verification records are committed. Phase 16 is the product-owner-authorized publication preparation; its [prompt](16-final-publication-preparation.md) and readiness records are separate.

## Missing or incomplete prompt records

- **Phase 09:** the prompt file is present in the current tree as restored
  content supplied by the product owner. The independent Phase 15 audit at
  `b16060d` found the committed file empty (SB-AUD-002). The restored text
  addresses Phase 09; its historical provenance is not independently verified.
  It is not labeled as an authenticated original. The audit finding and the
  restored state are distinguishable in [docs/audit/README.md](../docs/audit/README.md)
  and the Phase 15A dispositions.
- **Phase 14A:** the prompt is preserved at
  [`14a-incremental-indexing-whitepaper.md`](14a-incremental-indexing-whitepaper.md);
  Paper 05 is committed. The Phase 14 guide and benchmark remain the
  implementation evidence.
- **Paper 01:** no numbered Markdown Paper 01 is committed. The
  [preliminary paraphrase study](../docs/whitepapers/semantic-search-paraphrase-sensitivity.md)
  is an unnumbered companion; it is not promoted to Paper 01. Paper 05 is
  committed.
- **Phase 15B:** the independent verification and [prompt](15b-independent-remediation-verification.md) are committed. The Phase 15 audit and its continuation prompts concluded; Phase 15A remediation is documented separately. Phase 16 publication preparation is complete; publication remains owner-controlled.

These are documentation/education gaps, not evidence that the missing work was
completed. The [Phase 14C report](../docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md) is the historical reconciliation record; current status is in [Phase 16 publication readiness](../docs/PHASE-16-PUBLICATION-READINESS.md).

## Starting state, deliverables and verification

Each implementation prompt states its starting revision or required phase. In
general:

- Start from the repository state after the preceding phase, not from the final
  application, unless the prompt explicitly says it is a retrospective study.
- Preserve earlier phase behavior, artifacts, datasets, labels and default
  demonstrations.
- Produce code, tests, examples, evidence and documentation as requested.
- Run formatting, lint, focused tests and the relevant regression checks.
- Update the matching tutorial chapter and guide, or record the documentation
  gap.
- Keep historical benchmark artifacts and the original prompt text unchanged.

The [run-and-test guide](../docs/RUN-AND-TEST.md) contains the current commands.
The prompt's own verification section is authoritative for the historical
change being reproduced. Do not claim a check that was not run.

## Human review and commit boundaries

The prompts were not autonomous release instructions. The author supplied scope,
architecture, priorities, review and decisions. A practical boundary is:

1. Preserve the prompt and the starting revision.
2. Let the assistant implement only the requested scope.
3. Review the diff for application behavior, claims, licensing and private data.
4. Run the stated verification.
5. Replace or reject unsupported claims and generated artifacts.
6. Commit the prompt, implementation, tests, evidence and documentation as a
   coherent phase boundary.

The repository records owner review and automated verification. It does not
claim a formal independent peer-review process for these prompts. The
author-reported estimate that AI assistants performed approximately 98% of
execution effort under human direction is an author estimate, not an
independent productivity measurement.

## Prompt execution versus learning order

- The **traditional tutorial** is the build path and starts at
  [Chapter 01](../tutorial/01-hugging-face.md).
- **Paper 00** is the conceptual research starting point. It was written after
  Phase 14.
- The **development prompt sequence** is chronological as listed above. Prompt
  14b created Paper 00, prompt 14c reconciled the documentation, and prompt 14a
  created Paper 05 after that reconciliation. Phase 15 was the independent Codex
  audit with two continuations; Phase 15A is the product-owner-approved
  remediation by DeepSeek; Phase 15B is the independent remediation verification; Phase 16 is the publication preparation.
- The **white-paper reading order** is Paper 00, then Paper 02, Paper 03,
  Paper 04 and Paper 05; Paper 01 is not a committed numbered paper. The
  [white-paper register](../docs/whitepapers/README.md) records the actual
  publication chronology and the unnumbered companion.

## Related documents

- [Tutorial index](../tutorial/README.md)
- [Learning-path cross-reference matrix](../docs/LEARNING-PATH-MATRIX.md)
- [White-paper register](../docs/whitepapers/README.md)
- [Paper 00 — AI Where It Matters](../docs/whitepapers/00-ai-where-it-matters.md)
- [Phase 14C reconciliation report](../docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md)
- [Run-and-test guide](../docs/RUN-AND-TEST.md)
- [Architecture](../docs/ARCHITECTURE.md)
- [Phase 15 audit](../docs/audit/README.md)
- [Phase 15A remediation closeout](../docs/audit/PHASE-15A-REMEDIATION-CLOSEOUT.md)

Phase 15B outcomes are in the [independent verification](../docs/audit/PHASE-15B-INDEPENDENT-VERIFICATION.md) and [finding closure](../docs/audit/PHASE-15B-FINDING-CLOSURE.md). Phase 16 records are the [publication readiness](../docs/PHASE-16-PUBLICATION-READINESS.md), [verification results](../docs/PHASE-16-VERIFICATION-RESULTS.md), [clean-install verification](../docs/PHASE-16-CLEAN-INSTALL-VERIFICATION.md), [educational acceptance](../docs/PHASE-16-EDUCATIONAL-ACCEPTANCE.md) and [privacy/license review](../docs/PHASE-16-PRIVACY-AND-LICENSE-REVIEW.md). Phase 16A records are the [privacy remediation](../docs/PHASE-16A-PRIVACY-REMEDIATION.md), [history assessment](../docs/PHASE-16A-HISTORY-ASSESSMENT.md), [verification results](../docs/PHASE-16A-VERIFICATION-RESULTS.md) and [release readiness](../docs/PHASE-16A-RELEASE-READINESS.md).
