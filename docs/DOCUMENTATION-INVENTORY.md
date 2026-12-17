# Documentation inventory

This inventory maps the project documentation to its purpose, audience, implementation phase and evidence. It distinguishes current authoritative documentation from historical records and records the Phase 15A remediation status. It is a navigation and audit instrument, not a replacement for the detailed guides, prompts, papers or benchmark methodology.

The [Phase 15A verification results](audit/PHASE-15A-VERIFICATION-RESULTS.md) and [Phase 15A closeout](audit/PHASE-15A-REMEDIATION-CLOSEOUT.md) record the current remediation verification; the [Phase 14C reconciliation report](TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md) is a historical record. The [learning-path matrix](LEARNING-PATH-MATRIX.md) is the per-chapter cross-reference; the [prompt index](../prompts/README.md) is the per-prompt record.

## Authoritative locations

| Topic | Authoritative location |
|---|---|
| Project introduction and quick start | [README.md](../README.md) |
| Traditional tutorial sequence | [tutorial/README.md](../tutorial/README.md) |
| Development prompt history | [prompts/README.md](../prompts/README.md) |
| Research papers and publication chronology | [docs/whitepapers/README.md](whitepapers/README.md) |
| Installation, execution and testing | [docs/RUN-AND-TEST.md](RUN-AND-TEST.md) |
| Environment variables and index compatibility | [docs/CONFIGURATION.md](CONFIGURATION.md) |
| HTTP API | [docs/API.md](API.md) |
| Architecture and lifecycles | [docs/ARCHITECTURE.md](ARCHITECTURE.md) |
| Benchmark protocols and artifact register | [docs/BENCHMARK-METHODOLOGY.md](BENCHMARK-METHODOLOGY.md) |
| Implementation roadmap/status | [docs/IMPLEMENTATION.md](IMPLEMENTATION.md) |
| Learning-path cross-reference | [docs/LEARNING-PATH-MATRIX.md](LEARNING-PATH-MATRIX.md) |
| Phase 14C reconciliation and Phase 15 handoff (historical) | [docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md](TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md) |
| Phase 15 audit and Phase 15A remediation | [docs/audit/README.md](audit/README.md) |
| Phase 15B verification | [docs/audit/README.md](audit/README.md) |
| Phase 16 publication preparation | [docs/PHASE-16-PUBLICATION-READINESS.md](PHASE-16-PUBLICATION-READINESS.md) |
| Phase 16A privacy remediation and release closeout | [docs/PHASE-16A-RELEASE-READINESS.md](PHASE-16A-RELEASE-READINESS.md) |

## Project-level documents

