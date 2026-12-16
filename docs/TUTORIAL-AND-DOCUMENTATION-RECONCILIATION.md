# Tutorial and documentation reconciliation — Phase 14C

**Status:** Phase 14C documentation reconciliation complete. The independent Phase 15 architecture, research and educational audit has **not** been performed. This is a documentation task; no application feature or behavior was changed.

**Starting revision:** `98acd7518736a58763f63295b12d877de7015cae`  
**Application/referenced implementation revision:** `98acd7518736a58763f63295b12d877de7015cae` (Phase 14 implementation `400dd96a938a706e64b30d5742788acdba23451f`; Paper 00/docs `98acd75`)  
**Final documentation revision:** the Phase 14C reconciliation commit that contains this report. The final answer records its hash; the working tree was clean after that commit.  
**Starting working tree at Phase 14C:** the Paper 00 prompt had been removed from `prompts/00a-ai-architecture-whitepaper.md` and the same content was present as untracked `prompts/14b-introductory-ai-architecture-whitepaper.md`; the Phase 14C prompt was untracked at `prompts/14c-tutorial-and-readme-reconciliation.md`. No application code was modified at the start of this phase.

## 1. Scope and constraints

The reconciliation covered the root README, tutorial chapters and landing page, tutorial navigation, implementation guides, prompt history, white-paper index, architecture, benchmark methodology, installation/testing instructions, configuration, API, datasets, standalone examples, reference Python and frontend documentation. Current source code and committed evidence were treated as authoritative. Historical prompts, phase guides, benchmark artifacts, private-safe records and earlier papers were preserved; obsolete current-status statements were corrected with historical notes where the original document itself is historical.

No application code, model inference, retrieval algorithm, persistence behavior, incremental behavior, default configuration, label, dependency or external resource was changed. No Phase 15 audit work was started. No push occurred.

## 2. Documentation inventory

The full document/authority map is [DOCUMENTATION-INVENTORY.md](DOCUMENTATION-INVENTORY.md). It records purpose/audience, phase, historical or current status, related source/evidence and gaps. The [learning-path matrix](LEARNING-PATH-MATRIX.md) is the per-chapter/phase/prompt/example/dataset/benchmark/paper map.

Summary at the start of Phase 14C:

- The traditional tutorial had Chapters 01–08. Phases 09–14 existed as detailed guides and prompts, not tutorial chapters.
- The root README and tutorial index described the project only through the Phase 13/early Phase 14 state and had an unresolved “Chapter 10 Publishing” plan.
- There was no prompt index, no consolidated configuration/API reference, no learning-path matrix and no Phase 14C inventory.
- Paper 00 was committed after Phase 14; Paper 02, Paper 03 and Paper 04 were committed. No numbered Paper 01, no Paper 05/Phase 14A, and no Phase 15 audit were present.
- The Phase 09 prompt was empty; prompt `14a` was absent; the Paper 00 prompt was renamed from `00a` to `14b`.
- The implementation supported synthetic and directory sources, heading-aware chunking, schema-3 persistence, contextual enrichment and document-level incremental indexing.

## 3. Tutorial coverage and chapter reconciliation

The tutorial now has **14 chapters**:

- Chapters 01–08: the historical progressive build sequence.
- Chapters 09–14: guided implementation studies of Phases 09–14. These are explicitly **not** from-scratch build tutorials; the detailed Phase guides remain the reference.

Updates:

- All 14 chapters have a chapter-navigation block with previous/tutorial-index/next links.
- Chapters 01–08 have a historical-scope note. Existing Git tags are `chapter-01` through `chapter-06` and `chapter-08`; no `chapter-07` or `chapter-09`–`chapter-14` tags exist.
- Chapters 09–14 were created with learning objectives, prerequisites, concepts, architecture/files, executable examples, commands, expected output, integration, testing, troubleshooting, observations, limitations, exercises, prompt/paper links, summary and navigation.
- The empty Phase 09 prompt and the absence of minimal dedicated hybrid/directory examples are recorded as gaps rather than filled with invented content.
- The old planned “Chapter 10 Publishing” was not a tutorial chapter. Chapter 10 is now the configurable-directory chapter; external publication remains future.

The detailed chapter/phase/evidence mapping and the known example gaps are in [LEARNING-PATH-MATRIX.md](LEARNING-PATH-MATRIX.md).

## 4. Prompt and research reconciliation

