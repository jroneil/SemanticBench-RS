# SemanticBench-RS — Phase 12: Persistent Directory Indexes and Performance Optimization

> **Sanitization note.** Historical private-collection references in this prompt use anonymous
> labels (`PRIVATE-Q###`, `PRIVATE-SOURCE-###`, `PRIVATE-ID-###`). Private source paths,
> query text, section headings and business-specific descriptions are not published; the
> private collection is not distributed. All measured counts and conclusions are preserved.

## Objective

Implement persistent directory indexes, reliable index validation, improved indexing performance and observable application startup.

Preserve the retrieval improvements achieved in Phase 11 while making SemanticBench-RS practical for larger technical document collections.

The primary research question is:

How can a local information retrieval system avoid unnecessary computational work while preserving retrieval correctness, reproducibility and source provenance?

Maintain the project's three complementary learning paths:

- Traditional implementation tutorials.
- AI-assisted development through preserved prompts.
- Experimental research through reproducible benchmarks and technical white papers.

## 1. Review the existing implementation

Read:

- AGENTS.md
- README.md
- Existing architecture documentation.
- Phase 9 benchmark implementation.
- docs/10-configurable-document-directory.md
- docs/11-heading-aware-chunking.md
- benchmarks/chapter-11-chunking.json
- Existing semantic and BM25 index persistence implementations.
- Directory document source implementation.
- Heading-aware chunking implementation.
- Existing frontend startup and application information components.
- Existing white papers.
- docs/RUN-AND-TEST.md

Confirm the current repository state and Phase 11 acceptance results.

Preserve the Phase 11 benchmark artifacts as historical evidence.

Do not overwrite historical measurements.

## 2. Establish the performance baseline

Before changing the implementation, measure the current directory indexing process.

Separate the following operations:

- Directory traversal.
- File reading.
- Document normalization.
- Heading detection.
- Tokenization.
- Passage generation.
- Embedding generation.
- Semantic index construction.
- BM25 index construction.
- Total application startup.

Record:

- Document count.
- Source byte count.
- Passage count.
- Token count where available.
- Elapsed time for each operation.
- Peak process memory where measurable.
- Hardware and software configuration.

Use the public fictional chunking dataset for reproducible measurements.

If the private development collection document tree remains available, use it as an optional read-only scalability workload.

Do not modify the external document collection.

Record the actual baseline before implementing optimizations.

## 3. Profile heading-aware chunking

Investigate the reported Phase 11 chunking-only measurements:

- Fixed-token chunking: approximately 10.6 seconds.
- Heading-aware chunking: approximately 232.8 seconds.

Determine the actual causes of the performance difference.

Investigate:

- Repeated tokenization.
- Repeated processing of section content.
- Unnecessary string allocation and copying.
- Repeated heading hierarchy construction.
- Inefficient source line-range calculations.
- Repeated normalization.
- Redundant traversal of document content.
- Inefficient data structures.
- Algorithmic complexity.

Use profiling or targeted instrumentation rather than speculation.

Document measured bottlenecks before attempting optimization.

Do not introduce parallelism merely to conceal inefficient algorithms.

## 4. Optimize heading-aware chunking

Implement targeted optimizations supported by the profiling evidence.

Potential improvements include:

- Tokenizing section content once where correctness permits.
- Reusing token offsets.
- Avoiding unnecessary intermediate allocations.
- Computing source line positions efficiently.
- Reusing heading metadata.
- Reducing repeated document traversal.
- Preallocating collections where justified.

Preserve the exact observable chunking behavior.

For identical source documents and configurations, verify that the optimized implementation produces identical:

- Document identifiers.
- Passage identifiers.
- Passage text.
- Passage ordering.
- Section headings.
- Heading hierarchy.
- Source line ranges.
- Token counts.
- Chunking strategy metadata.

If an optimization changes passage boundaries or content, treat it as a behavioral change rather than a performance optimization.