| Document | Purpose and audience | Phase/status | Related evidence | Gap or review note |
|---|---|---|---|---|
| [README](../README.md) | Entry point; overview, three paths, quick start, findings, limitations, license | Current; Phase 16 updated | All implementation and research artifacts | Check every claim if dependencies or environment change |
| [AGENTS](../AGENTS.md) | Agent operating rules and original mission plan | Current operating rules; historical roadmap note | Tutorial and implementation status | The table retains the original mission plan; the current chapter sequence is in tutorial/README |
| [LICENSE](../LICENSE) | MIT license and author | Current | Root README, package metadata | Model/dependency licenses are separate; verify for use |
| [prompts/README](../prompts/README.md) | Prompt chronology, types, review and gaps | Current; Phase 14C created | Prompt files, Phase guides, papers | Phase 09 prompt restored (provenance unverified); Phase 15/15A/15B and Phase 16 prompt sequences recorded; 14a committed; alias 00a/14b explained |
| [tutorial/README](../tutorial/README.md) | Tutorial landing page, sequence, prerequisites, historical reproduction | Current; Phase 14C updated | Chapters, examples, guides, matrix | Chapters 09–14 are guided studies; tags are incomplete |
| [PRD](PRD.md) | Original project requirements | Historical requirements; Phase 14C note added | README, tutorial | Not the current status document |
| [IMPLEMENTATION](IMPLEMENTATION.md) | Current roadmap and historical delivery model | Current; Phase 16 updated | Tutorial, guides, reconciliation, audit, publication | Publication and privacy decisions remain owner-controlled |
| [RUN-AND-TEST](RUN-AND-TEST.md) | Installation, offline execution, startup, API, tests, integration | Current; Phase 16 reviewed | All implementation and test targets | Port-specific automated integration notes remain; Phase 16 verification recorded |
| [ARCHITECTURE](ARCHITECTURE.md) | Components, neural/deterministic boundary, pipelines and lifecycles | Current; Phase 16 updated | Paper 00, Phase 09–14 guides, API/config, audit, publication | Keep diagrams and cache boundaries in sync if behavior changes |
| [CONFIGURATION](CONFIGURATION.md) | Actual environment variables, defaults, compatibility and rebuild rules | Current; Phase 16 reviewed | Source, directory, chunking, context, index code, frontend binding | Verify code before changing defaults |
| [API](API.md) | Actual endpoints, request/response fields, errors and examples | Current; Phase 16 reviewed | `backend/src/api/mod.rs`, identifier extraction | No benchmark/upload/auth endpoints exist |
| [BENCHMARK-METHODOLOGY](BENCHMARK-METHODOLOGY.md) | Protocols, limitations, artifact register | Current; Phase 14C added register | Benchmarks, guides, papers | Historical artifacts are not refreshed by documentation |
| [LEARNING-PATH-MATRIX](LEARNING-PATH-MATRIX.md) | Chapter/phase/prompt/example/dataset/benchmark/paper map | Current; Phase 16 updated | All learning paths, audit, prompt history and publication | Missing artifacts are marked, not linked as real |
| [TUTORIAL-AND-DOCUMENTATION-RECONCILIATION](TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md) | Phase 14C record and Phase 15 handoff | Historical Phase 14C record with Phase 14A/15A addenda | Verification and inventory | Historical record; current audit/remediation are in docs/audit; Phase 16 preparation in docs/PHASE-16-* |
| [THIRD_PARTY_NOTICES](../THIRD_PARTY_NOTICES.md) | Third-party, model and dataset attribution summary | Current; Phase 16 | License metadata, model/dataset provenance | Owner/legal decisions remain |
| [RELEASE-CHECKLIST](../RELEASE-CHECKLIST.md) | Product-owner remaining actions | Current; Phase 16 | Publication readiness, privacy review | P1 blocker listed |
| [RELEASE-NOTES](../RELEASE-NOTES.md) | Draft initial release notes | Current; Phase 16 draft | README, tutorial, verification | No release version assigned |
| [SemanticBench — Explained in plain English](SemanticBench%20%E2%80%94%20Explained%20in%20plain%20English) | Early plain-language introduction | Historical; current-scope note added | Tutorial, README | Preserved as an early explanation; not a complete feature list |

## Tutorial chapters

