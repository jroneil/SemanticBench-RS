# SemanticBench-RS

**A hands-on tutorial for Hugging Face, local AI inference in Rust, and reproducible semantic search evaluation.**

> Project status: Chapters 1–8 complete. Formal retrieval benchmarks are not yet available.

## About

SemanticBench-RS is a small, tutorial-first learning project for experienced software developers who are new to machine learning. It explores how to download and execute a Hugging Face embedding model locally, verify its numerical correctness, and compare semantic retrieval with traditional keyword search.

The goal is not to build an enterprise search platform. The goal is to understand the technology, reproduce the results, and share what we learn through a public tutorial and working reference implementation.

## Quick start

Run the local application from a fresh checkout with Rust/Cargo, Node.js (20.9 or newer) with npm, Git, a browser, and network access for the first dependency and model downloads. Python is optional and is needed only for reference verification or regeneration.

From the repository root, fetch the Rust dependencies, download the pinned model, compile the backend, build both search indexes and install the frontend dependencies. The first pass needs network access; later runs can be offline.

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

Start the Next.js frontend in a second terminal:

```sh
cd frontend/semanticbench-ui
npm run dev
```

Open <http://localhost:3000>. Both terminals must remain running. Keep the backend on its default port 8080 unless it is occupied; if you use `PORT=18080`, start Next.js with `BACKEND_URL=http://127.0.0.1:18080`. `BACKEND_URL` is a server-side variable, not a browser variable. For an optimized frontend build, stop development mode and run `npm run build` followed by `BACKEND_URL=http://127.0.0.1:8080 PORT=3000 npm run start` in `frontend/semanticbench-ui`.

The `18080` backend and `13000` frontend ports in the automated integration-testing instructions are test ports, not the normal application defaults.

Check backend readiness:

```sh
curl -sS http://127.0.0.1:8080/api/health
```

Expected: `{"bm25_ready":true,"model_ready":true,"semantic_ready":true,"status":"ok"}`.

Port 8080 is the API backend and has no page at its root. Opening <http://127.0.0.1:8080/> returns `{"error":"endpoint not found"}`; use <http://localhost:3000> for the interface and <http://127.0.0.1:8080/api/health> for the readiness check. No `.env` file is required; if you create one in `frontend/semanticbench-ui`, use only `KEY=value` lines such as `BACKEND_URL=http://127.0.0.1:8080`, not a shell command.

First demonstration query: **Compare both**, **Top 5**, query `vendor sent us bad parts`. On the recorded corpus, semantic search ranks **NCR-004** first and BM25 ranks **MNT-004** first. The interface also offers example queries and a document browser.

The complete setup, manual acceptance test, API reference, automated test commands, three-terminal integration procedure and troubleshooting are in [docs/RUN-AND-TEST.md](docs/RUN-AND-TEST.md). Implementation details are in [Chapter 8](tutorial/08-nextjs-search-interface.md).

## What you will learn

- Navigate the Hugging Face Hub and understand model cards, licenses, revisions, tokenizers, and model weights.
- Generate reference embeddings using Python and Sentence Transformers.
- Execute an embedding model locally in Rust using Candle.
- Validate Rust embeddings against the Python reference.
- Implement cosine similarity search and a BM25 keyword baseline.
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

Screenshots are produced by the Playwright integration test against the local Rust backend; see [docs/RUN-AND-TEST.md](docs/RUN-AND-TEST.md) for the browser testing procedure.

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
| Data | Local text, Markdown, or JSON fixtures |
| Packaging | Docker Compose (later chapter) |

## Planned architecture

```mermaid
flowchart TD
    UI[Next.js interface] --> API[Axum REST API]
    API --> BM25[BM25 keyword search]
    API --> SEM[Semantic search]
    SEM --> CANDLE[Candle inference]
    CANDLE --> MODEL[Hugging Face model files]
    BM25 --> DOCS[Local document corpus]
    SEM --> DOCS
    PY[Python reference] -. numerical parity tests .-> CANDLE
```

Model files are downloaded from the Hub and inference runs locally. The core tutorial does not require a paid inference API or a GPU.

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
| 09 | Retrieval evaluation and benchmarks | Planned |
| 10 | Publishing the tutorial and demonstration | Planned |

Chapters will be published incrementally in `tutorial/`. Each chapter will explain the concepts, implementation steps, expected and observed results, verification commands, and troubleshooting. Git checkpoints will allow readers to follow the implementation progressively.

## Detailed setup and verification

The [run-and-test guide](docs/RUN-AND-TEST.md) documents prerequisites, clean-checkout setup, two-process startup, manual acceptance testing, every API endpoint, individual test targets, three-terminal integration testing, troubleshooting and stopping/restarting. [Chapter 8](tutorial/08-nextjs-search-interface.md) explains the interface implementation. The [tutorial index](tutorial/README.md) records the observed environment and chapter instructions.

See the [benchmark methodology](docs/BENCHMARK-METHODOLOGY.md) for the proposed protocol.

## Evaluation methodology

Both retrieval methods will use the same document corpus and labeled queries. The initial benchmark will report:

- Recall@5 and Recall@10.
- Mean reciprocal rank (MRR).
- Indexing time and query latency.
- Numerical agreement between Python and Rust embeddings.

Model revisions, dataset versions, hardware, execution settings, and measurement procedures will be recorded. Synthetic data is useful for learning but does not establish general real-world retrieval performance. Results will be published only after the experiments have been executed.

## Scope boundaries

The core tutorial starts with one model, CPU inference, a small document corpus, and no more than three frontend screens. It deliberately excludes databases, authentication, administration, RAG, chatbots, fine-tuning, GPU acceleration, and enterprise infrastructure.

Additional models such as BGE-small and E5-small, hybrid retrieval, and public benchmark datasets are optional experiments, not prerequisites for completing the tutorial.

## Planned repository layout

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