Do not silently accept behavioral differences.

Record before-and-after performance measurements.

## 5. Design persistent directory indexes

Extend the existing index persistence architecture to support directory-backed document collections.

Reuse existing persistence components where practical.

Persist all information necessary to restore the search application without regenerating document embeddings.

Include:

- Document catalog.
- Source document text or an equivalent validated source representation.
- Passage text.
- Passage identifiers.
- Passage provenance.
- Semantic embeddings.
- BM25 index structures.
- Model identity and revision.
- Tokenizer identity.
- Chunking configuration.
- Index format version.
- Source fingerprint.
- Document and passage counts.
- Build timestamp.

Avoid unnecessary duplication of document and passage content.

Evaluate whether the existing JSON persistence format is suitable for larger indexes.

If another storage format is justified, document the trade-offs and compatibility implications.

Do not introduce an external database or vector database.

Keep the persistence mechanism local, portable and understandable.

## 6. Implement deterministic source fingerprinting

Create a reliable source fingerprint for directory document collections.

The fingerprint must account for:

- Included relative document paths.
- Document content.
- File inclusion and exclusion rules.
- Supported document formats.
- Document normalization configuration.
- Any other settings affecting indexed content.

Use deterministic ordering independent of filesystem traversal order.

Use a suitable content digest such as SHA-256 or BLAKE3.

Do not rely exclusively on file modification timestamps.

Detect:

- Added documents.
- Deleted documents.
- Renamed documents.
- Modified document content.
- Changes to inclusion rules.
- Changes to normalization behavior.

Ensure that unrelated files excluded by the configured source rules do not unnecessarily invalidate an index.

Document fingerprinting costs and limitations.

Do not expose private absolute filesystem paths in public benchmark artifacts.

## 7. Define index compatibility and cache identity

A persisted index must only be reused when its source and configuration remain compatible.

Include the following in the compatibility identity:

- Source fingerprint.
- Document source mode.
- Model identifier.
- Model revision.
- Tokenizer identity.
- Embedding dimensions.
- Embedding normalization and pooling configuration.
- Chunking strategy.
- Chunk token limit.
- Chunk overlap.
- BM25 tokenization configuration.
- BM25 parameters where relevant to persisted structures.
- Index schema version.

Separate semantic and BM25 compatibility requirements where practical.

Do not unnecessarily invalidate an otherwise compatible index when an unrelated runtime setting changes.

Document the distinction between source identity, index compatibility and runtime configuration.

## 8. Implement index lifecycle management

Support the following lifecycle:

1. Discover the configured document source.
2. Calculate the source fingerprint.
3. Locate compatible persisted indexes.
4. Validate index metadata and integrity.
5. Load compatible indexes.
6. Build indexes when no compatible indexes exist and building is permitted.
7. Persist successfully completed indexes.
8. Report readiness only after successful validation and initialization.

Provide explicit controls for:

- Automatic index reuse.
- Explicit index rebuilding.
- Cache-only startup.
- Index inspection.

Choose straightforward environment variables or command-line options consistent with the existing application.

Document their exact names and supported values.

Do not silently reuse stale or incompatible indexes.

Do not silently rebuild a large collection when cache-only startup was requested.

Provide clear diagnostic messages explaining why an index was accepted, rejected or rebuilt.

## 9. Implement safe index publication

Prevent interrupted or failed builds from leaving apparently valid indexes.

Implement:

- Temporary build locations.
- Validation before publication.
- Atomic publication where supported.
- Detection of incomplete index artifacts.
- Detection of corrupt or truncated files.
- Safe handling of failed builds.
- Protection against conflicting concurrent builds.
- Cleanup of abandoned temporary artifacts.

Preserve the last valid index when a replacement build fails.

Validate loaded index dimensions, document references, passage references and provenance.

Use appropriate integrity checks for persisted artifacts.

Do not treat a matching filename or manifest as sufficient proof that an index is valid.

