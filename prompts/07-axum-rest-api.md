# SemanticBench-RS — Chapter 7: Axum REST API

## Objective

Build a lightweight REST API using Axum that exposes the existing semantic and BM25 search engines.

Demonstrate how native Rust inference and traditional information retrieval can be integrated into a long-running application without repeatedly loading the model or rebuilding document indexes.

Maintain the tutorial-first approach:

Simple Axum example → Application state → Search integration → REST endpoints → HTTP verification → Complete application.

## 1. Review the existing project

Read:

- `AGENTS.md`
- Project architecture and implementation documents.
- Chapters 1–6.
- Existing embedding implementation.
- Semantic search module.
- BM25 search module.
- Existing examples and automated tests.
- Manufacturing dataset.
- Chapter 5 and Chapter 6 experimental evidence.
- Existing research white paper.

Confirm Chapter 6 acceptance before proceeding.

Preserve the existing search algorithms, model revision, dataset and relevance labels.

## 2. Create a simple Axum example

Create:

`backend/examples/simple_api.rs`

Demonstrate:

- Creating an Axum router.
- Defining HTTP handlers.
- Returning JSON responses.
- Accepting JSON requests.
- Sharing application state.
- Starting a Tokio HTTP server.

Include a simple health endpoint and an echo endpoint.

Keep this example independent of the embedding model and search indexes.

Provide complete source code and actual curl examples in the tutorial.

Introduce only the dependencies required for the HTTP server.

Document and pin the selected dependency versions.

## 3. Define the application architecture

Create a lightweight API module using the existing backend crate.

The application should:

- Load the embedding model once at startup.
- Load the semantic index once at startup.
- Load the BM25 index once at startup.
- Validate both indexes against the source corpus.
- Retain application state in memory.
- Reuse the existing search components.
- Support concurrent HTTP requests safely.
- Avoid rebuilding indexes during normal search requests.

Keep HTTP handlers separate from search algorithms.

Use appropriate shared ownership and synchronization based on the actual thread-safety requirements of Candle and the existing implementation.

Do not assume the embedding model can be accessed concurrently without verification.

Move blocking CPU-intensive inference away from asynchronous executor threads.

Use a bounded concurrency mechanism to prevent unlimited simultaneous inference requests.

Explain the architectural decisions.

## 4. Define the REST API

Implement the following endpoints.

### GET /api/health

Return application health and readiness information.

Include:

- Application status.
- Semantic search readiness.
- BM25 search readiness.
- Model readiness.

### GET /api/info

Return:

- Application version.
- Model identifier and revision.
- Embedding dimensions.
- Dataset identity.
- Document count.
- Passage count.
- Available search methods.
- BM25 parameters.
- Index format versions.

Do not expose sensitive local filesystem paths.

### POST /api/search/semantic

Accept:

```json
{
  "query": "equipment giving incorrect readings",
  "top_k": 5
}
```

Return ranked semantic search results.

### POST /api/search/bm25

Accept the same request structure.

Return ranked BM25 search results.

BM25 requests must not invoke the embedding model.

### POST /api/search/compare

Execute both search methods against the same query.

Return separate ranked result collections and execution timings.

Do not combine scores or rankings.

This endpoint supports side-by-side comparison in Chapter 8.

### GET /api/documents

Return document identifiers, titles and available metadata.

### GET /api/documents/{id}

Return the requested source document.

Return HTTP 404 for unknown document identifiers.

## 5. Define consistent JSON contracts

Use reusable request and response structures.

Each search result should contain:

- Rank.
- Document identifier.
- Passage identifier.
- Document title.
- Passage text.
- Search score.

Search responses should contain:

- Original query.
- Search method.
- Requested top-K.
- Returned result count.
- Search results.
- Execution timing information.

For semantic search, distinguish:

- Query embedding time.
- Ranking time.
- Total search processing time.

For BM25, distinguish:

- Query processing time.
- Ranking time.
- Total search processing time.

Clearly identify the meaning of each score.

Cosine similarity and BM25 scores must not be represented as confidence percentages or directly comparable numerical scales.

## 6. Implement validation and error handling

Validate:

- Empty or whitespace-only queries.
- Maximum request size.
- Maximum query length.
- Semantic model token limits.
- Invalid top-K values.
- Malformed JSON.
- Unknown document identifiers.
- Unavailable search components.

Use consistent JSON error responses and appropriate HTTP status codes.

Do not silently truncate overlong semantic queries.

Do not expose stack traces or internal filesystem details.

Document the chosen input limits and their rationale.

## 7. Implement the complete API server

Create an executable entry point such as:

`backend/src/main.rs`

Organize supporting modules under:

`backend/src/api/`

Support configurable:

- Listening address.
- Port.
- Dataset location.
- Semantic index location.
- BM25 index location.
- Maximum concurrent semantic inference requests.

Default to localhost on port 8080.

Fail startup clearly when required model files or indexes are missing, stale or incompatible.

Provide instructions for building the indexes before starting the server.

Support graceful shutdown.

Keep configuration straightforward using environment variables or simple command-line arguments.

Do not introduce a complex configuration framework.

## 8. Document and execute API examples

Provide runnable commands for:

- Building both search indexes.
- Starting the API server.
- Checking application health.
- Retrieving application information.
- Executing semantic search.
- Executing BM25 search.
- Comparing both search methods.
- Listing documents.
- Retrieving an individual document.

Example:

```sh
curl -X POST http://localhost:8080/api/search/compare \
  -H 'Content-Type: application/json' \
  -d '{"query":"vendor sent us bad parts","top_k":5}'
```

Record actual JSON responses.

Demonstrate that repeated searches do not reload the model or indexes.

Demonstrate that the server operates offline after the required dependencies, model and indexes are available.

## 9. Automated HTTP integration tests

Create:

`backend/tests/api.rs`

Test:

- Health and readiness responses.
- Application information.
- Semantic search.
- BM25 search.
- Side-by-side comparison.
- Document listing.
- Individual document retrieval.
- Unknown document identifiers.
- Invalid JSON.
- Empty queries.
- Overlong queries.
- Invalid top-K values.
- Consistent response structures.
- Deterministic ranking.
- Concurrent search requests.
- Inference concurrency limits.
- Missing or incompatible indexes.
- Graceful error handling.

Verify that API search rankings match the existing command-line implementations for identical inputs.

Use lightweight test fixtures where practical.

Keep model-dependent integration tests separate from tests that do not require inference.

Do not silently skip required verification.

Preserve all existing tests.

## 10. Record preliminary API observations

Execute repeated HTTP searches with the server running.

Record:

- Server startup time.
- Model loading time.
- Index loading time.
- Semantic query embedding time.
- Semantic ranking time.
- BM25 query processing and ranking time.
- Total server-side request processing time.
- Observed end-to-end HTTP latency.

Compare these observations with Chapter 5 and Chapter 6 command-line execution.

Explain the benefit of keeping the model and indexes resident in memory.

Do not present these observations as controlled performance benchmarks.

Formal benchmarking remains Chapter 9.

Store actual evidence in:

`benchmarks/chapter-07-observations.json`

## 11. Write Chapter 7

Create:

`tutorial/07-axum-rest-api.md`

Include:

- Learning objectives.
- Introduction to Axum and Tokio.
- Complete standalone `simple_api.rs` example.
- Actual simple API output.
- Explanation of HTTP routing and JSON serialization.
- Application architecture diagram.
- Shared application state.
- Model and index initialization.
- Blocking inference and asynchronous request handling.
- Concurrency management.
- Complete request and response structures.
