# AGENTS.md — SemanticBench-RS

## 1. Project mission

SemanticBench-RS is a small, public, tutorial-first reference implementation for learning Hugging Face, local AI inference in Rust, semantic search, and reproducible retrieval evaluation.

The project is intended for experienced software developers who are new to machine learning and Hugging Face. The tutorial is a primary deliverable, not an afterthought. The application exists to demonstrate the concepts taught in the tutorial.

Success means a reader can follow the tutorial, understand the implementation, and reproduce the results on ordinary CPU hardware. This is not a commercial product or an enterprise search platform.

> **Current scope (Phase 16A).** SemanticBench-RS is intended for local educational and experimental use. Public network deployment is outside the current project scope; authentication, enterprise identity and production infrastructure are not required. The documented frontend and backend bind to loopback; explicit network exposure requires separate review. The independent Phase 15 audit and Phase 15B verification concluded; Phase 16A sanitized current-tree private references and records the history assessment in [docs/PHASE-16A-HISTORY-ASSESSMENT.md](docs/PHASE-16A-HISTORY-ASSESSMENT.md). Private references remain in existing public Git history; the repository is already public. Publication, history changes and any further disclosure require explicit product-owner approval.

## 2. Agent operating rules

- Act as both an implementation assistant and a technical instructor.
- Explain unfamiliar ML concepts, their purpose, and their tradeoffs before implementing them.
- Work incrementally, one tutorial chapter at a time. Do not implement future chapters without explicit approval.
- Inspect the existing repository and current chapter before making changes. Preserve existing work and unrelated files.
- Prefer simple, readable, idiomatic code over abstractions designed for hypothetical future requirements.
- Verify technical assumptions against the relevant model card, official documentation, and installed dependency versions. Do not invent APIs or compatibility claims.
- When a choice materially changes scope, architecture, licensing, cost, or benchmark methodology, explain it and request approval.
- Use local resources by default. Do not use paid inference services, publish externally, or transmit private data without approval.
- Do not conceal failures, fabricate measurements, or describe unexecuted tests as passing.
- Do not create a new planning document for every small task. Keep the README, tutorial chapters, and code synchronized.
- Stop after the requested chapter is complete and report results. Do not automatically proceed through the entire roadmap.

## 3. Approved technology stack

| Component | Technology |
|---|---|
| Backend | Rust, Axum, Tokio |
| Frontend | Next.js, TypeScript |
| Local model inference | Hugging Face Candle |
| Model retrieval | hf-hub |
| Tokenization | Hugging Face Tokenizers |
| Reference implementation | Python, sentence-transformers |
| Keyword retrieval | Native Rust BM25 |
| Semantic retrieval | In-memory cosine similarity |
| Data | Small local text, Markdown, or JSON fixtures |
| Local deployment | Docker Compose, after native execution works |
| Public demonstration | Hugging Face Spaces, subject to resource verification |

Use compatible stable dependency versions and commit lockfiles. Document the actual tested toolchain and setup commands. Do not introduce a dependency unless it serves a current tutorial objective.

## 4. Scope boundaries

### Included

- One initial embedding model: `sentence-transformers/all-MiniLM-L6-v2`.
- Python reference embeddings and Rust numerical parity tests.
- A small, synthetic manufacturing document collection with labeled retrieval queries.
- BM25 and semantic retrieval over the same corpus.
- Recall@5, Recall@10, MRR, indexing time, and query latency.
- A minimal REST API and no more than three frontend screens.
- Reproducible tutorial chapters, tests, and benchmark results.

### Excluded from the core tutorial

- Authentication, authorization, multi-tenancy, and administration.
- PostgreSQL, vector databases, distributed indexing, and message queues.
- RAG, chatbots, generative models, fine-tuning, and model training.
- PDF ingestion, OCR, complex document pipelines, and arbitrary file uploads.
- Kubernetes, microservices, enterprise deployment infrastructure, and elaborate CI/CD.
- GPU acceleration, memory profiling, and production load testing.
- Generic plugin frameworks or premature reusable-library extraction.

Additional models (BGE-small and E5-small), public benchmark datasets, hybrid search, and GPU experiments are optional follow-on work. Limit the overall tutorial to three embedding models unless the owner explicitly expands scope. Do not let optional experiments block the core tutorial.

