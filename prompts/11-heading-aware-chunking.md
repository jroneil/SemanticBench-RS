# Phase 11 — Heading-Aware Document Chunking and Retrieval Evaluation

> **Sanitization note.** Historical private-collection references in this prompt use anonymous
> labels (`PRIVATE-Q###`, `PRIVATE-SOURCE-###`, `PRIVATE-ID-###`). Private source paths,
> query text, section headings and business-specific descriptions are not published; the
> private collection is not distributed. All measured counts and conclusions are preserved.

## 1. Objective

Improve SemanticBench's ability to retrieve meaningful passages from real-world documentation by introducing structure-aware document chunking and evaluating different chunk sizes and overlap strategies.

Determine through reproducible experiments whether heading-aware chunking improves retrieval quality compared with the existing fixed-token approach.

Keep the implementation small, reusable, deterministic and CPU-compatible.

## 2. Establish the Phase 10 Baseline

Review the existing implementation, architecture, tests and documentation.

Starting reference revision:

`298077225cd0521357c43a51715dc601c09d16d4`

Phase 10 reported baseline:

- Synthetic dataset: 48 documents and 48 passages.
- private development collection directory: 1,126 documents and 16,612 passages.
- Directory chunking: 128 tokens, zero overlap.
- Synthetic chunking: 128 tokens, 16-token overlap.
- Directory index build: approximately 11.4 minutes.
- Semantic search: 70.8–92.6 ms.
- BM25 search: 0.84–1.26 ms.
- Hybrid search: 78.0–100.2 ms.
- Relevant hybrid top-five results for all six real-world acceptance queries.

Treat these measurements as historical observations, not guaranteed performance targets.

Verify the current repository state before making changes.

## 3. Preserve Default Demonstration Mode

The existing synthetic manufacturing dataset must remain the default application mode.

Preserve:

- Existing 48 documents and 48 passages.
- Existing synthetic chunking configuration.
- Existing demonstration queries.
- Existing semantic, BM25 and hybrid retrieval behavior.
- Existing benchmark rankings and identifier outcomes.
- Existing frontend demonstration functionality.

Do not apply experimental directory chunking changes to the synthetic dataset.

## 4. Implement Heading-Aware Markdown Chunking

Introduce an independent heading-aware chunking strategy for directory documents.

Recognize Markdown document structure, including:

- Document titles.
- Heading levels and nested sections.
- Paragraphs.
- Ordered and unordered lists.
- Tables.
- Fenced code blocks.

Where practical, preserve meaningful sections rather than splitting documents at arbitrary token boundaries.

Requirements:

- Preserve the original document content.
- Maintain deterministic passage ordering.
- Respect the embedding model's actual token limits.
- Split oversized sections safely.
- Never silently truncate content.
- Avoid generating empty or meaningless passages.
- Preserve the Phase 10 fixes for token-boundary handling and searchless BM25 passages.
- Provide deterministic fallback behavior for plain-text documents.

Do not implement a full custom Markdown parser if an appropriate lightweight library can be reused.

## 5. Preserve Passage Metadata

Extend passage metadata where necessary to include:

- Stable document identifier.
- Passage identifier.
- Relative source path.
- Document title.
- Section heading.
- Parent heading hierarchy.
- Passage sequence.
- Source line range or equivalent source location.
- Token count.
- Chunking strategy.

Ensure search results can identify the section from which a passage originated.

Do not expose absolute filesystem paths.

## 6. Configurable Chunking Strategies

Support configuration equivalent to:

```dotenv
DOCUMENT_CHUNK_STRATEGY=heading
DOCUMENT_CHUNK_TOKENS=128
DOCUMENT_CHUNK_OVERLAP=16
```

Support two directory chunking strategies:

- Fixed-token chunking.
- Heading-aware chunking.

Preserve fixed-token chunking as the Phase 10 comparison baseline.

Validate configuration values, including:

- Supported strategy names.
- Positive chunk sizes.
- Overlap smaller than chunk size.
- Compatibility with the embedding model's input limits.

Use the existing configuration conventions where possible.

Do not change the default directory strategy until evaluation results justify the change.

## 7. Establish a Small Labeled Evaluation Dataset

Create a shareable synthetic documentation collection representing realistic enterprise documentation.

Include:

- Operational procedures.
- Nested Markdown sections.
- Inspection instructions.
- Authorization requirements.
- Troubleshooting guides.
- Configuration examples.
- Tables and lists.
- Exact identifiers.
- Similar but unrelated sections.
- Long documents requiring multiple passages.

Create approximately 20–30 evaluation queries with manually reviewed relevance judgments.

Cover:

- Conceptual questions.
- Exact identifier searches.
- Mixed identifier and natural-language queries.
- Procedure-related questions.
- Questions requiring section-level context.
- Nonexistent identifiers.
- Unrelated questions.

Define relevance judgments before evaluating the experimental strategies.

Do not copy proprietary private development collection documentation into the public repository.

## 8. Conduct Controlled Chunking Experiments

Evaluate a bounded set of configurations:

| Strategy | Target tokens | Overlap |
|---|---:|---:|
| Fixed-token baseline | 128 | 0 |
| Fixed-token | 128 | 16 |
| Heading-aware | 128 | 0 |
| Heading-aware | 128 | 16 |
| Heading-aware | 256 | 32 |

Verify that each configuration fits the model's actual input limits, including special tokens and any heading context added to the embedding input.

Adjust unsupported configurations and document the reason.