Document platform-specific limitations of the publication mechanism.

## 10. Implement index inspection utilities

Provide a simple command-line mechanism for inspecting persisted directory indexes.

The inspection output should include:

- Index identity.
- Source fingerprint.
- Model identity.
- Chunking configuration.
- Document count.
- Passage count.
- Index creation date.
- Index format version.
- Disk footprint.
- Compatibility status.
- Validation status.

Provide explicit commands for rebuilding and removing selected cached indexes.

Do not delete unrelated indexes or source documents.

Avoid introducing a separate administrative application.

## 11. Improve startup progress reporting

Large directory collections may require substantial processing time.

Provide useful progress reporting during:

- Document discovery.
- Source fingerprint calculation.
- Document loading.
- Passage generation.
- Model loading.
- Embedding generation.
- Semantic index construction.
- BM25 index construction.
- Index persistence.
- Cached index loading.
- Final readiness verification.

Where meaningful, display:

- Documents processed.
- Total documents.
- Passages generated.
- Embeddings completed.
- Elapsed time.
- Current processing stage.

Provide estimated completion time only when enough reliable progress information is available.

Avoid excessive per-document logging.

Clearly distinguish a cold index build from a warm cached-index startup.

## 12. Update API and frontend application information

Extend the existing application information response with appropriate index lifecycle metadata.

Include:

- Active document source.
- Active chunking configuration.
- Index initialization mode: built or loaded.
- Index compatibility status.
- Index build timestamp.
- Document count.
- Passage count.
- Index loading or construction time.
- Index disk footprint where available.

Expose only information appropriate for the local educational interface.

Do not expose sensitive absolute paths.

Update the frontend information panel to display the new metadata.

Preserve the existing search interface.

Do not add unnecessary dashboards or administration screens.

## 13. Create a reproducible persistence demonstration

Provide a complete standalone example demonstrating:

1. Loading a directory collection.
2. Building its indexes.
3. Persisting the indexes.
4. Terminating the process.
5. Restarting the process.
6. Loading the persisted indexes.
7. Executing identical queries.
8. Comparing results.
9. Modifying a test document.
10. Detecting the stale index.
11. Rebuilding the affected collection.

Use a small public fictional document collection.

Provide complete source code or executable commands.

The example must not require access to private development collection.

## 14. Verify retrieval correctness

Compare fresh-build and persisted-index retrieval results using identical queries.

Verify:

- Identical document identifiers.
- Identical passage identifiers.
- Identical ranking order.
- Equivalent semantic scores within justified numerical tolerances.
- Equivalent BM25 scores.
- Equivalent hybrid rankings.
- Identical identifier retrieval outcomes.
- Identical passage provenance.
- Identical document and passage counts.

Rerun the Phase 9 synthetic benchmark.

Rerun the Phase 11 chunking evaluation.

Compare all non-timing results against the committed historical artifacts.

Investigate and explain every unexpected difference.

Do not change relevance labels or retrieval algorithms to conceal regressions.

## 15. Benchmark cold versus warm startup

Create a reproducible benchmark harness for index persistence and startup performance.

Suggested location:

`backend/examples/evaluate_persistence.rs`

Measure these scenarios independently:

A. Cold index construction:

- No compatible persisted index.
- Source fingerprint calculation.
- Model loading.
- Chunking.
- Embedding generation.
- Index construction.
- Index persistence.
- Time until application readiness.

B. Warm persisted-index startup:

- Compatible persisted index available.
- Source fingerprint calculation.
- Index validation.
- Index loading.
- Model loading where required.
- Time until application readiness.

C. Stale index startup:

- Source content changed.
- Existing index rejected.
- Rebuild or cache-only failure according to configuration.

D. Corrupt index startup:

- Persisted index damaged.
- Integrity validation failure.
- Safe recovery according to configuration.

E. Chunking optimization comparison:

- Original heading-aware implementation.
- Optimized heading-aware implementation.
- Fixed-token reference implementation.

Use repeated measurements where practical.

Report median, minimum and maximum timings.

Distinguish persisted-index reuse from operating-system filesystem caching.

Do not claim that a measurement represents a cold filesystem cache unless that condition was actually established.

## 16. Measure memory and storage footprint

Record:

- Source collection size.
- Persisted semantic index size.
- Persisted BM25 index size.
- Metadata size.
- Total persisted index size.
- Peak memory during index construction.
- Peak memory during index loading.
- Resident memory after application readiness.
- Memory during representative search requests.

Explain the measurement methodology.

Calculate storage consumption per document and per passage where useful.

Discuss the trade-offs between disk consumption, memory consumption and startup performance.

Do not fabricate unavailable memory measurements.

## 17. Real-world scalability acceptance

If the private development collection document collection remains available, perform a read-only acceptance test using the Phase 11 selected configuration:

- Heading-aware chunking.
- 128 content tokens.
- Zero overlap.

Verify the source fingerprint and document counts before comparing results with Phase 11.

Record:

- Document count.
- Passage count.
- Cold index build time.
- Persisted index disk footprint.
- Warm startup time.
- Source fingerprint calculation time.
- Index validation time.
- Index loading time.
- Peak and resident memory where measurable.

Execute the same six real-world acceptance queries used in Phase 11.

Verify that persistence and performance optimizations preserve their retrieval results.

Repeat the PRIVATE-ID-001 and CAL-002 identifier checks.

Verify complete-source document retrieval and passage provenance.

If the collection has changed since Phase 11, disclose the difference and avoid claiming exact historical parity.

Do not publish private source content or sensitive filesystem paths.

Do not require the external collection for public reproducibility.

## 18. Automated verification

Add focused tests covering:

- Deterministic directory fingerprints.
- File traversal order independence.
- Added documents.
- Deleted documents.
- Renamed documents.
- Modified document content.
- Excluded file changes.
- Changed model revision.
- Changed tokenizer identity.
- Changed chunking configuration.
- Changed index format version.
- Compatible index reuse.
- Stale index rejection.
- Missing index behavior.
- Cache-only startup.
- Explicit rebuilding.
- Corrupt index detection.
- Truncated index detection.
- Incomplete build detection.
- Interrupted build recovery.
- Concurrent build protection.
- Preservation of the last valid index.
- Semantic retrieval parity.
- BM25 retrieval parity.
- Hybrid retrieval parity.
- Passage provenance parity.
- Optimized chunking output parity.

Use temporary directories and isolated fixtures.

Do not modify the user's normal document collections or existing valid indexes during destructive tests.

Preserve all existing tests.

## 19. Record benchmark evidence

Create:

`benchmarks/chapter-12-persistence.json`

Include:

- Tested Git revision.
- Hardware and software environment.
- Model identity.
- Dataset identity.
- Chunking configuration.
- Source fingerprint.
- Baseline profiling results.
- Identified performance bottlenecks.
- Optimization results.
- Cold startup measurements.
- Warm startup measurements.
- Index validation measurements.
- Memory measurements.
- Disk footprint measurements.
- Retrieval parity results.
- Known limitations.

Keep public reproducible results separate from private real-world observations.

Preserve raw measurements where practical.

Do not overwrite Phase 9, Phase 10 or Phase 11 benchmark artifacts.

## 20. Write the Phase 12 implementation guide

Create:

`docs/12-persistent-directory-indexes-and-performance.md`

Include:

- Learning objectives.
- Why persistent indexes matter.
- Phase 11 performance limitations.
- Baseline profiling methodology.
- Actual identified bottlenecks.
- Before-and-after implementation examples.
- Source fingerprinting.
- Index compatibility.
- Persistence format.
- Index lifecycle architecture.
- Safe index publication.
- Corruption and staleness detection.
- Startup progress reporting.
- Complete persistence demonstration.
- Cold versus warm startup experiments.
- Memory and storage measurements.
- Retrieval correctness verification.
- Real-world acceptance observations.
- Limitations.
- Future research opportunities.

