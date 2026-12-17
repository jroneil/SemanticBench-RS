# Phase 10 — Configurable Document Directory

> **Sanitization note.** Historical private-collection references in this prompt use anonymous
> labels (`PRIVATE-Q###`, `PRIVATE-ID-###`). Private source paths, query text, section headings
> and business-specific descriptions are not published; the private collection is not
> distributed. All measured counts and conclusions are preserved.

## 1. Objective

Extend SemanticBench from a fixed synthetic manufacturing dataset into a reusable local document retrieval application capable of indexing documents from a configurable filesystem directory.

The immediate goal is to allow SemanticBench to search existing project documentation, including private development collections and other local documentation sources, without requiring application code changes.

Preserve the existing research capabilities and synthetic manufacturing dataset.

## 2. Review Existing Architecture

Before implementation:

- Review the current Rust backend, Next.js frontend and documentation.
- Identify how the synthetic dataset is loaded and indexed.
- Identify assumptions about document structure, identifiers and metadata.
- Review the semantic, BM25 and hybrid retrieval implementations.
- Establish the current test and benchmark baseline.

Reuse existing components wherever practical.

## 3. Document Source Configuration

Introduce configurable document sources through environment variables or the existing application configuration mechanism.

Support configuration equivalent to:

```dotenv
DOCUMENT_SOURCE=directory
DOCUMENT_ROOT=/path/to/project/docs
DATASET_NAME=private-docs
```

Retain the original synthetic dataset as the default research source when directory mode is not selected.

Requirements:

- Support absolute and relative directory paths.
- Document configuration precedence.
- Validate configuration during startup.
- Report missing, inaccessible or invalid directories clearly.
- Never silently fall back to the synthetic dataset when directory mode fails.
- Do not hardcode project-specific paths.

Provide an example configuration file.

## 4. Directory Document Loader

Implement a reusable directory-based document loader.

Initially support:

- Markdown (.md)
- Plain text (.txt)

Requirements:

- Recursively discover supported files.
- Ignore unsupported file types.
- Exclude hidden directories and configurable exclusion patterns.
- Handle empty and unreadable files appropriately.
- Support UTF-8 text.
- Process files in deterministic order.
- Prevent symbolic links and path traversal from escaping the configured document root.
- Never modify source documents.

Generate stable document identifiers based on normalized relative paths.

Preserve the following metadata:

- Document identifier.
- Document title.
- Filename.
- Relative source path.
- File extension.
- Content size.
- Content hash.

Avoid exposing absolute filesystem paths through public API responses.

## 5. Document Content Handling

Integrate directory documents into the existing retrieval pipeline.

For this phase:

- Reuse the existing passage representation.
- Ensure long documents are not silently truncated by the embedding model.
- Implement minimal deterministic segmentation where necessary to respect model input limits.
- Preserve source-document relationships for all generated passages.

Defer advanced heading-aware chunking, overlapping passages and chunking experiments to Phase 11.

## 6. Retrieval Integration

Ensure directory-loaded documents work with all existing retrieval methods:

- Semantic search using all-MiniLM-L6-v2.
- BM25 keyword search.
- Hybrid retrieval using Reciprocal Rank Fusion and identifier constraints.

Do not change the established ranking algorithms unless required to correct a demonstrated integration defect.

Preserve the existing synthetic dataset benchmarks.

Do not mix indexes or results from different document sources.

## 7. Next.js Interface

Update the frontend to display information about the active document collection.

Include:

- Collection name.
- Document source type.
- Number of indexed documents.
- Number of indexed passages.
- Supported file types.
- Index readiness.
- Active embedding model.
- Index build duration, if available.

Update search results to display:

- Document title.
- Relative source path.
- Retrieved passage.
- Retrieval method and score.
- Link to the complete source document.

Update the document browser to support directory-loaded documents.

Ensure the application renders Markdown safely without executing embedded scripts or unsafe HTML.

Maintain the existing visual design.

Do not introduce arbitrary filesystem browsing or directory selection through the browser in this phase.

## 8. Index Lifecycle

For Phase 10, a complete index rebuild at backend startup is acceptable.

Requirements:

- Report document discovery and indexing progress.
- Report indexing duration.
- Do not advertise readiness until the active indexes are available.
- Handle empty document collections explicitly.
- Prevent stale indexes from being associated with a different document source.

Defer persistent index management, incremental indexing and filesystem monitoring to a later phase.

