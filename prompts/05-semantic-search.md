# SemanticBench-RS — Chapter 5: Local Semantic Document Search

## Objective

Build a working semantic document search engine using the existing native Rust Candle embedding implementation.

Demonstrate how documents can be searched by meaning rather than exact keyword matches, entirely locally, without a generative LLM, external inference API or paid AI service.

Maintain the tutorial-first approach. Start with a minimal example, followed by a reusable implementation and realistic document search demonstration.

## 1. Review the existing project

Read:

- `AGENTS.md`
- Project architecture, implementation and benchmark methodology documents.
- Chapters 1–4.
- `backend/src/lib.rs`
- Existing Rust examples and tests.
- Python and Rust reference fixtures.
- Chapter 4 numerical parity reports.

Confirm Chapter 4 acceptance before proceeding.

Preserve the verified embedding implementation, model revision and dependency versions.

## 2. Create a simple semantic search example

Create:

`backend/examples/simple_search.rs`

Use approximately five short manufacturing-related documents defined directly in the example.

Demonstrate:

1. Loading the existing `Embedder`.
2. Generating an embedding for each document.
3. Generating an embedding for a search query.
4. Calculating cosine similarity.
5. Sorting documents by similarity.
6. Returning the highest-ranked results.

Include an example query such as:

"What should I do when a measuring device is giving incorrect readings?"

Include relevant documents using different terminology, such as:

- Out-of-Tolerance Instrument Disposition
- Calibration Failure Procedure
- Equipment Preventive Maintenance
- Purchase Order Approval
- Employee Training Requirements

Print the query, ranked document titles, similarity scores and document text.

Keep this example self-contained and easy to understand. Reuse the existing `Embedder`, but make the search and ranking operations explicit.

## 3. Explain the semantic search pipeline

Document the distinction between indexing and searching.

Indexing:

- Read document content.
- Divide longer documents into passages.
- Generate passage embeddings.
- Associate embeddings with document identifiers and metadata.
- Retain the embeddings for subsequent searches.

Searching:

- Accept a natural-language query.
- Generate the query embedding.
- Compare it with indexed passage embeddings.
- Rank results by cosine similarity.
- Return relevant passages and document references.

Explain why document embeddings should not be regenerated for every query.

Explain that semantic search retrieves existing content rather than generating answers.

## 4. Create a synthetic manufacturing document corpus

Create a versioned dataset under `datasets/manufacturing/`.

Use approximately 40–60 synthetic documents covering:

- Equipment maintenance.
- Calibration.
- Quality inspections.
- Nonconformance.
- Corrective actions.
- Material receiving.
- Inventory management.
- Manufacturing work instructions.
- Supplier quality.
- Personnel qualifications.
- Safety procedures.
- Document control.

Include realistic document identifiers, specification references, equipment identifiers and part numbers.

Include both semantically related documents and unrelated distractors.

Include documents where exact identifier matching may be more effective than semantic similarity. Do not design the dataset to guarantee that semantic search wins.

Clearly identify all documents as synthetic educational material.

Use a simple JSON or Markdown-based format consistent with the existing project architecture.

Document the dataset schema.

## 5. Implement document chunking

MiniLM supports a maximum sequence length of 256 tokens, including special tokens.

Implement a small tokenizer-aware document chunking mechanism.

Requirements:

- Respect the model's actual token limit.
- Preserve document and passage identifiers.
- Preserve passage ordering.
- Prefer meaningful paragraph or sentence boundaries.
- Support configurable chunk size and overlap.
- Avoid silently truncating long document content.
- Handle empty documents and Unicode correctly.
- Ensure every indexed passage fits within the model's input limit.

Reuse the existing tokenizer configuration rather than introducing incompatible tokenization rules.

Explain why document chunking is necessary and how chunk size can affect retrieval quality.

Keep the implementation straightforward.

## 6. Implement a reusable semantic search component

Create an appropriately organized module under `backend/src/`.

Support:

- Loading documents from the synthetic corpus.
- Validating document identifiers and content.
- Creating document passages.
- Generating passage embeddings in batches.
- Building an in-memory semantic index.
- Searching using natural-language queries.
- Configurable top-K results.
- Deterministic ordering for tied scores.
- Returning document metadata, passage text and similarity scores.

Load the model once and reuse it.

Use normalized embeddings and dot products for cosine similarity.

Do not introduce a vector database or approximate nearest-neighbor index. Exact linear scanning is sufficient for this educational dataset.

## 7. Persist the semantic index locally

Implement a simple local index file so documents do not need to be embedded every time the program starts.

Store:

- Index format version.
- Dataset identity and content fingerprint.
- Model identifier and revision.
- Embedding dimensions.
- Chunking configuration.
- Document identifiers.
- Passage identifiers and text.
- Normalized embedding vectors.

Validate index compatibility when loading.

Reject incompatible, malformed or stale indexes with clear errors.

Provide explicit index creation and rebuild operations.

Use a simple serialization format. Do not introduce a database.

