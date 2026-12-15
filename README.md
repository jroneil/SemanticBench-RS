# SemanticBench-RS

**A hands-on tutorial for Hugging Face, local AI inference in Rust, and reproducible semantic search evaluation.**

> Project status: Chapters 1–8 complete. Phase 09 identifier-aware hybrid retrieval, Phase 10 configurable document directories, Phase 11 heading-aware chunking/evaluation, Phase 12 persistent directory indexes/startup optimization and Phase 13 contextual passage enrichment/tail balancing are implemented; broader evaluation remains planned.

## About

SemanticBench-RS is a small, tutorial-first learning project for experienced software developers who are new to machine learning. It explores how to download and execute a Hugging Face embedding model locally, verify its numerical correctness, compare semantic retrieval with traditional keyword search, test an identifier-aware hybrid strategy, index local Markdown or plain-text documentation directories with configurable, structure-aware chunking, persist validated directory indexes for faster, reproducible restarts, and test optional deterministic heading-context enrichment and passage-boundary balancing.

The goal is not to build an enterprise search platform. The goal is to understand the technology, reproduce the results, and share what we learn through a public tutorial and working reference implementation.

## Three Ways to Learn

SemanticBench-RS is an open-source educational and experimental platform for local information retrieval, offering three complementary learning paths:

- **Learn by building:** Follow detailed, step-by-step tutorials with complete working code examples.
- **Learn with AI:** Use the [original development prompts](prompts/) to reproduce the project through AI-assisted software engineering. The [Paper 00 architecture prompt](prompts/00a-ai-architecture-whitepaper.md), the [Phase 14 implementation prompt](prompts/14-incremental-document-indexing.md), the [Phase 13A research prompt](prompts/13a-contextual-passage-enrichment-whitepaper.md) and the [retrospective Phase 12A research prompt](prompts/12a-index-persistence-and-performance-whitepaper.md) are preserved with their work.
- **Learn through research:** Explore [technical white papers](docs/whitepapers/README.md), reproduce experiments, investigate unexpected results and develop your own hypotheses.

The research path is registered in the [white paper register](docs/whitepapers/README.md). Readers unfamiliar with practical AI architecture should start with [Paper 00: AI Where It Matters](docs/whitepapers/00-ai-where-it-matters.md), a conceptual introduction written after Phase 14. [Paper 04: Beyond Token Boundaries](docs/whitepapers/04-contextual-passage-enrichment.md) is the Phase 13A study. [Paper 03: The Computational Cost of Local Semantic Search](docs/whitepapers/03-index-persistence-and-performance.md) is a retrospective Phase 12A publication released after Paper 04; its number reflects the Phase 12 position in the series, not publication order.

Paper 00 is the recommended starting point for the research path; it connects the build, AI-assisted and research paths without replacing the technical papers. The most recent implementation phase is [Phase 14 — Incremental Document Indexing and Computational Reuse](docs/14-incremental-document-indexing.md). It extends the Phase 12/13 persistence architecture with document-level change detection, safe passage and embedding reuse, schema-3 catalogs, complete BM25 reconstruction, source-snapshot revalidation and a measured crossover study. The clean tested benchmark is [Chapter 14 incremental indexing](benchmarks/chapter-14-incremental-indexing.json). No Phase 14A white paper was created.

All three paths share a common implementation, reproducible datasets, automated tests and measurable experimental results.

The objective is not simply to teach developers how to use AI models, but to help them understand, evaluate and engineer systems that incorporate them.

## Quick start

Run the local application from a fresh checkout with Rust/Cargo, Node.js (20.9 or newer) with npm, Git, a browser, and network access for the first dependency and model downloads. Python is optional and is needed only for reference verification or regeneration.

From the repository root, fetch the Rust dependencies, download the pinned model, compile the backend, build both search indexes and install the frontend dependencies. The first pass needs network access; later runs can be offline.

The default configuration is `DOCUMENT_SOURCE=synthetic`, so the bundled 48-document manufacturing demonstration dataset is active without any document environment variables. The directory mode described below needs only the model cache and compiled dependencies; it does not use the generated synthetic index files.

