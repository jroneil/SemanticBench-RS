# SemanticBench-RS

**A local, reproducible tutorial and reference implementation for Hugging Face embeddings, Rust Candle inference, semantic search, BM25, hybrid retrieval and practical AI architecture.**

> **Status:** Chapters 01–14 are complete, including the Phase 09–14 guided implementation studies. The independent Phase 15 architecture, research and educational audit (Codex) has concluded. Phase 15A approved remediation (DeepSeek) and Phase 15B independent verification are complete; all six original audit findings are closed with documented limitations. Phase 16A privacy remediation and release closeout is complete for the current tree; the [Phase 16B documentation review](docs/PHASE-16B-FINAL-DOCUMENTATION-REVIEW.md) records the final consistency review and its verification limits; historical Git commits still contain prior private references. Publication remains subject to product-owner decisions. The application is intended for local educational and experimental use; public network deployment is outside the current scope. It remains a reference implementation, not a certified production search platform.

SemanticBench-RS is an educational and experimental local AI information-retrieval application. It combines a pretrained neural embedding model with conventional software engineering: deterministic chunking, source provenance, lexical BM25, reciprocal-rank fusion, validated persistent indexes and incremental indexing. It runs on CPU with one pinned model and no paid inference service. The project exists to teach the technology, prove the results and keep the system small enough to understand.

The project has three complementary learning paths. For the conceptual introduction, start with [Paper 00 — AI Where It Matters](docs/whitepapers/00-ai-where-it-matters.md). For navigation across chapters, phases, prompts, examples, datasets, benchmarks and papers, use the [learning-path matrix](docs/LEARNING-PATH-MATRIX.md).

## What makes this project interesting

- **Native Rust inference.** Candle executes the pretrained BERT-family model locally on CPU; the deployed application does not use Python.
- **Local Hugging Face model files.** hf-hub retrieves pinned model files into a cache. Hugging Face is the distribution platform, not a hosted inference service in this architecture.
- **Python-to-Rust numerical verification.** The Python reference and Rust implementation are compared for tokenization, dimensions, normalization, cosine agreement and component error.
- **Semantic search.** Passages are embedded and compared with cosine similarity.
- **BM25 retrieval.** A native Rust statistical lexical index handles exact terms and rare identifiers.
- **Hybrid retrieval.** Reciprocal rank fusion combines semantic and BM25 rankings, with exact identifiers as a hard source-only constraint.
- **Reproducible experiments.** Public datasets, benchmark artifacts, harnesses, chart generators and negative findings are committed.
- **Persistent indexes.** Source fingerprints, compatibility identities, checksums, immutable generations and atomic publication make warm starts safe.
- **Incremental indexing.** A schema-3 document catalog supports change planning, safe passage/embedding reuse and BM25 reconstruction.
- **AI-assisted development methodology.** Preserved prompts show how AI coding assistants were directed and reviewed, separately from runtime AI.

## Where AI is used

The runtime has **one learned component**: the embedding model. It executes in two places:

1. Document embedding generation during directory preparation.
2. Query embedding generation during search.

Tokenization, attention masking, mean pooling, L2 normalization, cosine comparison, BM25, RRF, exact identifier constraints, chunking, heading context, tail balancing, source fingerprinting, persistence, incremental planning, validation and the API/frontend are deterministic or conventional software. The model is one component, not the controller of the application.