| Chapter | Purpose/audience | Status | Related phase/guide | Gap |
|---|---|---|---|---|
| [01](../tutorial/01-hugging-face.md) | Model distribution and model cards; developers new to ML | Complete; scope/nav added | Phase 01/foundation | Tag exists; browser exercise needs network |
| [02](../tutorial/02-python-reference.md) | Python reference embeddings and fixtures | Complete; scope/nav added | Phase 02 | Python environment optional |
| [03](../tutorial/03-rust-candle-inference.md) | Rust Candle inference | Complete; scope/nav added | Phase 03 | Model cache required |
| [04](../tutorial/04-embedding-correctness-and-parity.md) | Parity tolerances and checks | Complete; scope/nav added | Phase 04 | Numerical parity is not retrieval accuracy |
| [05](../tutorial/05-semantic-document-search.md) | Semantic search | Complete; scope/nav added | Phase 05 | Synthetic corpus |
| [06](../tutorial/06-bm25-keyword-search.md) | BM25 | Complete; scope/nav added | Phase 06 | Synthetic corpus |
| [07](../tutorial/07-axum-rest-api.md) | REST API | Complete; scope/nav added | Phase 07 | No `chapter-07` tag |
| [08](../tutorial/08-nextjs-search-interface.md) | Next.js interface | Complete; scope/nav added | Phase 08 | Browser/Node setup |
| [09](../tutorial/09-identifier-aware-hybrid-retrieval.md) | RRF and exact identifiers | Guided study; Phase 15A example/troubleshooting | [Phase 09 guide](09-identifier-aware-hybrid-retrieval.md) | `simple_hybrid`; prompt restored, provenance unverified |
| [10](../tutorial/10-configurable-document-directory.md) | Directory source and safety | Guided study; Phase 15A example/troubleshooting | [Phase 10 guide](10-configurable-document-directory.md) | `simple_directory` |
| [11](../tutorial/11-heading-aware-chunking.md) | Chunking boundary choices | Guided study; created | [Phase 11 guide](11-heading-aware-chunking.md) | Labels are authored/small |
| [12](../tutorial/12-persistent-directory-indexes-and-performance.md) | Persistence and performance | Guided study; created | [Phase 12 guide](12-persistent-directory-indexes-and-performance.md) | Process vs library timing distinction must be preserved |
| [13](../tutorial/13-contextual-passage-enrichment.md) | Context/tail trade-offs | Guided study; Phase 15A example/troubleshooting | [Phase 13 guide](13-contextual-passage-enrichment.md) | `simple_contextual_enrichment`; small collection; private acceptance limited |
| [14](../tutorial/14-incremental-document-indexing.md) | Incremental indexing | Guided study; created | [Phase 14 guide](14-incremental-document-indexing.md) | Paper 05 committed |

The detailed guides remain authoritative for historical design and measurement detail. Chapters 09–14 are not claimed to be from-scratch build tutorials.

## Implementation guides

| Guide | Phase/status | Related source/examples | Related benchmark/paper | Gap |
|---|---|---|---|---|
| [09](09-identifier-aware-hybrid-retrieval.md) | Historical Phase 09 implementation record | `backend/src/hybrid.rs`, `simple_hybrid`, `benchmark_hybrid` | chapter-09; Paper 02 | Prompt restored, provenance unverified; Unicode boundary documented |
| [10](10-configurable-document-directory.md) | Historical/current directory design | `backend/src/source.rs`, `simple_directory`, app directory mode | No dedicated benchmark | Minimal loader example added |
| [11](11-heading-aware-chunking.md) | Phase 11 detailed design/measurement | `chunking.rs`, chunking examples | chapter-11; Paper 02 | Labels not independent |
| [12](12-persistent-directory-indexes-and-performance.md) | Phase 12 detailed design/measurement | `directory_index.rs`, `persistence_demo` | chapter-12; Paper 03 | No eviction/reader lease |
| [13](13-contextual-passage-enrichment.md) | Phase 13 detailed design/measurement | `context.rs`, `simple_contextual_enrichment`, `evaluate_contextual_enrichment` | chapter-13; Paper 04 | Private acceptance limited; minimal example added |
| [14](14-incremental-document-indexing.md) | Phase 14 detailed design/measurement | `incremental.rs`, `simple_incremental_index` | chapter-14; Paper 00; Paper 05 | Paper 05 committed |

## Prompt records

The per-prompt type, order, status and gap table is in [prompts/README.md](../prompts/README.md). The preserved files are:

- Implementation: `01`, `02`, `03`, `04`, `05`, `06`, `07`, `08`, `10`, `11`, `12`, `13`, `14`.
- Follow-up/corrective/educational: `02A`, `03A`, `05A`, `08a`.
- Research: `11a`, `12a`, `13a`, `14b` (Paper 00), `14a` (Paper 05, Phase 14A).
- Audit and remediation: `15` (independent Codex audit), `15-continuation-01`, `15-continuation-02`, `15a` (Phase 15A remediation by DeepSeek), `15b` (independent Phase 15B verification), `16` (Phase 16 publication preparation), `16a` (Phase 16A privacy remediation and release closeout).
- Documentation reconciliation: `14c`.
- Historical prompt: `09` is present as product-owner-restored content; historical provenance is not independently verified. The Phase 15B prompt is committed and Phase 16 preparation is recorded.
- Historical alias: the Paper 00 prompt was committed at `00a` and is now tracked as `14b`; its content is unchanged.