- [prompts/README.md](../prompts/README.md) now documents purpose, use, prompt types, execution order, dependencies, review points, commit boundaries and a Paper 00 reading-order/execution-order distinction.
- The Paper 00 prompt's content is preserved unchanged. It was committed as `00a`; this tree tracks the execution-order file as `14b`. The current Paper 00 links use 14b. The historical prompt itself still mentions 00a and is not rewritten.
- Prompt `09-identifier-aware-hybrid-retrieval.md` is empty; `14a` is absent; no Phase 15 audit prompt was executed.
- The research register now records Paper 01's unpublished/un-numbered status and Paper 05/Phase 14A's absence. The unnumbered preliminary paraphrase study is preserved, not promoted to Paper 01.
- The publication chronology is preserved: Paper 04 and the retrospective Paper 03 retain their recorded relationship; Paper 00 is a later retrospective reading-order introduction.
- The Paper 00 figure label was updated from the execution-alias “Prompts 00a” to “Prompts 14b”; the figure's conceptual content is unchanged. This is a current navigation correction, not a new research finding.

## 5. README, configuration, API, RUN, architecture and benchmark documentation

- Root README rewritten as the authoritative entry point: project introduction, distinguishing features, neural/deterministic boundary, three learning paths, quick start, search, directory indexing, architecture, selected findings, repository organization, testing, AI-assisted methodology, limitations, license and future work.
- Tutorial README rewritten as the tutorial landing page: audience, prerequisites, chapter sequence, historical tags, completed application, executable examples, companion paths and verification links.
- [CONFIGURATION.md](CONFIGURATION.md) created from the actual environment parsing: backend, synthetic, directory, chunking/context, persistence modes, frontend, offline and index compatibility.
- [API.md](API.md) created from the actual Axum routes and payloads: health, info, semantic/BM25/hybrid/comparison, documents, error responses, provenance and `last_index_operation` versus current state.
- [RUN-AND-TEST.md](RUN-AND-TEST.md) updated with configuration/API/matrix links and a Phase 14C verification record.
- [ARCHITECTURE.md](ARCHITECTURE.md) updated with neural, document-preparation, semantic, BM25, hybrid and persistent lifecycle descriptions and the incremental lifecycle diagram, plus links to the current references.
- [BENCHMARK-METHODOLOGY.md](BENCHMARK-METHODOLOGY.md) gained an artifact register covering parity reports, chapter-05–14 artifacts and raw/private-safe evidence; it now explicitly records the absence of a dedicated Phase 10 benchmark and the Phase 14C no-new-benchmark policy.
- [IMPLEMENTATION.md](IMPLEMENTATION.md) rewritten as the current 01–14 roadmap with historical notes. [PRD.md](PRD.md), [AGENTS.md](../AGENTS.md) and the plain-English explainer received historical/current-scope notes. The frontend README and `backend/document-source.example.env` were reconciled.
- The README no longer links the unused Tantivy resource; dependency/project facts were kept to the actual stack.

## 6. Obsolete information corrected

The following current-facing contradictions were corrected:

- Root status still described only Chapters 1–8 and Phase 13/early Phase 14; the current tutorial is 01–14.
- Tutorial README described Phase 09–14 as “outside the numbered tutorial chapters” and retained the old “Chapter 10 Publishing” plan. Chapters 09–14 now exist; Chapter 10 is directories; publishing is future.
- `docs/IMPLEMENTATION.md` retained “outside the numbered tutorial chapters” and “planned Chapter 10 publishing” statements; the current roadmap and historical note replace them.
- `docs/10` stated that directory work was outside the tutorial; it now links Chapter 10.
- Paper 00/register prompt links and the Paper 00 figure used the removed `00a` alias; current links and figure label use `14b`. The historical prompt content is unchanged.
- Root README's quick-start `semantic_search -- build` and `bm25_search -- build` fail when the indexes already exist. The README now documents `-- rebuild` or skipping; the commands were verified both ways.
- The frontend README described only synthetic data; it now records directory, persistence/incremental, context and API/config references.
- The example env file omitted `incremental` from the allowed modes; it now includes it.
- The plain-English introduction called hybrid a “next enhancement” even though it is implemented; a current-scope note and wording correction were added.
- The AGENTS and PRD original plans were not silently rewritten; current-status/historical notes explain their relationship to the completed implementation.
- The Paper 01/Paper 05 absence and the Phase 09 prompt gap were made explicit rather than left implicit.

## 7. Verification performed

Representative verification on 2026-12-16 (not a full historical reconstruction):