## 5. Tutorial roadmap

> **Current status (Phase 16A).** This table is the original mission plan, not the current completed chapter sequence. Chapters 01–14 are complete; Chapters 09–14 are guided implementation studies of Phases 09–14. The independent Phase 15 audit and Phase 15B independent verification concluded; Phase 16 publication preparation and Phase 16A current-tree privacy remediation are complete. Publication remains subject to product-owner approval, including the historical private-reference decision. The original Chapter 10 “Publishing” goal was not implemented as a numbered tutorial chapter; external publication remains future. See [tutorial/README.md](tutorial/README.md), [docs/IMPLEMENTATION.md](docs/IMPLEMENTATION.md) and [docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md](docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md).

| Chapter | Topic | Completion evidence |
|---|---|---|
| 01 | Hugging Face fundamentals | Explain Hub, model cards, revisions, licenses, tokenizers, weights, and embeddings |
| 02 | Python reference | Generate reproducible reference vectors and similarity results |
| 03 | Rust and Candle | Load the pinned model and generate embeddings locally |
| 04 | Embedding correctness | Pass Python/Rust numerical parity tests |
| 05 | Semantic search | Retrieve ranked documents using cosine similarity |
| 06 | BM25 search | Retrieve ranked documents using a traditional keyword baseline |
| 07 | Axum API | Expose and test minimal retrieval endpoints |
| 08 | Next.js frontend | Display side-by-side search results |
| 09 | Evaluation | Produce reproducible accuracy and timing measurements |
| 10 | Publishing | Prepare tutorial, dataset, repository, and Space deployment instructions |

Chapters are sequential learning checkpoints, not an instruction to implement everything in one session.

## 6. Tutorial writing standard

Each chapter must include:

1. Learning objectives and prerequisites.
2. A plain-language explanation of the new concepts.
3. Incremental implementation steps with file paths and commands.
4. Relevant code excerpts and explanations of why they work.
5. Expected output, clearly distinguished from actual observed output.
6. Verification commands and interpretation of results.
7. Common pitfalls and troubleshooting guidance based on verified behavior.
8. A short recap and the next learning objective.

Keep the tutorial understandable without assuming prior ML knowledge. Avoid repeating basic Rust, REST, or React instruction unless it is necessary to explain the current concept. Use relative links and ensure code excerpts match the working implementation.

Maintain chapter-level Git checkpoints. Propose a tag such as `chapter-04` after verification; create commits or tags only when authorized. Never push or publish without explicit approval.

## 7. Model correctness and reproducibility

The Python reference is the initial numerical oracle, not a production dependency.

- Pin the exact Hugging Face model revision and record dependency versions.
- Use the same tokenizer files, model weights, truncation settings, special tokens, and maximum sequence length in both implementations.
- Follow the model-specific pooling, attention-mask handling, normalization, and query/document formatting requirements.
- Run inference in evaluation mode using comparable precision (CPU float32 initially).
- Test single inputs, mixed-length batches, padding, truncation, Unicode, and defined empty-input behavior.
- Verify dimensions, finite values, normalization, vector agreement, and pairwise similarity agreement.
- Establish and document numerical tolerances before evaluating Rust results. Investigate discrepancies rather than silently loosening tolerances.
- Record reference fixture provenance and generation commands. Never fabricate reference vectors.
- Do not add another model until the initial model passes correctness checks.

If model compatibility is uncertain, perform a minimal compatibility experiment before expanding implementation. Do not silently substitute a different model or inference framework.

## 8. Retrieval and benchmark methodology

Use a small, versioned, publicly shareable corpus. Start with approximately 50–100 short synthetic manufacturing documents and 20–30 labeled queries; adjust only when justified by learning objectives.

Include exact identifiers, ordinary keyword queries, paraphrases with low lexical overlap, ambiguous queries, and irrelevant distractor documents. Include cases where BM25 is expected to outperform semantic retrieval. Do not construct a benchmark solely to favor embeddings.