```sh
git clone https://github.com/jroneil/SemanticBench-RS.git
cd SemanticBench-RS

cargo fetch --manifest-path backend/Cargo.toml --locked
export HF_HOME="$PWD/reference-python/.cache/huggingface"
unset HF_HUB_OFFLINE
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example simple
cargo build --release --manifest-path backend/Cargo.toml --locked --offline
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example semantic_search -- build
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example bm25_search -- build
(cd frontend/semanticbench-ui && npm ci)
```

If an index already exists, reuse it or use the same example commands with `rebuild` instead of `build` after changing documents or configuration.

Start the Rust backend in one terminal from the repository root:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

Start the Next.js frontend in a second terminal. `BACKEND_URL` is read by the Next.js server, not by the browser, and the optional `frontend/semanticbench-ui/.env.local` file is the recommended place to set it. Use only `KEY=value` lines, never a shell command:

```sh
cd frontend/semanticbench-ui
cat > .env.local <<'EOF'
BACKEND_URL=http://127.0.0.1:8080
EOF
npm run dev
```

The default backend address is already `http://127.0.0.1:8080`, so this file is optional for the default. If the backend uses `PORT=18080`, set `BACKEND_URL=http://127.0.0.1:18080` instead and restart Next.js.

Open <http://localhost:3000>. Both terminals must remain running. For an optimized frontend build, stop development mode and run `npm run build` followed by `BACKEND_URL=http://127.0.0.1:8080 PORT=3000 npm run start` in `frontend/semanticbench-ui`.

The `18080` backend and `13000` frontend ports in the automated integration-testing instructions are test ports, not the normal application defaults.

Check backend readiness:

```sh
curl -sS http://127.0.0.1:8080/api/health
```

Expected: `{"bm25_ready":true,"model_ready":true,"semantic_ready":true,"status":"ok"}`.

Port 8080 is the API backend and has no page at its root. Opening <http://127.0.0.1:8080/> returns `{"error":"endpoint not found"}`; use <http://localhost:3000> for the interface and <http://127.0.0.1:8080/api/health> for the readiness check.

First hybrid demonstration: select **Compare all three**, leave **Top 5**, and search `SPEC-482`. The hybrid column should rank **QIN-001** with an **EXACT ID** badge, while the semantic and BM25 columns remain visible. Search `SPEC-452` to see the explicit no-exact-match message in the hybrid column while semantic results remain visible. For the original two-method comparison, **Compare both** with `vendor sent us bad parts` still places **NCR-004** first in semantic and **MNT-004** first in BM25 on the recorded corpus. The interface also offers example queries and a document browser.

The complete setup, manual acceptance test, API reference, automated test commands, three-terminal integration procedure and troubleshooting are in [docs/RUN-AND-TEST.md](docs/RUN-AND-TEST.md). Implementation details are in [Chapter 8](tutorial/08-nextjs-search-interface.md).

### Use a local documentation directory

The bundled synthetic demonstration collection is the default. To search a local directory instead, set `DOCUMENT_SOURCE=directory`, a directory path, and an optional collection name. The directory loader recursively indexes Markdown (`.md`) and plain-text (`.txt`) files, does not follow symbolic links, skips hidden files/directories and configured exclusions, and never modifies source files. Relative roots are resolved against the backend process working directory.

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=/path/to/project/docs \
DATASET_NAME=my-project-docs \
DOCUMENT_CHUNK_STRATEGY=heading \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=0 \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

Directory mode builds the semantic, BM25 and hybrid indexes, persists them in a validated cache, and reuses a compatible index at the next startup; it never loads the synthetic index files. The Phase 11 directory default is heading-aware chunking at 128 content tokens and zero overlap. `DOCUMENT_CHUNK_STRATEGY=fixed` with 128/0 remains available as the Phase 10 comparison baseline. Phase 13 adds optional `DOCUMENT_TAIL_BALANCING` and independent `DOCUMENT_SEMANTIC_CONTEXT` / `DOCUMENT_BM25_CONTEXT` settings; both transforms are disabled by default, so the baseline is unchanged. Startup can take longer for large documentation trees; heading-aware chunking also does more parsing work before embedding. Add `DOCUMENT_EXCLUDE=drafts,generated,*.draft.md` to skip configured relative path components or patterns. The Phase 10 loader reference is [docs/10-configurable-document-directory.md](docs/10-configurable-document-directory.md); the Phase 11 chunking design, configuration, evaluation and recommendation are in [docs/11-heading-aware-chunking.md](docs/11-heading-aware-chunking.md); the Phase 12 persistence format, validation, lifecycle and benchmark are in [docs/12-persistent-directory-indexes-and-performance.md](docs/12-persistent-directory-indexes-and-performance.md); the Phase 13 experiment, token-budget policy, compatibility changes, results and recommendation are in [docs/13-contextual-passage-enrichment.md](docs/13-contextual-passage-enrichment.md); an example file is [backend/document-source.example.env](backend/document-source.example.env).