- **Rust tests:** `cargo test --release --manifest-path backend/Cargo.toml --locked --offline` passed **83 tests**, including the 12 incremental tests.
- **Normal application:** `127.0.0.1:8080` healthy; `127.0.0.1:3000` returned 200; synthetic **48 documents/48 passages**, fixed **128/16**, tail balancing and context disabled; `last_index_operation` null. The normal demonstration remained in place after temporary experiments.
- **Searches:** semantic and BM25 for `vendor sent us bad parts`; hybrid `SPEC-482` returned `identifier.found: true` and `QIN-001` with `identifier_match: true`; compare-all and `/api/documents` were exercised.
- **Python reference:** `simple.py` and `reference.py --output /tmp/phase14c-minilm.json` ran with the cached pinned model. The temporary output was not committed.
- **Rust examples:** `simple`, `chunking_demo`, `simple_incremental_index`, `persistence_demo` and `benchmark_hybrid` executed. `benchmark_hybrid` writes the committed chapter-09 artifact; that artifact was restored immediately after the run. `persistence_demo` used a temporary workspace, removed after inspection.
- **Quick-start index behavior:** `semantic_search -- build` and `bm25_search -- build` returned “index exists; use rebuild” on the existing indexes; `-- rebuild` succeeded for both. The 48/48 synthetic state remained.
- **Directory configuration:** a temporary directory server indexed `datasets/chunking/docs` into 10 documents/69 passages with heading 128/0, no tail/context; compare-all returned `operations/receiving.md`. The temp cache was removed.
- **Persistence/incremental commands:** `index inspect` reported schema 3, catalog, fingerprint and full operation metadata; `index rebuild` produced a new generation; `index plan` reported source unchanged, compatible and 69 reusable passages/embeddings. A `cache-only` server loaded the index; an `incremental` server also loaded the unchanged index. The temp cache was removed.
- **Not rerun:** the full Phase 09/11/12/13/14 benchmark matrices, every tutorial chapter from a fresh clone, and frontend fixture/integration suites. Their committed evidence and prior verification records remain authoritative. No duplicate benchmark evidence was generated. `npm ci` and the initial model download were not re-executed because dependencies/model cache were already present.
- **Links:** repository-wide Markdown validation at the end of Phase 14C checked **137 files** and found **0 broken links**. The link validation follows the report creation and final edits; see the final commit.
- **Whitespace/diff:** `git diff --check` was clean at the final review; the final diff was documentation-only.

## 8. Clean-reader walkthrough (representative)

A new-reader walkthrough was performed in the current checkout, not in a fresh clone:

1. Root README explains the project and the three learning paths.
2. The first tutorial chapter is identified as Chapter 01.
3. Prerequisites, toolchain observations and model-preparation commands are present.
4. The default 48-document/48-passage application can be started and queried.
5. Example queries `SPEC-482`, `SPEC-452` and `vendor sent us bad parts` exercise hybrid, missing-identifier and semantic/BM25 comparison behavior.
6. Standalone examples are listed by actual name and can be located.
7. Test instructions are in RUN-AND-TEST and each chapter.
8. Benchmark reproduction and the artifact register are linked.
9. The prompt sequence is in prompts/README.
10. Paper 00 is identified as the conceptual starting point.
11. Directory configuration was exercised with the public collection.
12. Persistent/incremental modes and the read-only plan were exercised.

Not verified: every chapter from a clean clone, full pip/npm dependency installation, the complete historical benchmark matrix and the frontend browser test suites in this phase. Those limitations are not hidden.

## 9. Remaining documentation and educational gaps

- Phase 09 prompt file is empty; the original prompt text is unavailable.
- No Phase 14A/Paper 05 is committed; no `14a` prompt exists.
- No numbered Paper 01 is committed; the preliminary paraphrase study remains unnumbered.
- No `chapter-07` or `chapter-09`–`chapter-14` Git tags exist; Chapters 09–14 are guided implementation studies, not from-scratch build tutorials.
- No minimal standalone hybrid API example and no minimal standalone directory-loader example exist.
- The current checkout could not be reconstructed as a clean clone in this phase; dependency/model-cache steps were not rerun.
- Frontend fixture/integration suites were not rerun in Phase 14C; availability and real API behavior were checked.
- External publication/HF Space, broader independently labeled evaluation and the independent Phase 15 audit remain future.
- Process-startup timing is not measured by the Phase 14 library harness; prior Phase 12 evidence is the process reference.

## 10. Phase 15 audit handoff

**Current authoritative documentation:**

- [Root README](../README.md) — introduction, quick start, three paths, findings, limitations.
- [Tutorial README](../tutorial/README.md) and Chapters 01–14 — build/guided learning path.
- [prompts/README.md](../prompts/README.md) — execution order, types, review, alias and gaps.
- [White-paper register](whitepapers/README.md) — Paper 00/02/03/04, unnumbered study, missing Paper 01/05 and chronology.
- [CONFIGURATION.md](CONFIGURATION.md), [API.md](API.md), [ARCHITECTURE.md](ARCHITECTURE.md) and [RUN-AND-TEST.md](RUN-AND-TEST.md).
- [BENCHMARK-METHODOLOGY.md](BENCHMARK-METHODOLOGY.md) and the committed artifacts.
- [LEARNING-PATH-MATRIX.md](LEARNING-PATH-MATRIX.md) and [DOCUMENTATION-INVENTORY.md](DOCUMENTATION-INVENTORY.md).