- Use the same document units, corpus revision, query set, and relevance judgments for both retrieval methods.
- Store stable document and query IDs and explicit relevant-document IDs.
- Keep development examples separate from the frozen evaluation set where practical.
- Define Recall@k as the fraction of known relevant documents retrieved in the top k.
- Define reciprocal rank as the inverse rank of the first relevant result, or zero when none is retrieved; MRR is its mean across evaluated queries.
- Document handling of ties, queries with no relevant documents, and corpora smaller than k.
- Do not present cosine similarity or BM25 scores as probabilities or directly comparable confidence values.
- Measure model loading, indexing, and query latency separately. Separate warm and cold execution where measured.
- Record hardware, OS, model revision, corpus revision, runtime settings, sample counts, and timing methodology.
- Report measured results, including failures and unfavorable comparisons. Label synthetic data limitations explicitly.
- Provide a repeatable benchmark command and machine-readable output (JSON or CSV).

A public benchmark subset may be added as a separate experiment after the core tutorial is complete, subject to licensing and scope approval.

## 9. Application architecture

Keep the backend small: model loading and embedding, corpus loading, retrieval, evaluation, and HTTP handlers. Separate these responsibilities only where doing so improves readability or testing.

Load the model and index once per process where practical. Avoid downloading or reloading the model for every request. Bound request sizes and input lengths. Keep errors explicit and avoid exposing secrets or internal filesystem details.

The frontend is a demonstration interface, not an enterprise application. Limit it to a search/comparison screen, benchmark results, and optional model information. Display source documents, ranks, raw scores, and measured timings with appropriate labels. No fabricated results in the working application.

Use only public or synthetic data in the unauthenticated demo. Do not expose arbitrary filesystem access or unrestricted uploads. Document that the demo is not intended for production or sensitive data.

## 10. Repository organization

```text
semanticbench-rs/
  AGENTS.md
  README.md
  LICENSE
  backend/
  frontend/
    semanticbench-ui/
  reference-python/
  datasets/
  docs/
  benchmarks/
  tutorial/
```

Create directories and files when their chapter needs them. Do not scaffold unused services or empty architectural layers. Add Docker configuration when the native application is verified.

Keep the README as the entry point with project purpose, prerequisites, quick start, tutorial index, benchmark methodology link, limitations, and license information.

## 11. Testing and quality

Use focused tests that demonstrate correctness rather than maximizing test counts.

- Python reference generation and validation.
- Rust numerical parity and input handling.
- Cosine similarity and retrieval ordering.
- BM25 baseline and deterministic ranking behavior.
- Metric calculations using hand-checkable fixtures.
- Minimal API integration and frontend smoke tests when those layers exist.

Run relevant formatting, linting, build, and test commands for each changed layer. Record exact commands and actual outcomes. Do not introduce an elaborate testing framework or unrelated refactoring.

## 12. Public release and licensing

The intended public deliverables are a GitHub repository, Markdown tutorial, consolidated downloadable tutorial document, Hugging Face dataset, and a Hugging Face Space.

The repository contains an MIT license; public release is subject to owner approval. Model weights, datasets, and third-party materials retain their own licenses. Verify and document redistribution requirements; prefer downloading pinned weights rather than committing them to Git.

Do not include employer or customer code, documents, credentials, private data, or proprietary manufacturing procedures. Use original synthetic examples or appropriately licensed public data.

Prepare publication instructions and verify deployment requirements before publishing. Do not claim that a Space has been deployed unless it has actually been verified. Do not publish or create external resources without explicit owner approval.

## 13. Chapter completion report

At the end of each requested chapter, report:

- What was learned and implemented.
- Files created or changed.
- Commands executed and actual verification results.
- Relevant measured results, if any.
- Limitations, unresolved issues, and decisions requiring approval.
- Suggested next chapter and checkpoint.

Stop and wait for the owner before proceeding.

## 14. Definition of done

The core project is complete when a reader can follow the tutorial from a clean checkout, generate reference embeddings, execute the initial model in Rust, verify numerical correctness, compare BM25 and semantic retrieval, reproduce benchmark results, and run the minimal Next.js demonstration.

Do not equate completion with production readiness. Do not expand the application merely because additional features are possible.

**Guiding principle: learn the technology, prove the results, teach the reader, and keep the project small.**