Directory caches live under `DIRECTORY_INDEX_DIR` (default `<backend>/indexes/directory`) and are Git-ignored. `DIRECTORY_INDEX_MODE` selects `auto` (reuse a valid compatible index or build), `cache-only` (refuse to build) or `rebuild` (ignore a compatible index). The first `auto` startup computes the source fingerprint and builds a generation; a later process loads it only after validating the source identity, model, chunking, formats, manifests, checksums, embeddings and BM25 data.

```sh
DIRECTORY_INDEX_DIR=/var/tmp/my-project-indexes \
DIRECTORY_INDEX_MODE=auto \
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=/path/to/project/docs \
DATASET_NAME=my-project-docs \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

The backend has no implicit fallback from a missing or invalid directory cache to the synthetic collection. In `cache-only` mode a missing or invalid cache is an error. An explicit `rebuild` replaces the active generation; a failed replacement leaves the last valid generation intact. Directory startup writes bounded progress to standard error. `GET /api/info` reports `index_lifecycle`; the interface shows startup mode, compatibility, validation, creation time, initialization time, footprint and identity in **About this lab**.

Inspect, rebuild or remove selected cache entries without loading the model:

```sh
backend/target/release/semanticbench index inspect
backend/target/release/semanticbench index inspect <INDEX_ID>
backend/target/release/semanticbench index rebuild
backend/target/release/semanticbench index remove <INDEX_ID>
```

`index rebuild` requires directory mode. `index remove` is explicit and refuses a live build lock. The directory cache is validated independently of the synthetic index files.

Start the frontend as above with the same `.env.local` (set `BACKEND_URL` if the backend is not on 8080), then verify the active collection:

```sh
curl -sS http://127.0.0.1:8080/api/info
```

Expected fields include `"source_type":"directory"`, `"collection_name":"my-project-docs"`, the document and passage counts, `"supported_file_types":["md","txt"]`, `"index_ready":true`, a numeric `"index_build_ms"`, `"index_lifecycle"` and the active `chunking` object. The manufacturing example buttons are hidden while a directory collection is active; search results show each document's relative source path, section breadcrumb and source line range, and the document browser renders Markdown safely without executing embedded HTML or scripts.

If the configured root is missing, inaccessible, or contains no indexable documents, startup fails explicitly and never falls back to the synthetic dataset. To return to the demonstration collection, set `DOCUMENT_SOURCE=synthetic` (or remove the document variables) and restart the backend.

### Test and benchmark

From the repository root, with the cached model and both indexes present:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo test --release --manifest-path backend/Cargo.toml --locked --offline
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test directory --test directory_api --test startup
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test chunking --test chunking_dataset
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test persistence --test fingerprint --test chunking_parity
cargo fmt --manifest-path backend/Cargo.toml --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings
```

From `frontend/semanticbench-ui` (stop a running development server before the production build):

```sh
npm run typecheck
npm run lint
npm run build
```

The fixture and browser test commands need running servers; use the complete instructions in [docs/RUN-AND-TEST.md](docs/RUN-AND-TEST.md) Section I. The Phase 09 benchmark comparison is reproducible from the repository root:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example benchmark_hybrid
```

It writes per-query rankings and summary metrics to [benchmarks/chapter-09-comparison.json](benchmarks/chapter-09-comparison.json). Design, ground truth, measured results and limitations are in [docs/09-identifier-aware-hybrid-retrieval.md](docs/09-identifier-aware-hybrid-retrieval.md). The original synthetic benchmark results and the default demonstration mode are preserved.

The Phase 11 chunking comparison is reproducible with the labeled `datasets/chunking/` collection:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_chunking
```

It writes [benchmarks/chapter-11-chunking.json](benchmarks/chapter-11-chunking.json). The design, metrics, results and recommendation are in [docs/11-heading-aware-chunking.md](docs/11-heading-aware-chunking.md). The benchmark compares fixed-token and heading-aware chunking and does not change the synthetic demonstration benchmark.