Use the same embedding model, documents, relevance judgments and retrieval algorithms across experiments.

Do not introduce another embedding model during this phase.

## 9. Measure Retrieval Quality and Performance

Evaluate semantic, BM25 and hybrid retrieval for each configuration.

Measure:

- Recall@1, Recall@3 and Recall@5.
- Mean Reciprocal Rank.
- Exact identifier accuracy.
- False-positive identifier matches.
- Duplicate source documents within the top five.
- Passage count.
- Average passage size.
- Index build duration.
- Index memory or storage footprint where measurable.
- Warm query latency.

Report document-level and passage-level relevance separately where suitable judgments exist.

Use repeated latency measurements rather than relying exclusively on single executions.

Explain any trade-offs between retrieval quality, passage duplication, indexing cost and search latency.

Do not assume that larger passages or overlapping passages automatically improve retrieval.

## 10. Frontend Improvements

Make minimal changes to the existing Next.js interface.

Display available passage context:

- Document title.
- Relative source path.
- Section heading.
- Parent section hierarchy.
- Source location.
- Active chunking strategy.

Preserve the existing document browser, Markdown rendering safeguards and retrieval comparison interface.

Do not introduce a browser-based chunking configuration editor.

## 11. Real-World private development collection Acceptance

If the existing private development collection documentation directory remains accessible, perform a read-only comparison using the Phase 10 acceptance queries:

- PRIVATE-Q001
- PRIVATE-Q002
- PRIVATE-Q003
- PRIVATE-Q004
- PRIVATE-Q005
- PRIVATE-Q006

Also repeat:

- PRIVATE-ID-001 exact identifier search.
- CAL-002 collection-isolation negative test.

Compare the Phase 10 baseline with the best-performing Phase 11 candidate.

Inspect whether the retrieved passages contain more useful procedural context.

Record improvements, regressions and unchanged results.

Avoid rebuilding the entire private development collection for every experimental configuration. Use the small labeled dataset for configuration selection and limit full-directory acceptance to the selected candidate and any necessary baseline verification.

Treat this as qualitative real-world acceptance. Formal private development collection benchmarking remains Phase 13.

## 12. Automated Testing

Add tests covering:

- Nested Markdown headings.
- Heading hierarchy preservation.
- Oversized sections.
- Long paragraphs.
- Lists and tables.
- Fenced code blocks.
- Plain-text fallback.
- Token-limit enforcement.
- Deterministic overlap.
- Stable passage identifiers.
- Source location accuracy.
- Empty sections.
- Unicode content.
- Exact identifier preservation.
- Invalid chunking configuration.
- Semantic and BM25 passage alignment.
- Hybrid retrieval compatibility.
- Synthetic dataset regression.
- Directory collection isolation.

Verify that overlap does not create artificial duplicate document matches or misleading identifier results.

Preserve all existing Phase 10 tests.

## 13. Documentation

Create:

`docs/11-heading-aware-chunking.md`

Update relevant architecture, implementation, benchmark methodology and startup documentation.

Explain in plain English:

- What document chunking is.
- Why documents are divided into passages.
- Why arbitrary token boundaries can reduce retrieval quality.
- How heading-aware chunking preserves context.
- What overlapping passages accomplish.
- Why excessive overlap can introduce duplication.
- How chunking affects indexing time and retrieval accuracy.

Include complete, verified commands for:

1. Starting default demonstration mode.
2. Configuring directory mode.
3. Selecting a chunking strategy.
4. Configuring chunk size and overlap.
5. Running automated tests.
6. Executing the chunking evaluation.
7. Reproducing the real-world acceptance comparison.

Include actual benchmark results and a recommendation supported by the evidence.

## 14. Scope Restrictions

Do not introduce:

- Persistent directory indexes.
- Incremental indexing.
- Filesystem monitoring.
- Multiple active document collections.
- PDF or Word parsing.
- Model fine-tuning.
- Additional embedding models.
- Generative AI.
- Chatbot functionality.
- Vector database infrastructure.
- Direct private development collection integration.

Persistent indexing and startup optimization belong to Phase 12.

Maintain the existing Phase 15 project finish line.

## 15. Acceptance Criteria

Phase 11 is complete when:

- Default demonstration mode remains unchanged.
- Fixed-token and heading-aware directory chunking are supported.
- Chunk sizes and overlap are configurable and validated.
- Document structure and source metadata are preserved.
- Model token limits are enforced without silent truncation.
- All three retrieval methods remain operational.
- A small labeled evaluation dataset is available.
- Chunking configurations have been compared using reproducible benchmarks.
- The recommended configuration is supported by measured results.
- Existing tests and synthetic benchmarks show no unexplained regressions.
- Documentation contains complete startup and testing instructions.

A finding that heading-aware chunking does not improve retrieval is an acceptable research outcome if supported by the evidence.

## 16. Closeout

Run relevant Rust and frontend tests, formatting, Clippy, linting, type checking and production builds.

Report:

- Starting and ending Git revisions.
- Files created and modified.
- Architectural decisions.
- Test results.
- Benchmark comparison table.
- Passage counts by configuration.
- Index build durations.
- Retrieval quality measurements.
- Search latency measurements.
- Real-world acceptance findings.
- Observed improvements and regressions.
- Recommended default directory chunking configuration.
- Remaining limitations.
- Recommended Phase 12 scope.

Commit the completed implementation and documentation.

Do not push without explicit authorization.
