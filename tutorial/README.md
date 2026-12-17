# SemanticBench-RS tutorial

This is the **build path** for SemanticBench-RS. It teaches a developer who knows how to build applications but is new to machine learning how Hugging Face model artifacts become local embeddings, how deterministic retrieval and hybrid ranking work, and how a persistent and incremental retrieval application is assembled.

A reader can follow this tutorial **without using an AI coding assistant**. The AI-assisted path is a parallel record of how the project was directed and reviewed; it is not required to understand or reproduce the implementation.

Readers who want the conceptual architecture first should start with [Paper 00: AI Where It Matters](../docs/whitepapers/00-ai-where-it-matters.md). Readers who want to map chapters, phases, prompts, examples, datasets, benchmarks and papers should use the [learning-path cross-reference matrix](../docs/LEARNING-PATH-MATRIX.md).

## Intended audience and background

You should be comfortable with a terminal, Git, Rust and Cargo, basic Python, HTTP APIs, and JavaScript/TypeScript for the frontend chapter. No prior machine-learning experience is assumed. A browser is needed for Chapter 1 and the interface chapters.

Chapter 1 needs internet access and a browser. Later chapters need internet access for the first Rust/npm dependency and model download; after those are cached, the documented commands can run offline. Python is needed to regenerate or test the Python reference in Chapters 02 and 04 and for reference verification; the Rust core and parity example can use the committed fixture without Python. Docker is optional. No GPU, paid API, Ollama account or hosted inference service is required.

## Learning objectives

By the end you should be able to:

- distinguish tokenization, transformer inference, pooling, normalization and deterministic retrieval;
- reproduce a Python reference and compare it with Rust Candle inference;
- explain semantic, BM25 and hybrid retrieval and their failure modes;
- configure a read-only local document directory;
- compare chunking strategies and explain provenance;
- use validated persistent indexes and safe cache modes;
- explain deterministic context and passaging trade-offs;
- plan and validate an incremental update;
- run the documented tests and reproducible experiments;
- identify which components execute the neural network and which are conventional software.

## Software prerequisites

The tutorial records the environment used for verification rather than prescribing a universal minimum:

- Ubuntu 26.04.1 LTS on the verification machine;
- rustc/Cargo 1.100.0;
- Python 3.14.4 with pip and venv support;
- Node.js 24.18.0 and npm 12.1.0;
- Git 2.53.0;
- Google Chrome for browser tests;
- an accessible Hugging Face model cache.

Install the official tools if they are missing. The tutorial does not install operating-system packages. The [run-and-test guide](../docs/RUN-AND-TEST.md) gives the full clean-checkout sequence. The machine values above are observations, not a claim that only those versions work.

## First chapter and sequence

Start with [Chapter 1 — Understanding Hugging Face](01-hugging-face.md). It is a browser and model-card exercise with no model download.

The complete sequence is:

| Chapter | What it teaches | Type |
|---|---|---|
| [01](01-hugging-face.md) | Hugging Face distribution, model cards, revisions, tokenizers and weights | Conceptual/build introduction |
| [02](02-python-reference.md) | Python sentence-transformers reference, fixtures and verification | Build |
| [03](03-rust-candle-inference.md) | Local Candle/BERT inference in Rust | Build |
| [04](04-embedding-correctness-and-parity.md) | Python-to-Rust parity tolerances and tests | Build/verification |
| [05](05-semantic-document-search.md) | Passage construction, embeddings, cosine search and persistence | Build |
| [06](06-bm25-keyword-search.md) | Lexical scoring and comparison with semantic search | Build |
| [07](07-axum-rest-api.md) | Axum API, requests, responses and validation | Build |
| [08](08-nextjs-search-interface.md) | Next.js interface, same-origin proxy and document browser | Build |
| [09](09-identifier-aware-hybrid-retrieval.md) | RRF, hard identifier constraints and hybrid evaluation | Guided implementation study |
| [10](10-configurable-document-directory.md) | Read-only Markdown/text directories, exclusions and provenance | Guided implementation study |
| [11](11-heading-aware-chunking.md) | Fixed versus heading-aware passage boundaries | Guided implementation study |
| [12](12-persistent-directory-indexes-and-performance.md) | SHA-256 identity, compatibility, schemas and atomic cache publication | Guided implementation study |
| [13](13-contextual-passage-enrichment.md) | Deterministic heading context, token budgets and tail balancing | Guided implementation study |
| [14](14-incremental-document-indexing.md) | Change detection, safe embedding reuse and BM25 reconstruction | Guided implementation study |

Chapters 01–08 are the progressive build sequence. Chapters 09–14 are guided studies of the completed Phase implementations; they explain the concepts and code and link to the detailed reference guides. They are **not** claimed to be complete from-scratch tutorials for those later phases. The historical Phase 09–14 implementation guides remain the detailed reference:

- [Phase 09 guide](../docs/09-identifier-aware-hybrid-retrieval.md)
- [Phase 10 guide](../docs/10-configurable-document-directory.md)
- [Phase 11 guide](../docs/11-heading-aware-chunking.md)
- [Phase 12 guide](../docs/12-persistent-directory-indexes-and-performance.md)
- [Phase 13 guide](../docs/13-contextual-passage-enrichment.md)
- [Phase 14 guide](../docs/14-incremental-document-indexing.md)