Phase 12 has a standalone cross-process persistence demonstration and a reproducible public benchmark:

```sh
cargo build --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example persistence_demo
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_persistence -- --output /tmp/chapter-12-public.json
```

The demonstration builds, persists, restarts in `cache-only` mode, compares query results, modifies a copied document, detects the stale cache, demonstrates the cache-only refusal and rebuilds. The harness measures cold and warm server readiness, stale and corrupt startup behavior, library stages, memory, disk footprint and current heading/fixed chunking. Its committed evidence is [benchmarks/chapter-12-persistence.json](benchmarks/chapter-12-persistence.json), with raw baseline and parity files in [benchmarks/chapter-12-raw/](benchmarks/chapter-12-raw/); the design, validation, format and limitations are in [docs/12-persistent-directory-indexes-and-performance.md](docs/12-persistent-directory-indexes-and-performance.md).

Phase 13 has a separate public supplemental collection and a reproducible
six-configuration evaluation:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_contextual_enrichment -- \
  --output /tmp/chapter-13-contextual-enrichment.json
```

The harness evaluates A (baseline), B (tail only), C (semantic context), D
(BM25 context), E (both contexts) and F (combined), plus a separate
current-heading/full/title secondary comparison, on both the Phase 11 and
supplemental collections. It validates labels before building indexes, builds
and reloads isolated persistent indexes, records passage length and context
overhead, retrieval and procedural metrics, identifier evidence, duplicates,
costs and query-level results. The committed evidence is
[benchmarks/chapter-13-contextual-enrichment.json](benchmarks/chapter-13-contextual-enrichment.json),
with the public-safe private acceptance in
[benchmarks/chapter-13-raw/](benchmarks/chapter-13-raw/). The collection is
[datasets/contextual-enrichment/](datasets/contextual-enrichment/), and the
guide is
[docs/13-contextual-passage-enrichment.md](docs/13-contextual-passage-enrichment.md).
The recommended experimental configuration is F for hybrid ranking and
procedural completeness, with E as the simpler semantic-priority alternative;
the directory default remains the Phase 11 baseline with both transforms
disabled.

The before/after chunking performance profile is reproducible with:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example profile_chunking > /tmp/chapter-12-profile.json
```

It records tokenizer work, fits checks, passage counts, embedding and construction times and peak memory for fixed 128/0 and heading 128/0. The same [Phase 12 guide](docs/12-persistent-directory-indexes-and-performance.md) documents the chunking-only and digest-parity commands.

Phase 14 has a standalone incremental-indexing example and a reproducible
controlled benchmark:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example simple_incremental_index
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_incremental_indexing -- \
  --output /tmp/chapter-14-incremental-indexing.json
