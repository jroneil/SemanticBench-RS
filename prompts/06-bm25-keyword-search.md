# SemanticBench-RS — Chapter 6: BM25 Keyword Search

## Objective

Implement a native Rust BM25 keyword search engine and compare its retrieval behavior with the existing semantic search implementation.

Demonstrate the strengths and weaknesses of traditional information retrieval without requiring a pretrained model, neural network, GPU or external AI service.

Maintain the tutorial-first approach:

Simple example → Mathematical explanation → Reusable implementation → Persistent index → Comparative experiments → Verification.

## 1. Review the existing project

Read:

- `AGENTS.md`
- Project architecture and implementation documents.
- Chapters 1–5.
- Existing semantic search implementation.
- Manufacturing document corpus.
- Existing labeled query dataset.
- Chapter 5 experimental observations.
- `docs/semantic-search-paraphrase-sensitivity.md`

Preserve the existing semantic search implementation, numerical parity tests and original evaluation labels.

The Chapter 5 white paper documents sensitivity to query phrasing. Use these findings to motivate comparative experiments, not to predetermine their results.

## 2. Explain BM25

Introduce traditional information retrieval concepts:

- Tokenization.
- Term frequency.
- Document frequency.
- Inverse document frequency.
- Document length normalization.
- Term frequency saturation.
- Inverted indexes.

Explain the BM25 scoring formula and its individual components in accessible language.

Use conventional initial parameters:

- k1 = 1.2
- b = 0.75

Explain how these parameters affect ranking.

Include a small worked mathematical example that a reader can calculate manually.

Explain why BM25 requires no pretrained model or neural inference.

## 3. Create a simple standalone example

Create:

`backend/examples/simple_bm25.rs`

Use the same five manufacturing documents from `simple_search.rs`.

Implement the essential BM25 calculations directly in the example.

Demonstrate:

- Tokenizing documents.
- Calculating document frequencies.
- Calculating average document length.
- Calculating inverse document frequency.
- Scoring documents against a query.
- Sorting results.

Keep the example self-contained and readable.

Do not hide the mathematics behind a search library.

Execute the example and record actual output.

## 4. Implement a reusable BM25 search engine

Create:

`backend/src/bm25.rs`

Implement:

- Document tokenization.
- Case normalization.
- Document and passage identifiers.
- Term frequencies.
- Document frequencies.
- Inverted index construction.
- Average document length.
- Configurable BM25 parameters.
- Query scoring.
- Deterministic ranking.
- Configurable top-K results.

Use a documented, nonnegative BM25 inverse document frequency formulation.

Reuse the existing document corpus and passage representation where appropriate.

Keep BM25 independent of the Candle embedding engine.

BM25 search must not load the MiniLM model or require cached Hugging Face model files.

Do not introduce an external full-text search engine or database.

## 5. Handle manufacturing terminology and identifiers

Pay particular attention to:

- Hyphenated part numbers.
- Specification identifiers.
- Document identifiers.
- Equipment identifiers.
- Numeric values.
- Case differences.
- Punctuation.
- Unicode.

Examples include:

- `SPEC-482`
- `PX-482`
- `T-118`
- `CAL-002`

Document the tokenization policy explicitly.

Avoid destructive normalization that prevents exact identifier retrieval.

Do not introduce domain-specific synonym expansion, stemming or stop-word removal unless already required by the project architecture.

These can be investigated as separate experiments later.

## 6. Implement persistent BM25 indexing

Create a locally persisted BM25 index.

Include:

- Index format version.
- Dataset identity.
- Source content fingerprint.
- Tokenization configuration.
- BM25 parameters.
- Document and passage metadata.
- Term frequencies.
- Document frequencies.
- Inverted index.
- Document lengths.
- Average document length.

Validate index compatibility when loading.

Reject malformed, incompatible or stale indexes.

Support explicit build and rebuild operations.

Keep generated indexes outside version control.

## 7. Create a complete runnable example

Create:

`backend/examples/bm25_search.rs`