Include architecture diagrams and relevant implementation source code.

Explain the implementation sufficiently for a developer to reproduce it without AI assistance.

Include a section titled Exercises for the Reader.

Suggested exercises:

- Build and persist a small document collection.
- Restart and measure warm startup.
- Modify a document and inspect index invalidation.
- Change the chunking configuration.
- Inspect the persisted index metadata.
- Compare disk consumption for different chunking configurations.
- Corrupt an isolated test index and observe safe rejection.
- Compare fresh-build and persisted-index retrieval results.

## 21. Update the run-and-test documentation

Update:

- README.md
- docs/RUN-AND-TEST.md
- Tutorial index.
- Architecture documentation.
- Implementation status documents.

Provide complete copy-and-paste commands for:

- Running the default synthetic demonstration.
- Building a directory index.
- Starting with an existing directory index.
- Inspecting a persisted index.
- Explicitly rebuilding an index.
- Running in cache-only mode.
- Executing the persistence benchmark.
- Running the automated tests.
- Reproducing the chunking performance comparison.

For every command, identify:

- Starting directory.
- Required environment variables.
- Prerequisites.
- Expected behavior.
- Expected output.
- Troubleshooting guidance.

Verify the documented commands against the actual implementation.

Do not repeat the incomplete startup and testing documentation problem identified in Chapter 8.

## 22. Verification and completion

Execute:

- Complete Rust test suite.
- Numerical parity tests.
- Semantic search tests.
- BM25 search tests.
- Hybrid search tests.
- Directory source tests.
- Chunking tests.
- New persistence tests.
- HTTP integration tests.
- Cargo formatting checks.
- Clippy with warnings treated as errors.
- Frontend type checking.
- Frontend lint.
- Frontend production build.
- Frontend fixture tests.
- Real-backend browser integration tests.
- Phase 9 benchmark regression.
- Phase 11 benchmark regression.
- Phase 12 persistence benchmark.
- Offline cold-build and warm-start verification.

Restore the normal running application to its original synthetic demonstration mode after verification.

Confirm:

- 48 synthetic documents.
- 48 synthetic passages.
- Original fixed 128/16 configuration.
- Backend on port 8080.
- Frontend on port 3000.

Commit the implementation, documentation, tests and verified experimental evidence.

Report:

- Starting and ending Git revisions.
- Files created and modified.
- Identified performance bottlenecks.
- Implemented optimizations.
- Before-and-after chunking performance.
- Cold index build time.
- Warm startup time.
- Startup speed improvement.
- Index disk footprint.
- Memory measurements.
- Retrieval parity results.
- Automated test results.
- Real-world acceptance results.
- Remaining limitations.
- Recommended Phase 13 scope.

## Constraints

- Preserve the original synthetic demonstration.
- Preserve the Phase 11 directory default of heading-aware 128/0.
- Preserve existing search algorithms.
- Preserve existing model configurations.
- Preserve numerical embedding correctness.
- Preserve passage content and provenance.
- Preserve historical benchmark artifacts.
- Preserve existing white papers.
- Preserve existing tutorial chapters and historical prompts.
- CPU-only local inference.
- No external inference services.
- No external database.
- No vector database.
- No generative LLM.
- No authentication implementation.
- No filesystem watching.
- No incremental document-level indexing.
- No parent-heading enrichment of embedding inputs.
- No tail-passage balancing.
- No retrieval reranking.
- No domain-specific model fine-tuning.
- No unnecessary architectural abstractions.
- Do not publish private document content.
- Do not fabricate benchmark evidence.
- Do not conceal performance or retrieval regressions.
- Do not begin Phase 13.

Stop after completing Phase 12.

Do not push without explicit approval.