The default application does not require a conversational LLM, a generative model, an agent, a RAG pipeline or a hosted AI inference service for normal local retrieval. “AI-assisted development” is a separate use of AI during construction; see [AI-assisted development](#ai-assisted-development).

## Three ways to learn

1. **Learn by building.** The [traditional tutorial](tutorial/README.md) starts at [Chapter 01](tutorial/01-hugging-face.md). Chapters 01–08 are the progressive build sequence; Chapters 09–14 are guided implementation studies of the completed Phase 09–14 code. The detailed Phase guides remain the reference.
2. **Learn with AI.** The [prompt index](prompts/README.md) documents the preserved objectives, scope, acceptance criteria, execution order, human review points and historical caveats. It is not a live instruction manual.
3. **Learn through research.** The [white-paper register](docs/whitepapers/README.md) lists the committed papers, publication chronology, reading order and limitations. Paper 00 is the recommended conceptual starting point; Paper 02, Paper 03, Paper 04 and Paper 05 are the technical studies. Paper 01 is not a committed numbered paper; Paper 05 is committed as the Phase 14A incremental-indexing study.

Readers can follow the tutorial without an AI assistant. The prompt and research paths are companions, not runtime dependencies.

## Quick start

### Software

Use Rust/Cargo, Node.js with npm, Git and a current browser. Python is optional and is needed for reference parity/regeneration; its setup is in [Chapter 02](tutorial/02-python-reference.md). No GPU, paid API or Ollama is required. The recorded verification environment was Ubuntu 26.04.1 LTS, rustc/Cargo 1.100.0, Python 3.14.4, Node.js 24.18.0, npm 12.1.0 and Git 2.53.0. Other versions may work; they were not verified here.

### First checkout and dependency/model preparation

From the repository root:

```sh
git clone https://github.com/jroneil/SemanticBench-RS.git
cd SemanticBench-RS

cargo fetch --manifest-path backend/Cargo.toml --locked
export HF_HOME="$PWD/reference-python/.cache/huggingface"
unset HF_HUB_OFFLINE

# First model download and a minimal local inference check.
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example simple

# Build the backend and the synthetic demonstration indexes.
cargo build --release --manifest-path backend/Cargo.toml --locked --offline
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example semantic_search -- build
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example bm25_search -- build

(cd frontend/semanticbench-ui && npm ci)
```

If the synthetic indexes already exist, `-- build` reports that the index exists; use `-- rebuild` instead, or skip those two steps. From a fresh clone `-- build` is the first-run path.

The first Rust/npm dependency fetch and the first model download need network access. After dependencies and model files are cached, the documented commands can use Cargo `--offline` and `HF_HUB_OFFLINE=1`. The Rust example downloads only the files the Rust loader needs; the optional Python Sentence Transformers pipeline needs additional model metadata and must run once with network access before `HF_HUB_OFFLINE=1` is used for Python. The pinned model is `sentence-transformers/all-MiniLM-L6-v2`, revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`, 384 dimensions, CPU float32. The first model download is not a hosted inference call; model files are cached locally.

### Start the application

Terminal 1, backend:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

Terminal 2, frontend:

```sh
cd frontend/semanticbench-ui
cat > .env.local <<'EOF'
BACKEND_URL=http://127.0.0.1:8080
EOF
npm run dev
```

The documented `npm run dev` and `npm run start` scripts bind Next.js explicitly to `127.0.0.1`. The backend binds to `127.0.0.1:8080`. Open <http://localhost:3000>. The optional `.env.local` is not needed for the default backend at `127.0.0.1:8080`; change it if the backend port changes and restart Next.js. The backend has no page at `/`; use `/api/health` or the Next.js interface.

**Local security boundary.** SemanticBench-RS is an unauthenticated local educational application. The Next.js same-origin proxy forwards the selected backend collection, including document retrieval. Loopback binding is the intended default boundary, not authentication. Directory collections may contain sensitive documents, and persisted indexes may contain original source text and embeddings. A loopback backend alone does not protect an externally accessible frontend proxy. Explicit network exposure or public deployment is outside the supported educational configuration and requires a separate design and security review.

Expected default demonstration:

- 48 synthetic documents and 48 synthetic passages;
- fixed-token chunking, 128 tokens, 16 overlap;
- tail balancing disabled and contextual enrichment disabled;
- `GET http://127.0.0.1:8080/api/health` returns the three readiness booleans and `status: "ok"`;
- `/api/info` reports the synthetic collection and the default configuration.

Example queries:

- Use **Compare all three** and search `SPEC-482` to see the hybrid exact-identifier badge.
- Search `SPEC-452` to see the explicit missing-identifier message while semantic results remain visible.
- Use **Compare both** and search `vendor sent us bad parts` to compare semantic and BM25 behavior on the recorded corpus.

The `18080`/`13000` ports in integration-test instructions are test ports, not the normal application defaults. The complete installation, manual acceptance and troubleshooting sequence is in [RUN-AND-TEST.md](docs/RUN-AND-TEST.md).

## Search capabilities

- **Semantic search** — local query embedding, cosine comparison and ranked passages.
- **BM25 search** — local lexical ranking with `k1 = 1.2`, `b = 0.75`.
- **Hybrid search** — reciprocal rank fusion (`k = 60`) with source-only exact identifier constraints.
- **Source provenance** — original passage text, relative path, section heading, heading path and line ranges for directory documents.
- **Retrieval input inspection** — semantic/BM25 inputs, context diagnostics and tail-balanced metadata are separate from the original passage.
- **Configurable sources** — synthetic JSON default or read-only `.md`/`.txt` directories.
- **Chunking** — fixed-token or heading-aware, configurable token budget and overlap.
- **Contextual enrichment** — optional deterministic heading context and pair-local tail balancing, disabled by default.
- **Persistent and incremental indexing** — validated cache generations and document-level updates.

The actual HTTP contract is in the [API reference](docs/API.md). Configuration is in the [configuration reference](docs/CONFIGURATION.md).

## Screenshots

The local interface uses the synthetic 48-document demonstration collection. These captures are the existing Chapter 08/09 visual evidence; they do not use private data.

<table>
  <tr>
    <td width="50%" valign="top"><a href="docs/screenshots/chapter-08-comparison.png"><img src="docs/screenshots/chapter-08-comparison.png" alt="Semantic and BM25 comparison for the query vendor sent us bad parts" width="100%" /></a><br/><sub>Semantic and BM25 comparison, with result overlap and source passages.</sub></td>
    <td width="50%" valign="top"><a href="docs/screenshots/chapter-09-compare-all.png"><img src="docs/screenshots/chapter-09-compare-all.png" alt="Semantic, BM25 and hybrid comparison for identifier query SPEC-482" width="100%" /></a><br/><sub>Compare-all view for identifier query SPEC-482. Exact identifier enforcement applies only to the hybrid column.</sub></td>
  </tr>
  <tr>
    <td width="50%" valign="top"><a href="docs/screenshots/chapter-09-missing-identifier.png"><img src="docs/screenshots/chapter-09-missing-identifier.png" alt="Missing identifier SPEC-452 keeps semantic results visible" width="100%" /></a><br/><sub>Missing identifier SPEC-452: no exact match is claimed while semantic results remain visible.</sub></td>
    <td width="50%" valign="top"><a href="docs/screenshots/chapter-08-mobile.png"><img src="docs/screenshots/chapter-08-mobile.png" alt="Narrow-screen layout of the SemanticBench search interface" width="130" /></a><br/><sub>Narrow-screen layout (open the image for full size).</sub></td>
  </tr>
</table>

## Directory indexing

The default `DOCUMENT_SOURCE=synthetic` remains the 48-document demonstration. To search a local collection:

```sh
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=datasets/chunking/docs \
DATASET_NAME=my-project-docs \
DOCUMENT_CHUNK_STRATEGY=heading \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=0 \
DIRECTORY_INDEX_DIR=/tmp/my-project-index-cache \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

The loader accepts `.md` and `.txt`, recursively, and skips hidden paths, symbolic links and configured exclusions. The source is read-only. Only one collection is active per process. A missing or invalid root fails startup; there is no silent fallback to synthetic data. Relative roots and cache paths resolve against the backend working directory unless absolute.

Directory defaults are heading-aware 128-token/0-overlap chunking, tail balancing disabled and both context policies `none`. The synthetic demonstration keeps fixed 128-token/16-overlap and does not use directory chunking settings. Supported exclusions and context budgets are listed in [CONFIGURATION.md](docs/CONFIGURATION.md).

Modes:

- `auto` — compatible validated load or complete build.
- `rebuild` — ignore a compatible cache and complete a new generation.
- `incremental` — reuse compatible document work or report a fallback.
- `cache-only` — load only; refuse to build.

Planning and cache commands:

```sh
backend/target/release/semanticbench index plan
backend/target/release/semanticbench index inspect
backend/target/release/semanticbench index inspect <INDEX_ID>
backend/target/release/semanticbench index rebuild
backend/target/release/semanticbench index remove <INDEX_ID>
```

`index plan` does not load the embedding model or publish. `index rebuild` requires directory mode. `index remove` refuses a live build lock. The current schema is 3; schema-2 indexes remain loadable but are not incremental reuse sources. The complete rules are in [Phase 12](docs/12-persistent-directory-indexes-and-performance.md) and [Phase 14](docs/14-incremental-document-indexing.md). The cache contains source text and embeddings and must be protected accordingly.

## Architecture

![SemanticBench-RS architecture: one local embedding model within a deterministic application](docs/whitepapers/charts/fig-00-4-semanticbench-architecture.svg)

The [Paper 00 architecture figure](docs/whitepapers/charts/fig-00-4-semanticbench-architecture.svg) distinguishes neural inference from deterministic processing. A Next.js interface talks through a same-origin proxy to an Axum API. Document preparation discovers and prepares source, embeds passages, builds BM25 and persists a validated generation. Query execution embeds the query, performs semantic and BM25 retrieval with exact identifier constraints, fuses ranks and returns provenance. One local Candle model serves document and query calls. The persistent index contains documents, passages, embeddings, BM25 and provenance; the source tree remains authoritative.

The detailed components, data contracts, API and lifecycle are in [ARCHITECTURE.md](docs/ARCHITECTURE.md). Paper 00 is the conceptual introduction.

## Selected research findings

| Finding | Evidence | Scope and limitation |
|---|---|---|
| Python/Rust embedding parity | [Paper 00](docs/whitepapers/00-ai-where-it-matters.md), [preliminary study](docs/whitepapers/semantic-search-paraphrase-sensitivity.md), [parity report](benchmarks/parity-report.json) | Tested inputs, CPU float32, pinned model; parity does not guarantee retrieval relevance |
| Heading-aware 128/0 passage Recall@1 | [Chapter 11](tutorial/11-heading-aware-chunking.md), [Paper 02](docs/whitepapers/02-document-structure-and-chunking-strategy.md) | 10 documents, 29 authored queries; semantic 0.500→0.910, BM25 0.350→0.820, hybrid 0.430→0.870; labels align with heading boundaries |
| Contextual enrichment trade-offs | [Chapter 13](tutorial/13-contextual-passage-enrichment.md), [Paper 04](docs/whitepapers/04-contextual-passage-enrichment.md) | 8 documents, 33 queries; configuration F raised semantic/BM25/hybrid passage MRR but increased tokens, storage and duplicates; C/E had higher semantic MRR; small authored collection |
| Heading chunking optimization | [Paper 03](docs/whitepapers/03-index-persistence-and-performance.md) | Private 1,126-document chunking-only measurement; identical passage digests; full public pipeline remained embedding-dominated; not a general speedup |
| Cold versus warm process readiness | [Paper 03](docs/whitepapers/03-index-persistence-and-performance.md) | Public 3,818.99 ms cold to 152.79 ms warm; sanitized private 896,630 ms to 2,280 ms; includes model/source validation and is not pure embedding time |
| Incremental indexing | [Chapter 14](tutorial/14-incremental-document-indexing.md), [Phase 14 guide](docs/14-incremental-document-indexing.md), [Paper 05](docs/whitepapers/05-incremental-indexing.md) | S6: 1 of 100 documents modified, 99/101 embeddings reused (98.02%), 1,578.13 ms complete versus 211.91 ms incremental; at S11 100% modified, the committed clean run had complete rebuild slightly faster; the Phase 14A verification rerun was near parity with the ordering reversed; small generated workload and one run |
| Full-rebuild equivalence | [chapter-14 incremental artifact](benchmarks/chapter-14-incremental-indexing.json) | All 15 scenarios had identical incremental/complete retrieval; max observed embedding difference about `1.13 × 10⁻⁷`; a measured result, not a universal proof |

These are selected observations, not universal performance claims. The papers preserve negative findings and measurement limitations. The project does not claim a known universal incremental crossover threshold.

## Repository organization

```text
SemanticBench-RS/
├── README.md
├── AGENTS.md
├── LICENSE
├── backend/                  Rust crate, Axum API, Candle inference, examples and tests
│   ├── src/
│   ├── examples/             Executable demonstrations and benchmark harnesses
│   ├── tests/                Focused and regression tests
│   └── indexes/              Generated synthetic/directory caches (ignored)
├── frontend/semanticbench-ui/ Next.js search, comparison and document UI
├── reference-python/         Optional Python reference, fixture and tests
├── datasets/                 Public fictional manufacturing and evaluation collections
├── benchmarks/               Committed experiment artifacts and raw safe evidence
├── docs/                     Architecture, guides, reports, papers, configuration and API
├── prompts/                  Preserved development and research prompt history
├── tutorial/                 Chapters 01–14 and tutorial index
└── docs/whitepapers/charts/  Reproducible SVG figures and source data
```

Generated caches, `node_modules`, build targets and temporary workspaces are not committed source. The [learning-path matrix](docs/LEARNING-PATH-MATRIX.md) maps the key files.

## Testing and reproducibility

From the repository root, with the cached model and synthetic indexes present:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo test --release --manifest-path backend/Cargo.toml --locked --offline
cargo fmt --manifest-path backend/Cargo.toml --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings
```

Frontend checks from `frontend/semanticbench-ui`:

```sh
npm run typecheck
npm run lint
npm run build
```

Browser fixture/integration tests need the documented servers and Chrome setup. The complete commands, test port pairs, expected output and troubleshooting are in [RUN-AND-TEST.md](docs/RUN-AND-TEST.md). The latest Phase 16A verification exercised the sanitized current tree, public examples and retrieval, research arithmetic, documentation validation, Mermaid diagrams and a fresh checkout; see the [Phase 16A verification results](docs/PHASE-16A-VERIFICATION-RESULTS.md). Test counts and availability can change with dependencies and environment; use the current run, not an old count, as the evidence.

Benchmark protocols and the experiment register are in [BENCHMARK-METHODOLOGY.md](docs/BENCHMARK-METHODOLOGY.md). Public datasets have individual READMEs under [datasets/](datasets/). Some examples write the committed artifact path; run them on an isolated checkout or restore the artifact afterward. The historical benchmark files are not changed by this documentation reconciliation.

## AI-assisted development

The author provided the objectives, architectural direction, research questions, scope boundaries, acceptance criteria, prioritization, review and decisions. AI coding assistants performed much of the implementation, tests, documentation and experiment execution under that direction. The preserved prompts are in [prompts/](prompts/README.md); they record both implementation and retrospective research prompts and the correction history. The author-reported estimate that AI performed approximately 98% of execution effort is an author estimate, not an independently measured productivity result.

This is **not** the runtime AI. The finished application's runtime model is the local embedding network described above. The development assistant is not loaded at query time. The project records owner review and automated verification; it does not claim a formal independent peer-review process. Human architectural judgment remains responsible for scope, claims, licensing and changes.

## Limitations

- The project is an educational and experimental reference implementation, not a certified production enterprise search platform.
- The supported model is one pinned embedding model and one CPU inference path; other models are not implemented as supported runtime choices.
- The public collections are small and authored during the project. Their labels are not independently cross-annotated, and the sanitized private acceptance is exploratory and unlabeled.
- Retrieval quality is query- and domain-dependent. Semantic similarity is not a probability; BM25/lexical identifiers and hybrid results do not guarantee the correct operational procedure.
- No generative answer evaluation, RAG, fine-tuning, GPU, distributed indexing, watcher, external vector database or ANN is part of the implemented application.
- Persistent/incremental indexes have storage and compatibility costs. Legacy source-identity entries remain without an automatic eviction policy; source revalidation is not filesystem snapshot isolation.
- Local inference reduces hosted data movement but does not automatically make source directories, indexes, logs or backups secure. The default frontend and backend are unauthenticated loopback services; explicit network exposure is outside the supported configuration.
- Timings are hardware-, cache- and configuration-specific. Process startup, library stages and pure embedding time are different measurements.
- No numbered Paper 01 is committed. Paper 05 (Phase 14A) is committed; the independent Phase 15 audit and Phase 15B verification are complete, Phase 16 publication preparation is complete, and Phase 16A sanitized the current tree. Historical commits still retain private references.

The [Phase 15 audit](docs/audit/README.md), [Phase 15A closeout](docs/audit/PHASE-15A-REMEDIATION-CLOSEOUT.md), [Phase 15B finding closure](docs/audit/PHASE-15B-FINDING-CLOSURE.md) and [Phase 16A release readiness](docs/PHASE-16A-RELEASE-READINESS.md) record the findings, remediation, independent closure and current release preparation; the historical [Phase 14C report](docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md) records the earlier reconciliation.

## License and attribution

- **Repository:** MIT License; see [LICENSE](LICENSE). Copyright (c) 2026 Joseph O'Neil.
- **Author/project:** Joe ONeil / Joseph O'Neil, SemanticBench-RS.
- **Pinned model:** `sentence-transformers/all-MiniLM-L6-v2`, model card license Apache-2.0 at the pinned repository; verify the model card and revision before redistribution or commercial use.
- **Third-party notices:** see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for direct-dependency licensing, model/tokenizer provenance and remaining owner/legal decisions. Rust and frontend dependencies are pinned by `backend/Cargo.lock` and `frontend/semanticbench-ui/package-lock.json`; they retain their own licenses.
- **Public datasets:** original fictional educational data committed with the repository; individual dataset READMEs describe provenance and scope. The current tree replaces private-acceptance identities, paths, queries and metadata with anonymous placeholders; public synthetic data remains. Historical Git commits still retain the prior private references until the owner authorizes a history decision; see the [Phase 16A history assessment](docs/PHASE-16A-HISTORY-ASSESSMENT.md).
- **External references:** Hugging Face, Candle, Tokenizers and the cited papers are linked from the research papers. Python is a development reference, not a runtime dependency.

This is not legal advice. Verify model, dataset and dependency terms for your intended use.

## Publication preparation and release status

Phase 16 completed clean-room installation, educational acceptance, privacy, license, dependency and documentation verification. Phase 16A sanitized the current tree and records the remediation in [Phase 16A privacy remediation](docs/PHASE-16A-PRIVACY-REMEDIATION.md), the [history assessment](docs/PHASE-16A-HISTORY-ASSESSMENT.md) and [release readiness](docs/PHASE-16A-RELEASE-READINESS.md). The [Phase 16 privacy review](docs/PHASE-16-PRIVACY-AND-LICENSE-REVIEW.md) remains the historical P1/P2/P3 finding; [RELEASE-CHECKLIST.md](RELEASE-CHECKLIST.md) lists the remaining owner actions. [RELEASE-NOTES.md](RELEASE-NOTES.md) is a draft with no assigned release version.

The repository is already public on GitHub. Phase 16A sanitized current-tree private references but did **not** rewrite history, push, tag, create a release, change visibility, upload data/models or publish. Private references remain in historical commits; formal public-source release is blocked until the owner decides the history question. Public synthetic datasets and measurements are preserved. The application remains local and unauthenticated; public network deployment is outside scope.

## Future research

Potential future work, not required functionality of the completed application:

- A committed Paper 01 (the unnumbered paraphrase study needs an editorial decision). Paper 05 (Phase 14A) is already committed.
- Public source release decision by the product owner, including the remaining historical private-reference question. The current tree has been sanitized; history has not been rewritten.
- Broad public collections and independent relevance judgments.
- Additional models with explicit compatibility and re-embedding policies.
- Finer-grained passage reuse and a justified adaptive rebuild policy.
- Cache eviction, quotas, reader leases and stronger cross-platform publication guarantees.
- Process-level incremental timing, query-latency benchmarks and more hardware coverage.
- Security/data-protection guidance for local caches and operator logs.

The completed application scope remains the implemented, documented and tested system. The [Phase 15 independent audit](docs/audit/README.md), [Phase 15B finding closure](docs/audit/PHASE-15B-FINDING-CLOSURE.md), [Phase 16A release readiness](docs/PHASE-16A-RELEASE-READINESS.md) and [history assessment](docs/PHASE-16A-HISTORY-ASSESSMENT.md) record the findings, independent closure, current-tree sanitation and remaining historical decision. The historical [Phase 14C handoff](docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md#10-phase-15-audit-handoff) remains available as the earlier record.