Support commands equivalent to:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --example bm25_search -- build
```

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --example bm25_search -- search "SPEC-482" --top-k 5
```

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --example bm25_search -- rebuild
```

Support the same basic command conventions as the semantic search example.

Print:

- Indexed document count.
- Indexed passage count.
- Vocabulary size.
- Index size.
- BM25 parameters.
- Query.
- Ranked results.
- Document identifiers and titles.
- Passage text.
- BM25 scores.
- Indexing and search execution times.

Verify that BM25 works offline without loading any embedding model.

## 8. Reproduce the Chapter 5 experiments

Run both semantic search and BM25 against identical indexed content using these queries:

- `equipment giving incorrect readings`
- `how to handle defective incoming material`
- `vendor sent us bad parts`
- `calibration failure`
- `SPEC-482`
- `PX-482`
- `T-118`
- `CAL-002`
- `how to cook pasta`

Record the top five results from each search engine.

Preserve the original Chapter 5 results as historical evidence.

Investigate:

- Whether BM25 improves exact identifier retrieval.
- Whether semantic search improves paraphrase retrieval.
- Whether either method retrieves Supplier Material Rejection for the informal vendor query.
- Whether either method returns misleading results for unrelated queries.
- How sensitive both methods are to query wording.

Do not assume that BM25 will solve the paraphrase sensitivity observed in Chapter 5.

Do not directly compare raw BM25 scores with cosine similarity scores. They have different meanings and scales.

Compare document rankings and independently established relevance instead.

## 9. Preserve experimental integrity

Use the same manufacturing corpus for both search engines.

Ensure both engines search equivalent document or passage content.

Do not selectively add titles, metadata or synonyms to only one search engine without explicitly identifying the experiment as a different configuration.

Do not modify documents or relevance labels to improve observed results.

If the Chapter 5 exploratory queries are not already present in the evaluation dataset, preserve them in a separate exploratory query file with independently reviewed relevance labels.

Formal retrieval metrics remain Chapter 9.

## 10. Automated verification

Add:

`backend/tests/bm25.rs`

Test:

- Tokenization.
- Case normalization.
- Hyphenated identifiers.
- Unicode.
- Term frequency calculations.
- Document frequency calculations.
- Average document length.
- Inverse document frequency.
- BM25 scoring against manually calculated expected values.
- Term frequency saturation.
- Document length normalization.
- Deterministic ranking.
- Top-K selection.
- Empty queries.
- Empty indexes.
- Unknown search terms.
- Invalid BM25 parameters.
- Index persistence.
- Index reload.
- Stale index detection.
- Malformed index rejection.
- Offline execution without a model cache.

Include negative tests demonstrating that incorrect scoring or incompatible indexes are detected.

Preserve all existing embedding, parity and semantic search tests.

## 11. Record experimental evidence

Create:

`benchmarks/chapter-06-observations.json`

Include:

- Dataset identity and fingerprint.
- Execution environment.
- BM25 parameters.
- Tokenization policy.
- Index size.
- Vocabulary size.
- Indexing time.
- Query execution time.
- Representative semantic and BM25 rankings.
- Observed strengths and weaknesses.
- Experimental limitations.

Use actual measured results.

Distinguish cold-start execution from search execution with an already loaded index.

Do not present preliminary observations as controlled performance benchmarks.

## 12. Write Chapter 6

Create:

`tutorial/06-bm25-keyword-search.md`

Include:

- Learning objectives.
- Introduction to traditional information retrieval.
- BM25 mathematical explanation.
- Manually worked scoring example.
- Complete standalone `simple_bm25.rs` example.
- Actual example output.
- Detailed reusable BM25 implementation walkthrough.
- Inverted index explanation and diagrams.
- Manufacturing identifier tokenization.
- Persistent index format.
- Complete runnable `bm25_search.rs` example.
- Comparative search results.
- Actual timing observations.
- Automated tests and their purpose.
- Offline execution instructions.
- Limitations.
- Preview of Chapter 7.

Include relevant implementation code throughout the tutorial.

Do not merely link to the reusable library. Explain how it works sufficiently for a developer to reproduce it independently without AI coding assistance.

## 13. Verification and completion

Execute:

- Existing embedding tests.
- Existing numerical parity tests.
- Existing semantic search tests.
- New BM25 tests.
- Simple BM25 example.
- Complete BM25 indexing and search example.
- Index persistence and reload verification.
- Comparative search experiments.
- Offline BM25 execution without access to model files.
- Cargo formatting checks.
- Clippy with warnings treated as errors.

Update the README, tutorial index and implementation status documents.

Commit the implementation, tutorial and verified experimental evidence.

Create the Chapter 6 milestone tag following the existing convention.

Report:

- Files created and modified.
- BM25 vocabulary size.
- Indexed document and passage counts.
- Index size.
- Representative comparative search results.
- Preliminary performance observations.
- Test results.
- Known limitations.
- Git revision.

## Constraints

- Preserve Chapters 1–5.
- Preserve existing semantic search behavior.
- Preserve the Chapter 5 white paper.
- Preserve the original dataset and relevance labels.
- No generative LLM.
- No external search service.
- No Elasticsearch or OpenSearch.
- No external BM25 implementation library.
- No database.
- No frontend changes.
- No web server.
- No hybrid search implementation yet.
- No premature performance optimization.
- No unnecessary architectural abstractions.
- Do not begin Chapter 7.

Stop after completing Chapter 6.

Do not push without explicit approval.