```

The benchmark compares S0–S13 (no change, add, modify, delete, rename, mixed,
1%–100% modified, incompatible configuration and corrupt previous index) and C1
(S2 under the Phase 13 contextual/tail configuration). It compares semantic,
BM25, hybrid and exact-identifier results against independent complete rebuilds,
records passage/embedding reuse and storage, and measures the changed-fraction
crossover. The clean artifact is
[benchmarks/chapter-14-incremental-indexing.json](benchmarks/chapter-14-incremental-indexing.json);
the public collection is
[datasets/incremental-indexing/](datasets/incremental-indexing/) and the guide
is [docs/14-incremental-document-indexing.md](docs/14-incremental-document-indexing.md).
No Phase 14A white paper was created.

## What you will learn

- Navigate the Hugging Face Hub and understand model cards, licenses, revisions, tokenizers, and model weights.
- Generate reference embeddings using Python and Sentence Transformers.
- Execute an embedding model locally in Rust using Candle.
- Validate Rust embeddings against the Python reference.
- Implement cosine similarity search and a BM25 keyword baseline.
- Add identifier-aware hybrid retrieval using reciprocal rank fusion and exact reference constraints.
- Configure a read-only local Markdown/plain-text document directory alongside the default synthetic collection.
- Compare fixed-token and heading-aware Markdown chunking with labeled document-level and passage-level judgments.
- Understand deterministic source fingerprints, compatibility identities, validated caches and safe index publication.
- Measure cold versus warm startup, reuse and index cost for a local directory collection.
- Detect document-level changes, reuse compatible passages and embeddings, reconstruct global BM25 and validate an incremental candidate against a source snapshot.
- Interpret changed-fraction reuse, fallback and complete-rebuild crossover results rather than assuming incremental indexing always wins.
- Expose retrieval through an Axum REST API and a minimal Next.js interface.
- Measure retrieval quality and performance using reproducible experiments.
- Prepare a public dataset and demonstration for Hugging Face.

## Example use case

A small collection of synthetic manufacturing procedures provides a practical retrieval task. A search for “what do we do with a gauge that reads wrong?” might retrieve a procedure titled “Out-of-Tolerance Instrument Disposition,” even when the wording differs substantially.

The evaluation will also include exact identifiers, part numbers, and specification references where keyword search may perform better. Neither retrieval method is assumed to win.

## Screenshots

The comparison workspace after searching for `vendor sent us bad parts`. Semantic retrieval is on the left, BM25 is on the right, and the overlap panel and per-result markers compare the two rankings.

![Semantic and BM25 search comparison](docs/screenshots/chapter-08-comparison.png)

The same interface at a narrow viewport:

<img src="docs/screenshots/chapter-08-mobile.png" width="320" alt="Narrow-screen layout with stacked semantic and BM25 results">

The identifier-aware comparison for `SPEC-482`: semantic, BM25 and hybrid columns, pairwise overlap, the RRF score and the exact-identifier badge.

![Compare all three for SPEC-482](docs/screenshots/chapter-09-compare-all.png)

The missing-identifier case for `SPEC-452`: the hybrid column shows the explicit message while the semantic results remain visible.

![Missing identifier message with semantic results retained](docs/screenshots/chapter-09-missing-identifier.png)

Screenshots are produced by the Playwright integration tests against the local Rust backend; see [docs/RUN-AND-TEST.md](docs/RUN-AND-TEST.md) for the browser testing procedure.

## Technology stack

| Component | Technology |
|---|---|
| Backend | Rust, Axum, Tokio |
| Frontend | Next.js, TypeScript |
| Local inference | Hugging Face Candle |
| Model retrieval | hf-hub |
| Tokenization | Hugging Face Tokenizers |
| Reference implementation | Python, sentence-transformers |
| Initial model | sentence-transformers/all-MiniLM-L6-v2 |
| Keyword retrieval | Native Rust BM25 |
| Semantic retrieval | In-memory cosine similarity |
| Hybrid retrieval | Reciprocal rank fusion with exact identifier constraints |
| Document sources | Synthetic JSON by default; read-only Markdown/plain-text directory |
| Directory chunking | Fixed-token and heading-aware Markdown (`pulldown-cmark`), configurable token budget and overlap |
| Directory index persistence | Versioned, checksummed generations with atomic publication and compatibility validation |
| Data | Local text, Markdown, or JSON fixtures |
| Packaging | Docker Compose (later chapter) |

## Architecture

```mermaid
flowchart TD
    UI[Next.js interface] --> API[Axum REST API]
    API --> BM25[BM25 keyword search]
    API --> SEM[Semantic search]
    API --> HYB[Hybrid RRF + identifier constraint]
    SEM --> CANDLE[Candle inference]
    CANDLE --> MODEL[Hugging Face model files]
    SYN[Synthetic JSON dataset] --> LOADER[Document source loader]
    DIR[Directory .md/.txt] --> LOADER
    LOADER --> DOCS[Active document collection]
    DOCS --> CHUNKER[Fixed-token or heading-aware chunker]
    CHUNKER --> BM25
    CHUNKER --> SEM
    CHUNKER -. persist .-> CACHE[(Validated directory index cache)]
    CACHE -. validated reuse .-> BM25
    CACHE -. validated reuse .-> SEM
    BM25 --> HYB
    SEM --> HYB
    PY[Python reference] -. numerical parity tests .-> CANDLE