Keep generated indexes separate from source documents and avoid committing unnecessarily large generated files.

## 8. Create a complete runnable search example

Create:

`backend/examples/semantic_search.rs`

Use the reusable semantic search implementation.

Support commands or arguments for:

- Building the index.
- Loading an existing index.
- Executing a search query.
- Selecting the number of results.

Provide straightforward commands comparable to:

```sh
cargo run --release --manifest-path backend/Cargo.toml --example semantic_search -- build
```

```sh
cargo run --release --manifest-path backend/Cargo.toml --example semantic_search -- search "equipment giving incorrect readings" --top-k 5
```

Adapt the exact command syntax to the implementation and document it accurately.

Print:

- Number of indexed documents.
- Number of indexed passages.
- Embedding dimensions.
- Index size.
- Search query.
- Ranked results.
- Document identifiers and titles.
- Passage text.
- Cosine similarity scores.

Demonstrate that a previously built index can be searched offline without regenerating document embeddings.

## 9. Create a preliminary query dataset

Create approximately 20–30 labeled search queries covering:

- Semantic paraphrases.
- Exact terminology.
- Document identifiers.
- Part numbers.
- Equipment identifiers.
- Ambiguous queries.
- Unrelated queries.

Identify relevant document IDs independently of the search results.

Preserve this query dataset for the BM25 comparison in Chapter 6 and formal evaluation in Chapter 9.

Do not modify relevance labels simply because the current implementation returns unexpected results.

Record retrieval failures and limitations.

## 10. Automated tests

Add focused tests covering:

- Document loading and validation.
- Duplicate document identifiers.
- Empty documents.
- Unicode content.
- Chunking boundaries and overlap.
- Long-document coverage without silent truncation.
- Embedding dimensions and normalization.
- Cosine similarity calculations.
- Deterministic ranking.
- Top-K behavior.
- Empty queries.
- Empty indexes.
- Index serialization and reload.
- Incompatible model revisions.
- Malformed index files.
- Changed source documents and stale indexes.
- Consistent search results before and after index reload.
- Offline search execution.

Include deterministic ranking tests using known synthetic vectors independently of the actual model.

Keep model-dependent integration tests separate from lightweight unit tests where practical.

Do not silently skip required verification.

## 11. Record actual search results

Execute representative searches against the synthetic corpus.

Include examples demonstrating:

- Successful semantic paraphrase retrieval.
- Successful exact terminology retrieval.
- Exact identifier searches that semantic retrieval handles poorly, if observed.
- Ambiguous or unrelated searches.

Do not interpret cosine similarity as a probability or guarantee of relevance.

Record actual indexing time, index size and query execution time as preliminary observations.

Use optimized Rust release builds for timing.

Separate model loading, index creation, query embedding and ranking time where practical.

Formal performance benchmarking and retrieval quality comparisons remain Chapter 9.

## 12. Write Chapter 5

Create:

`tutorial/05-semantic-document-search.md`

Include:

- Learning objectives.
- What semantic search is.
- How semantic search differs from keyword search.
- Why no generative LLM is required.
- Complete minimal `simple_search.rs` example.
- Actual minimal example output.
- Document corpus organization.
- Document chunking explanation.
- Reusable search implementation walkthrough.
- Index persistence and compatibility.
- Complete runnable semantic search example.
- Actual indexing and search results.
- Offline execution instructions.
- Automated verification.
- Limitations and unsuccessful searches.
- Potential real-world applications.
- Preview of Chapter 6.

Include diagrams showing the indexing and search pipelines.

Preserve the teaching progression:

Simple example → Understand the mechanics → Reusable implementation → Realistic document search → Verification.

The reader must be able to reproduce the implementation without AI coding assistance.

## 13. Verification and completion

Execute:

- Existing Rust behavioral tests.
- Existing numerical parity regression tests.
- New semantic search tests.
- Minimal search example.
- Complete indexing and search example.
- Index persistence and reload verification.
- Offline indexing and searching.
- Cargo formatting checks.
- Clippy with warnings treated as errors.

Update the README, tutorial index and applicable implementation status documents.

Commit the implementation, synthetic dataset, tutorial and verified evidence.

Create the Chapter 5 milestone tag following the existing convention.

Report:

- Files created and modified.
- Number of documents and passages.
- Index size.
- Actual representative search results.
- Preliminary execution times.
- Test results.
- Known limitations.
- Git revision.

## Constraints

- Preserve Chapters 1–4 and their examples.
- Preserve the verified inference engine.
- CPU-only native Rust inference.
- No generative LLM.
- No Ollama.
- No Python subprocesses.
- No remote inference APIs.
- No vector database.
- No PostgreSQL.
- No web server.
- No frontend changes.
- No PDF or Word document extraction yet.
- No BM25 implementation yet.
- No hybrid search yet.
- No unnecessary architectural abstractions.
- Do not begin Chapter 6.

Stop after completing Chapter 5. Do not push without explicit approval.