## 9. Automated Testing

Create a temporary test directory containing representative documents.

Cover:

- Recursive directory discovery.
- Nested Markdown files.
- Plain-text files.
- Duplicate filenames in different directories.
- Stable document identifiers.
- Unsupported file types.
- Empty documents.
- Missing directories.
- Unreadable files.
- Invalid UTF-8.
- Long documents.
- Symbolic links escaping the document root.
- Source-document retrieval.
- Semantic search.
- BM25 search.
- Hybrid search.
- Isolation between document collections.

Verify that existing synthetic dataset tests continue to pass.

## 10. Real-World Documentation Acceptance

If an existing project documentation directory is available, perform a read-only acceptance test against it.

Prefer private development collection documentation if accessible.

Example queries:

- PRIVATE-Q001
- PRIVATE-Q002
- PRIVATE-Q003
- PRIVATE-Q004
- PRIVATE-Q005
- PRIVATE-Q006

Inspect actual source documents to determine whether the returned passages are relevant.

Do not invent benchmark ground truth or claim successful real-world acceptance if the documentation directory is unavailable.

Do not copy proprietary project documentation into the SemanticBench repository or publish it to Hugging Face.

## 11. Documentation

Create:

`docs/10-configurable-document-directory.md`

Update the README and architecture documentation.

Provide complete, executable instructions for:

1. Configuring the original synthetic dataset.
2. Configuring a local document directory.
3. Starting the Rust backend.
4. Configuring the Next.js `.env.local` file.
5. Starting the frontend.
6. Verifying index readiness.
7. Searching local documentation.
8. Opening complete source documents.
9. Running automated tests.
10. Troubleshooting configuration and indexing failures.

Include actual commands verified against the repository.

Document configuration variables, defaults and supported file types.

## 12. Scope Restrictions

Do not introduce:

- Generative AI or chatbot functionality.
- External inference services.
- Vector database infrastructure.
- Model fine-tuning.
- PDF or Word document parsing.
- Advanced document chunking.
- Incremental indexing.
- Filesystem monitoring.
- Multiple simultaneously active collections.
- Direct integration into private development collection.

Keep SemanticBench independent, reusable and CPU-compatible.

## 13. Acceptance Criteria

Phase 10 is complete when:

- The original synthetic dataset remains functional.
- A configurable directory can be indexed without code changes.
- Markdown and plain-text documents are discovered recursively.
- All three retrieval strategies work with directory documents.
- Search results identify their original source documents.
- Complete source documents can be viewed through the frontend.
- Filesystem boundaries are enforced.
- Configuration failures are reported accurately.
- Existing tests and benchmarks remain functional.
- Startup and testing documentation is complete and reproducible.

## 14. Closeout

Run relevant Rust and frontend tests, formatting, linting and existing benchmarks.

Report:

- Starting and ending Git revisions.
- Files created and modified.
- Architectural decisions.
- Configuration changes.
- Test results.
- Existing benchmark regressions, if any.
- Document and passage counts.
- Index build duration.
- Search latency.
- Real-world acceptance findings, if performed.
- Remaining limitations.
- Recommended Phase 11 implementation scope.

Commit the completed implementation and documentation.
## Default Demonstration Mode

The existing synthetic manufacturing dataset must remain the default document collection.

When the application is cloned and started without additional configuration, it must:

- Automatically load the existing 48 synthetic manufacturing documents.
- Support semantic, BM25 and hybrid retrieval.
- Preserve all existing demonstration queries.
- Preserve the document browser and source-document navigation.
- Preserve existing benchmark functionality.
- Require no external document directory.
- Clearly identify the active collection as the demonstration dataset.

Default configuration:

```dotenv
DOCUMENT_SOURCE=synthetic
```

Optional custom document collection:

```dotenv
DOCUMENT_SOURCE=directory
DOCUMENT_ROOT=/path/to/project/docs
DATASET_NAME=private-docs
```

When directory mode is selected:

- Load only documents from the configured directory.
- Display the active collection name.
- Hide manufacturing demonstration queries that are specific to the synthetic dataset.
- Report invalid directory configuration explicitly.
- Never silently fall back to the demonstration dataset.

Returning to demonstration mode must require only a configuration change and backend restart.

Update the README to document both startup modes, with demonstration mode presented first.

Include automated acceptance tests verifying that the application starts successfully in demonstration mode without any additional environment variables.