## White papers and registers

| Document | Status | Related phase/prompt | Evidence |
|---|---|---|---|
| [Paper 00](whitepapers/00-ai-where-it-matters.md) | Committed; retrospective after Phase 14 | Prompt 14b; reading order 00 | Phase 09–14 guides/benchmarks, Paper 02–04 |
| [Paper 02](whitepapers/02-document-structure-and-chunking-strategy.md) | Committed | Phase 11A / prompt 11a | chunking/experiment artifacts |
| [Paper 03](whitepapers/03-index-persistence-and-performance.md) | Committed; retrospective after Paper 04 | Phase 12A / prompt 12a | persistence artifacts; private sanitized evidence |
| [Paper 04](whitepapers/04-contextual-passage-enrichment.md) | Committed | Phase 13A / prompt 13a | contextual artifacts; private sanitized evidence |
| [Preliminary paraphrase study](whitepapers/semantic-search-paraphrase-sensitivity.md) | Committed; unnumbered | Chapters 04/05 | reference fixture and observations |
| Paper 01 “Semantic retrieval and paraphrase sensitivity” | **Not committed** | No dedicated prompt identified | Unnumbered preliminary study is the closest record |
| Paper 05 “Beyond Full Rebuilds”/Phase 14A | **Committed** | [14a](../prompts/14a-incremental-indexing-whitepaper.md) | Phase 14 guide/benchmark; [Paper 05](whitepapers/05-incremental-indexing.md) |
| Two Word overviews | Historical companion documents; preserved | Early project | Not numbered papers |
| [Paper register](whitepapers/README.md) | Current; Phase 14C status updated | All papers | Publication chronology and reading order |

## Datasets, benchmarks, examples and reference code

- **Datasets:** [manufacturing](../datasets/manufacturing/README.md), [chunking](../datasets/chunking/README.md), [contextual enrichment](../datasets/contextual-enrichment/README.md), [incremental indexing](../datasets/incremental-indexing/README.md). All are public fictional educational material; the private acceptance is not redistributed.
- **Benchmark artifacts:** the [artifact register](BENCHMARK-METHODOLOGY.md#benchmark-artifact-register) lists parity reports, chapter-05–14 artifacts and raw/private-safe directories. No Phase 14C benchmark was created.
- **Examples:** the [tutorial README](../tutorial/README.md) lists the actual executable example names. Phase 15A added `simple_hybrid`, `simple_directory` and `simple_contextual_enrichment`; the repository also has minimal examples for Rust inference, reference fixtures, parity, semantic search, BM25, API, hybrid comparison, chunking, persistence, contextual enrichment and incremental planning. The new examples are teaching aids, not the full benchmarks or application paths.
- **Reference Python:** `reference-python/simple.py`, `reference.py`, `test_reference.py` and `fixtures/minilm.json`; see [Chapter 02](../tutorial/02-python-reference.md).
- **Frontend:** [frontend README](../frontend/semanticbench-ui/README.md) and `frontend/semanticbench-ui/`.
- **Reference implementation:** `backend/src/`, `backend/examples/`, `backend/tests/`.

## Historical records and known gaps

Preserved historical records include the Phase guides, `benchmarks/chapter-*-raw/`, Paper 02/03/04 and the earlier unnumbered documents. The Phase 14C work does not delete them. The remaining documented gaps are:

- Phase 09 prompt is restored content; its historical provenance is not independently verified.
- No committed numbered Paper 01.
- No `chapter-07`, `chapter-09`–`chapter-14` tags.
- The independent Phase 15 audit, Phase 15A remediation and Phase 15B independent verification are complete; Phase 16 publication preparation is complete. Publication remains subject to owner approval and the privacy review decision.
- External publication and broader independent evaluation are still future.

The [Phase 15A verification results](audit/PHASE-15A-VERIFICATION-RESULTS.md) and [closeout](audit/PHASE-15A-REMEDIATION-CLOSEOUT.md) record the current audit-remediation evidence; the [reconciliation report](TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md) remains the historical Phase 14C record.
