# SemanticBench-RS tutorial

This tutorial helps software developers who know how to build applications but are new to machine learning learn how model artifacts become local embeddings, and how to evaluate retrieval. Readers unfamiliar with practical AI architecture should start with [Paper 00: AI Where It Matters](../docs/whitepapers/00-ai-where-it-matters.md); the tutorial remains the build path. The goal is to understand Hugging Face, reproduce a Python reference, implement CPU inference in Rust, verify parity, compare semantic search with BM25, and report actual results.

## Prerequisites and setup

You should be comfortable with a terminal, Git, basic Rust and Python, HTTP APIs, and JavaScript/TypeScript for the later frontend chapter. No prior ML experience is assumed. Chapter 1 needs a web browser and internet access; it downloads no model weights and needs no account. To reproduce later chapters, you will need Git, Rust and Cargo, Python with pip and virtual environment support, Node.js and npm, and internet access for dependencies and the initial model download. Install these using their official instructions if missing; this chapter does not install software. Docker is optional for later packaging. A GPU, paid API, and Ollama are not required.

From a checkout, enter the repository and open `tutorial/01-hugging-face.md`; follow its browser exercise. Verify local tools when needed:

```sh
rustc --version
cargo --version
python3 --version
python3 -m pip --version
python3 -m venv --help
node --version
npm --version
git --version
```

On 2026-12-14 the development machine reported Ubuntu 26.04.1 LTS; rustc 1.100.0, Cargo 1.100.0; Python 3.14.4, pip 25.1.1; Node.js 24.18.0, npm 12.1.0; Git 2.53.0; Docker 29.9.3. The listed executables were available; Python 3.14.4 was used for the Chapter 2 virtual environment; its standard venv bootstrap needed the workaround described in that chapter. Compatibility with future dependencies has not been verified. These are observations, not minimum versions or a claim that future chapters run. Docker daemon availability was not tested.

## Chapters

| Chapter | Topic | Status |
|---|---|---|
| 01 | [Hugging Face fundamentals](01-hugging-face.md) | Complete |
| 02 | [Python reference embeddings](02-python-reference.md) | Complete |
| 03 | [Rust and Candle inference](03-rust-candle-inference.md) | Complete |
| 04 | [Embedding correctness and parity](04-embedding-correctness-and-parity.md) | Complete |
| 05 | [Semantic search](05-semantic-document-search.md) | Complete |
| 06 | [BM25 keyword search](06-bm25-keyword-search.md) | Complete |
| 07 | [Axum REST API](07-axum-rest-api.md) | Complete |
| 08 | [Next.js frontend](08-nextjs-search-interface.md) | Complete |
| 09 | [Identifier-aware hybrid retrieval and initial comparison](../docs/09-identifier-aware-hybrid-retrieval.md) | Implemented; broader evaluation planned |
| 10 | Publishing the tutorial and demonstration | Planned |

Phase 10 (configurable document directory) is implemented outside the numbered tutorial chapters; see [the Phase 10 guide](../docs/10-configurable-document-directory.md).

Phase 11 (heading-aware document chunking and retrieval evaluation) is implemented outside the numbered tutorial chapters; see [the Phase 11 guide](../docs/11-heading-aware-chunking.md).

Phase 12 (persistent directory indexes and performance optimization) is implemented outside the numbered tutorial chapters; see [the Phase 12 guide](../docs/12-persistent-directory-indexes-and-performance.md). It adds deterministic source fingerprinting, validated cache generations, compatibility checks, safe publication, startup progress, API/frontend lifecycle metadata, and guarded heading-chunking performance improvements. The synthetic demonstration and earlier retrieval results remain preserved.

Phase 13 (contextual passage enrichment and tail balancing) is implemented
outside the numbered tutorial chapters; see [the Phase 13 guide](../docs/13-contextual-passage-enrichment.md).
It adds a separate fictional supplemental collection and labels, controlled
A–F retrieval comparisons, deterministic heading context, token-budget
handling, optional tail balancing, procedural source-span annotations,
context-only identifier diagnostics and schema-2 cache compatibility. The
synthetic demonstration, the Phase 11 directory default and the Phase 09–12
evidence remain preserved.

Phase 14 (incremental document indexing and computational reuse) is implemented
outside the numbered tutorial chapters; see [the Phase 14 guide](../docs/14-incremental-document-indexing.md).
It adds document-level identity and change planning, safe passage/embedding reuse,
schema-3 catalogs, complete BM25 reconstruction, source-snapshot revalidation,
`index plan`, the standalone incremental example, the public incremental dataset
and a measured crossover study. The Phase 09–13 behavior, synthetic demonstration
and historical artifacts remain preserved. No Phase 14A white paper was created.

The Phase 13A research paper is [Paper 04: Beyond Token Boundaries](../docs/whitepapers/04-contextual-passage-enrichment.md).
The retrospective Phase 12A paper is [Paper 03: The Computational Cost of Local Semantic Search](../docs/whitepapers/03-index-persistence-and-performance.md);
it was published after Paper 04 and fills the Phase 12 position in the series.
The [white paper register](../docs/whitepapers/README.md) lists the papers, the
reproducible evidence and the research boundary of the private acceptance.

Reproduce a completed chapter by checking out its `chapter-NN` Git tag in a separate checkout, reading its prerequisites, and following its commands and verification steps. Chapter 1 has a browser-only exercise; Chapter 2 documents its Python environment and fixture generation; Chapter 3 runs the pinned model in Rust. Phase 09 extends the retrieval implementation and adds a measured comparison; its report is outside the numbered tutorial chapters. Future chapters will document their own pinned dependencies, model revision, inputs, expected results and troubleshooting as they are completed; planned chapters have no reproducible implementation yet.

The project is deliberately small: one embedding model, CPU inference, synthetic data, local retrieval and a minimal UI. Directory indexes can be persisted as validated local caches; synthetic retrieval remains the default demonstration. The project excludes databases, authentication, GPU support, RAG and production infrastructure. Synthetic benchmark results will not establish general real-world performance. See the [project requirements](../docs/PRD.md) and [benchmark methodology](../docs/BENCHMARK-METHODOLOGY.md).