**Implementation revision:** `98acd7518736a58763f63295b12d877de7015cae`. The Phase 14C documentation commit changes documentation only.

**Completed tutorial chapters:** 01–14 (01–08 build; 09–14 guided implementation studies).

**Development prompt sequence:** see [prompts/README.md](../prompts/README.md). Paper 00 is reading order 00 but its execution prompt is 14b. `12a` is a retrospective research prompt executed after Phase 13A. The Phase 09 prompt is empty.

**White-paper collection:** Paper 00, Paper 02, Paper 03, Paper 04 and the unnumbered preliminary study. Paper 01 and Paper 05 are not committed; no Phase 14A paper exists.

**Benchmark artifacts:** see the [artifact register](BENCHMARK-METHODOLOGY.md#benchmark-artifact-register). No Phase 14C benchmark was created.

**Verification already performed:** 83 Rust tests; representative Python/Rust inference; representative examples; normal app and API searches; directory configuration; inspect/plan/rebuild; cache-only and incremental loads; repository-wide links. These are representative checks, not a full historical reproduction.

**Areas for independent review:**

- Application architecture and the neural/deterministic boundary, especially the shared model and lifecycle claims.
- Retrieval claims, metrics, dataset limitations and negative findings.
- Prompt/implementation chronology and the missing Paper 01/05/Phase 14A decisions.
- Tutorial pedagogy, chapter 09–14 guided-study labeling, missing minimal examples and tag strategy.
- Clean-clone dependency/model setup, Windows behavior, eviction/reader-lease limitations and privacy/security guidance.
- Documentation consistency after any future claims, dependency or model changes.

**No Phase 15 audit, Phase 14A white paper or Phase 15 work was performed.** The next review belongs to the independent audit.

## 11. Final status

The Phase 14C reconciliation is complete in this commit. The working tree was clean after the commit. The normal application was restored to the 48-document/48-passage synthetic demonstration. No push was performed. No application behavior, model inference, retrieval, persistence, incremental indexing, default configuration, label, dependency or historical benchmark artifact was intentionally changed.

## Post-Phase 14C addendum (Phase 14A)

This addendum records a later research phase; it does not revise the Phase 14C verification record above. At the time of Phase 14C, no Phase 14A/Paper 05 white paper and no `14a` prompt existed. Phase 14A subsequently added:

- [Paper 05 — Beyond Full Rebuilds](whitepapers/05-incremental-indexing.md), the incremental-indexing experimental study;
- [prompts/14a-incremental-indexing-whitepaper.md](../prompts/14a-incremental-indexing-whitepaper.md);
- nine reproducible [Paper 05 charts](whitepapers/charts/) generated by [`generate_incremental_indexing_charts.py`](whitepapers/charts/generate_incremental_indexing_charts.py);
- the Paper 05 register entry and current links in the root README, tutorial, Phase 14 guide, benchmark methodology and run-and-test guide.

The Phase 14C statements that Paper 05/Phase 14A was absent, and that prompt `14a` was missing, are preserved above as the point-in-time record. They are not current status after Phase 14A. Paper 01 remains uncommitted. The independent Phase 15 audit has not been performed, and Phase 14A did not change application behavior, model inference, retrieval, persistence, incremental indexing, defaults, labels or historical benchmark artifacts.

## Post-Phase 14A addendum (Phase 15A)

The independent Phase 15 architecture, research and educational audit (Codex) subsequently concluded. It identified SB-AUD-001 through SB-AUD-006; its original observations and severities remain in [docs/audit](audit/README.md). The product owner approved Phase 15A remediation; DeepSeek implemented it under the preserved prompt. The Phase 15A records are [dispositions](audit/PHASE-15A-FINDING-DISPOSITIONS.md), [verification results](audit/PHASE-15A-VERIFICATION-RESULTS.md) and [closeout](audit/PHASE-15A-REMEDIATION-CLOSEOUT.md).

The Phase 14C statements that Phase 15 had not been performed, that the Phase 09 prompt was empty and that no Phase 15 audit prompt existed are preserved above as the Phase 14C point-in-time record. They are not current after Phase 15A. The Phase 09 prompt is present as product-owner-restored content with historical provenance not independently verified. Minimal hybrid, directory and context examples were added. The normal application's documented frontend binding is now explicit loopback. Phase 15B independent verification has not started. No historical benchmark artifact, relevance label, retrieval algorithm, model identity or original audit finding was changed by Phase 15A.