## Historical reproduction and current integration

Chapters 01–08 describe the historical build sequence. The current checkout contains all later phases. Do not interpret current directory/persistence/incremental behavior as existing at an earlier chapter.

Existing Git tags in this checkout are:

```text
chapter-01
chapter-02
chapter-03
chapter-04
chapter-05
chapter-06
chapter-08
```

There is no `chapter-07` tag and there are no `chapter-09`–`chapter-14` tags. For a historical chapter with a tag, check out that tag in a separate worktree/checkout, read its prerequisites and follow its commands. For Chapter 07, use commit `d8d4fe402c5a44ef679a3e168a29ed69e69e9bdd` (`chapt7`), recorded in the chapter; do not assume a tag exists. For the current integrated application, use the default branch and the [run-and-test guide](../docs/RUN-AND-TEST.md).

The tutorial chapters 09–14 study the current integrated implementation. They state where a historical Phase implementation differs and link to the detailed Phase guide. They do not claim that the current checkout is the historical Phase state.

## The completed application

The default application is the synthetic 48-document/48-passage demonstration using fixed-token 128/16. The [root README](../README.md) gives the quick start, directory configuration, architecture, selected findings and current limitations. The [configuration reference](../docs/CONFIGURATION.md) lists the actual environment settings and their defaults; the [API reference](../docs/API.md) lists the endpoints; the [RUN-AND-TEST guide](../docs/RUN-AND-TEST.md) gives installation, offline execution, tests and troubleshooting.

The end state is not a production enterprise search platform. It is an educational and experimental reference implementation with one pinned embedding model, local CPU inference, deterministic retrieval and reproducibility evidence.

## Executable examples

The tutorial uses the real examples in [`backend/examples`](../backend/examples). The most relevant names are:

- `simple` — minimal Rust Candle inference.
- `reference` — Rust reference fixture generation.
- `parity` — Python/Rust parity checks.
- `semantic_search` — semantic index/search example.
- `bm25_search` — BM25 index/search example.
- `benchmark_hybrid` — synthetic hybrid comparison.
- `simple_hybrid` — minimal hand-checkable RRF and exact-identifier illustration (no model).
- `simple_directory` — minimal public directory loading, provenance and exclusion example (no model).
- `chunking_demo` and `chunking_whitepaper` — token-window and heading-boundary examples.
- `persistence_demo` — cross-process cache demonstration.
- `evaluate_persistence` — persistence/startup benchmark.
- `simple_contextual_enrichment` — minimal deterministic context and source-evidence example.
- `evaluate_contextual_enrichment` — controlled A–F context evaluation.
- `simple_incremental_index` — simplified change-planning example.
- `evaluate_incremental_indexing` — controlled incremental benchmark.

Chapters 09, 10 and 13 use the minimal examples as teaching aids and distinguish them from the complete benchmark or integrated application. The linked example files and Phase guides are the authoritative descriptions. Do not invent example names.

## AI-assisted and research companions

The tutorial is one of three paths:

- **Build:** this directory.
- **AI-assisted development:** [prompts/README.md](../prompts/README.md) explains the prompt sequence, review points and historical caveats.
- **Research:** the [white paper register](../docs/whitepapers/README.md) lists Paper 00, Paper 02, Paper 03, Paper 04 and Paper 05, and records the status of the unnumbered preliminary paraphrase study and the missing Paper 01. [Paper 00](../docs/whitepapers/00-ai-where-it-matters.md) is the recommended conceptual starting point; [Paper 05](../docs/whitepapers/05-incremental-indexing.md) is the incremental-indexing study.

The [learning-path matrix](../docs/LEARNING-PATH-MATRIX.md) links each chapter to its implementation phase, prompt, example, guide, dataset, benchmark and paper. Historical findings and negative results are preserved there and in the research papers.

## Verification and next steps

The chapter tests are documented in each chapter and aggregated in [RUN-AND-TEST.md](../docs/RUN-AND-TEST.md). The current suite includes focused and full Rust tests and frontend fixture/integration tests. Counts and exact commands should be checked against the latest [Phase 16A verification record](../docs/PHASE-16A-VERIFICATION-RESULTS.md); do not treat an old count as a guarantee for a future dependency environment.

After Chapter 14, the learning sequence is complete. The independent Phase 15 audit, Phase 15A remediation and Phase 15B independent verification are complete; all six findings are closed with documented limitations. Phase 16 publication preparation and Phase 16A current-tree privacy remediation are complete; historical commits still retain private references and publication remains subject to product-owner decisions. No Chapter 15 is planned. The [reconciliation report](../docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md) records the remaining historical gaps, including the untagged chapters and the unnumbered Paper 01. The Phase 09 prompt is present as product-owner-restored content with historical provenance not independently verified; minimal hybrid, directory and context examples are now available. Paper 05 (Phase 14A) is committed.

## Navigation

Each chapter has a chapter-navigation block at the bottom:

**Previous chapter · Tutorial index · Next chapter**

The chapter files use the Chapter 01–14 numbering above. The conceptual Paper 00 is not a tutorial chapter; it is the recommended introduction for readers who want the architectural idea first.