```

Model files are downloaded from the Hub and inference runs locally. The synthetic JSON dataset remains the default source. A configured directory replaces it for that process; the first run builds a cache generation and a later run can validate and reuse it. The core tutorial does not require a paid inference API or a GPU.

## Tutorial roadmap

| Chapter | Topic | Status |
|---|---|---|
| 01 | [Hugging Face fundamentals](tutorial/01-hugging-face.md) | Complete |
| 02 | [Python reference embeddings](tutorial/02-python-reference.md) | Complete |
| 03 | [Rust and Candle inference](tutorial/03-rust-candle-inference.md) | Complete |
| 04 | [Embedding correctness and parity](tutorial/04-embedding-correctness-and-parity.md) | Complete |
| 05 | [Semantic search](tutorial/05-semantic-document-search.md) | Complete |
| 06 | [BM25 keyword search](tutorial/06-bm25-keyword-search.md) | Complete |
| 07 | [Axum REST API](tutorial/07-axum-rest-api.md) | Complete |
| 08 | [Next.js frontend](tutorial/08-nextjs-search-interface.md) | Complete |
| 09 | Identifier-aware hybrid retrieval and initial comparison ([guide](docs/09-identifier-aware-hybrid-retrieval.md)) | Implemented; broader evaluation planned |
| 10 | Publishing the tutorial and demonstration | Planned |

Chapters will be published incrementally in `tutorial/`. Each chapter will explain the concepts, implementation steps, expected and observed results, verification commands, and troubleshooting. Git checkpoints will allow readers to follow the implementation progressively.

Phase 10 (configurable document directory) is implemented and documented in [docs/10-configurable-document-directory.md](docs/10-configurable-document-directory.md), outside the numbered tutorial chapters.

Phase 11 (heading-aware chunking and retrieval evaluation) is implemented and documented in [docs/11-heading-aware-chunking.md](docs/11-heading-aware-chunking.md), also outside the numbered tutorial chapters.

Phase 12 (persistent directory indexes and startup optimization) is implemented and documented in [docs/12-persistent-directory-indexes-and-performance.md](docs/12-persistent-directory-indexes-and-performance.md), also outside the numbered tutorial chapters. The synthetic demonstration, its fixed 128/16 configuration and the Phase 09/10/11 evidence remain preserved.

Phase 13 (contextual passage enrichment and tail balancing) is implemented and
documented in [docs/13-contextual-passage-enrichment.md](docs/13-contextual-passage-enrichment.md),
outside the numbered tutorial chapters. It preserves the synthetic
demonstration, the Phase 11 directory default and the Phase 09–12 artifacts.

## Detailed setup and verification

The [run-and-test guide](docs/RUN-AND-TEST.md) documents prerequisites, clean-checkout setup, two-process startup, manual acceptance testing, every API endpoint, individual test targets, three-terminal integration testing, troubleshooting and stopping/restarting. [Chapter 8](tutorial/08-nextjs-search-interface.md) explains the interface implementation. The [Phase 09 guide](docs/09-identifier-aware-hybrid-retrieval.md) explains the hybrid strategy, identifier ground truth and measured comparison. The [Phase 10 guide](docs/10-configurable-document-directory.md) documents the directory loader, configuration precedence, safety boundaries and real-world acceptance. The [Phase 11 guide](docs/11-heading-aware-chunking.md) documents the chunking strategies, labeled evaluation, metrics, results and recommendation. The [Phase 12 guide](docs/12-persistent-directory-indexes-and-performance.md) documents the persistence format, source fingerprint, compatibility identity, validation, publication, lifecycle, chunking optimization and benchmarks. The [Phase 13 guide](docs/13-contextual-passage-enrichment.md) documents the enrichment experiment, token-budget policy, persistence versioning, results, costs and limitations. The [tutorial index](tutorial/README.md) records the observed environment and chapter instructions.

See the [benchmark methodology](docs/BENCHMARK-METHODOLOGY.md) for the protocol.

## Evaluation methodology

All retrieval methods use the same document corpus and labeled queries. The Phase 09 identifier-aware comparison reports:

- Recall@1, Recall@3 and Recall@5.
- Mean reciprocal rank (MRR@10).
- Exact identifier detection and false-positive behavior for missing identifiers.
- Query execution latency for semantic, BM25 and hybrid retrieval.

The bundled synthetic benchmark remains the default and its committed results are preserved. The broader evaluation roadmap will extend this to the original labeled query set with Recall@5 and Recall@10, indexing time, and the Python/Rust numerical agreement report. Phase 11 adds a separate labeled chunking comparison with document-level and passage-level recall/MRR, identifier behavior, duplicate-document counts, index cost and repeated latency measurements; see [docs/11-heading-aware-chunking.md](docs/11-heading-aware-chunking.md) and [benchmarks/chapter-11-chunking.json](benchmarks/chapter-11-chunking.json). Phase 12 adds cold/warm index persistence, validation, stale/corrupt handling, startup progress and heading-chunker performance measurements; see [docs/12-persistent-directory-indexes-and-performance.md](docs/12-persistent-directory-indexes-and-performance.md) and [benchmarks/chapter-12-persistence.json](benchmarks/chapter-12-persistence.json). Phase 13 adds a separate supplemental collection, tail balancing, independent semantic/BM25 heading context, token-budget handling, procedural-completeness annotations, context-only identifier diagnostics and a compatible schema-2 cache identity; see [docs/13-contextual-passage-enrichment.md](docs/13-contextual-passage-enrichment.md) and [benchmarks/chapter-13-contextual-enrichment.json](benchmarks/chapter-13-contextual-enrichment.json). Phase 14 adds document-level incremental indexing, schema-3 catalogs, safe passage/embedding reuse, complete BM25 reconstruction, source-snapshot revalidation and a measured changed-fraction crossover; see [docs/14-incremental-document-indexing.md](docs/14-incremental-document-indexing.md) and [benchmarks/chapter-14-incremental-indexing.json](benchmarks/chapter-14-incremental-indexing.json). These measurements report retrieval quality, startup, memory, disk and parity; they do not change the retrieval-quality claims of earlier phases. Model revisions, dataset versions, hardware, execution settings and measurement procedures are recorded. Synthetic data is useful for learning but does not establish general real-world retrieval performance. Results are reported only for executed experiments; see [docs/09-identifier-aware-hybrid-retrieval.md](docs/09-identifier-aware-hybrid-retrieval.md) and [benchmarks/chapter-09-comparison.json](benchmarks/chapter-09-comparison.json). Local-directory acceptance is qualitative unless a labeled evaluation set is supplied; see [docs/10-configurable-document-directory.md](docs/10-configurable-document-directory.md).

## Scope boundaries

The core tutorial starts with one model, CPU inference, a small document corpus, and no more than three frontend screens. It deliberately excludes databases, authentication, administration, RAG, chatbots, fine-tuning, GPU acceleration, and enterprise infrastructure.

Additional models such as BGE-small and E5-small and public benchmark datasets are optional experiments, not prerequisites for completing the tutorial. The local identifier-aware hybrid strategy, configurable Markdown/plain-text directory loading, heading-aware directory chunking, persisted validated directory indexes, optional deterministic heading context/tail balancing and document-level incremental indexing are implemented; this is not a production search platform. PDF/Word parsing, filesystem monitoring, continuous/distributed indexing, multiple simultaneous collections and browser-driven filesystem browsing remain outside Phase 14. Persistent indexes are an application cache, not a database or a substitute for source control; see [docs/12-persistent-directory-indexes-and-performance.md](docs/12-persistent-directory-indexes-and-performance.md), [docs/13-contextual-passage-enrichment.md](docs/13-contextual-passage-enrichment.md) and [docs/14-incremental-document-indexing.md](docs/14-incremental-document-indexing.md).

## Repository layout

```text
semanticbench-rs/
├── README.md
├── AGENTS.md
├── LICENSE
├── backend/
├── frontend/
│   └── semanticbench-ui/
├── reference-python/
├── datasets/
│   └── contextual-enrichment/
├── docs/
├── benchmarks/
└── tutorial/
```

The Next.js search interface lives in `frontend/semanticbench-ui/`.

## Public deliverables

The intended deliverables are a GitHub reference implementation, a chapter-by-chapter Markdown tutorial, a consolidated downloadable tutorial document, a Hugging Face evaluation dataset, and a Hugging Face Space if its resource requirements permit.

## License

The repository contains an MIT license; public release remains subject to project-owner approval. Models, datasets, and dependencies retain their respective licenses. No third-party material will be redistributed without verifying its terms.

## Resources

- [Hugging Face Hub](https://huggingface.co/docs/hub/index)
- [Candle](https://github.com/huggingface/candle)
- [Initial embedding model](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2)
- [Sentence Transformers](https://www.sbert.net/)
- [Tantivy](https://github.com/quickwit-oss/tantivy)

---

**Learn the technology. Prove the results. Teach the reader. Keep the project small.**
