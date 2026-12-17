# SemanticBench-RS — Phase 12A: Index Persistence and Performance White Paper

> **Sanitization note.** Historical private-collection references in this prompt use anonymous
> labels (`PRIVATE-Q###`, `PRIVATE-SOURCE-###`, `PRIVATE-ID-###`). Private source paths,
> query text, section headings and business-specific descriptions are not published; the
> private collection is not distributed. All measured counts and conclusions are preserved.

## Objective

Complete the missing third white paper in the SemanticBench-RS research series.

Document the computational costs of local information retrieval, the performance bottlenecks identified during Phase 12, the benefits of persistent indexes and the importance of preserving retrieval correctness during performance optimization.

This is a retrospective research and documentation task.

Phase 13 and Phase 13A are already complete. Do not revert their implementation or modify their behavior.

Maintain the three complementary learning paths:

- Learn by building through traditional tutorials.
- Learn with AI through preserved development prompts.
- Learn through research using reproducible experiments and technical white papers.

## 1. Review the authoritative evidence

Read:

- AGENTS.md
- README.md
- docs/12-persistent-directory-indexes-and-performance.md
- benchmarks/chapter-12-persistence.json
- benchmarks/chapter-11-chunking.json
- Phase 12 persistence implementation.
- Phase 12 profiling and optimization evidence.
- Phase 12 evaluation harness.
- Phase 12 automated tests.
- Existing semantic and BM25 index implementations.
- Directory source implementation.
- Heading-aware chunking implementation.
- Phase 13 persistence compatibility changes.
- docs/13-contextual-passage-enrichment.md
- docs/whitepapers/README.md
- Existing white papers.
- Existing chart-generation utilities.
- docs/BENCHMARK-METHODOLOGY.md
- docs/RUN-AND-TEST.md
- Git history for Phase 12.

Identify the exact Phase 12 implementation revision and tested benchmark revision.

Use actual repository artifacts as the authoritative source.

Do not assume that every requirement in the original Phase 12 prompt was implemented.

If evidence is missing, report the limitation rather than inventing a result.

## 2. Create the white paper

Create:

`docs/whitepapers/03-index-persistence-and-performance.md`

Title:

# The Computational Cost of Local Semantic Search: Index Persistence, Startup Performance and Retrieval Correctness

Subtitle:

A Reproducible Performance Engineering Study Using Rust, Hugging Face, Candle and Local Technical Document Collections

Include:

- Established repository author information.
- Publication date.
- Paper version.
- Tested Git revision.
- Benchmark artifact references.
- Related tutorial chapters.
- Reproducibility instructions.

Identify this paper as a retrospective publication documenting Phase 12 research.

Do not imply that it was published before Paper 04.

## 3. Abstract

Summarize:

- The computational cost of preparing large document collections.
- The difference between index construction and query execution.
- The Phase 11 heading-aware chunking performance problem.
- The actual bottlenecks identified during Phase 12.
- Implemented performance optimizations.
- Persistent index architecture.
- Cold-build and warm-start measurements.
- Storage and memory trade-offs.
- Retrieval correctness verification.
- Research limitations.

Use verified measurements only.

## 4. Introduction

Explain why local semantic search involves more than executing a pretrained embedding model.

Discuss:

- Document discovery.
- Document loading.
- Tokenization.
- Passage generation.
- Embedding inference.
- Semantic index construction.
- Lexical index construction.
- Index validation.
- Application startup.
- Query execution.

Explain why repeatedly generating embeddings for unchanged documents is computationally wasteful.

Connect this research to the earlier white paper on document structure and chunking strategy.

## 5. Technical background

Provide accessible explanations of:

- Local embedding inference.
- Tokenization costs.
- Semantic vector indexes.
- BM25 indexes.
- Hybrid retrieval.
- Serialization and deserialization.
- Persistent indexes.
- Content fingerprinting.
- Cache compatibility.
- Cache invalidation.
- Atomic publication.
- Index integrity.
- Cold index construction.
- Warm persisted-index startup.
- Operating-system filesystem caching.

Distinguish application-level index persistence from filesystem caching.

Include small worked examples and architecture diagrams where appropriate.

## 6. Research questions

Investigate:

1. Which operations dominate local index construction?
2. Why was heading-aware chunking substantially slower than fixed-token chunking?
3. Can chunking performance be improved without changing passage content?
4. How much startup work can persistent indexes eliminate?
5. What computational work remains necessary during warm startup?
6. How can persisted indexes detect changed source documents?
7. How can model and configuration compatibility be enforced?
8. What storage and memory costs accompany persistence?
9. Can performance optimizations preserve retrieval correctness?

Distinguish questions answered by the available evidence from unresolved questions.

## 7. Historical Phase 11 performance observations

Document the reported Phase 11 real-world collection:

- 1,126 source documents.
- 16,612 fixed-token passages.
- 19,369 heading-aware passages.

Discuss the historical chunking-only measurements:

- Fixed-token: approximately 10.6 seconds.
- Heading-aware: approximately 232.8 seconds.

Discuss the historical full index build observations:

- Fixed-token: approximately 11.4 minutes.
- Heading-aware: approximately 18.9 minutes.

Verify these values against the committed artifacts.

Explain why the approximately 22-fold chunking-only difference justified further investigation.

Disclose that the historical candidate full-tree build ran alongside other verification workloads.

Do not treat those full-tree observations as a controlled performance comparison.

## 8. Profiling methodology

Document the actual Phase 12 profiling methodology.

Include:

- Hardware configuration.
- Operating system.
- Rust version.
- Candle version.
- Model identity and revision.
- Tokenizer identity.
- Dataset identity.
- Document counts.
- Passage counts.
- Measurement instrumentation.
- Number of repeated measurements.
- Background workload conditions.
- Timing boundaries.
- Memory measurement methodology.

Explain how the implementation separates:

- File discovery.
- File reading.
- Fingerprinting.
- Heading processing.
- Tokenization.
- Passage construction.
- Embedding generation.
- Index construction.
- Serialization.
- Validation.
- Index loading.

Report only stages actually measured.

Identify any measurements that were unavailable.

## 9. Identified performance bottlenecks

Explain the actual bottlenecks discovered during Phase 12.

Investigate the evidence for:

- Repeated tokenization.
- Repeated source traversal.
- Repeated line-range calculations.
- String copying and allocation.
- Repeated section processing.
- Metadata construction.
- Algorithmic complexity.

Do not present suspected bottlenecks as confirmed findings.

Include relevant before-and-after source code excerpts.

Explain why profiling should precede optimization.

## 10. Heading-aware chunking optimization

Describe the implemented optimization in detail.

Explain:

- Original algorithm.
- Identified inefficiency.
- Optimized algorithm.
- Data structures involved.
- Computational complexity where defensible.
- Measured performance improvement.
- Remaining limitations.

Provide a small standalone example that illustrates the optimization.

Verify that the optimization preserved:

- Document identifiers.
- Passage identifiers.
- Passage text.
- Passage ordering.
- Heading hierarchy.
- Source line ranges.
- Token counts.
- Passage provenance.

Include actual parity evidence.

If any behavior changed, disclose the difference and its consequences.

## 11. Persistent index architecture

Explain the Phase 12 persistence design.

Document the actual persisted representations for:

- Document catalog.
- Source text.
- Passage text.
- Passage metadata.
- Semantic embeddings.
- BM25 index structures.
- Compatibility metadata.
- Source fingerprints.
- Index format versions.

Explain the selected serialization format and its trade-offs.

Include an architecture diagram showing:

Document directory → source fingerprint → compatibility validation → build or load → search readiness.

Explain why the embedding model must still be available for semantic query inference even when document embeddings are loaded from disk.

Distinguish the historical Phase 12 index schema from the later Phase 13 schema-2 extensions.

## 12. Source fingerprinting

Explain the actual source fingerprint implementation.

Discuss:

- Deterministic document ordering.
- Relative source paths.
- Content hashing.
- Inclusion and exclusion rules.
- Normalization settings.
- Added documents.
- Deleted documents.
- Renamed documents.
- Modified documents.

Explain why modification timestamps alone are insufficient for reliable content validation.

Provide a worked example showing how a small source change affects compatibility.

Discuss the computational cost of fingerprinting large document collections.

Explain the difference between detecting source changes and incrementally updating an index.

Do not imply that incremental indexing was implemented during Phase 12.

## 13. Index compatibility and invalidation

Explain why source identity alone is insufficient to establish index compatibility.

Document the actual Phase 12 compatibility fields.

Discuss the relevance of:

- Model identifier.
- Model revision.
- Tokenizer identity.
- Embedding dimensions.
- Pooling and normalization behavior.
- Chunking strategy.
- Chunk token limits.
- Chunk overlap.
- BM25 configuration.
- Index schema version.

Explain the consequences of loading an index created with incompatible settings.

Provide a compatibility decision table.

Include examples of:

- Compatible unchanged source.
- Modified source content.
- Changed chunking configuration.
- Changed model revision.
- Unsupported index schema.
- Corrupt persisted index.

Use actual implemented behavior rather than assumed behavior.

## 14. Index integrity and safe publication

Describe the implemented guarantees for:

- Temporary index construction.
- Integrity validation.
- Atomic publication where supported.
- Incomplete index detection.
- Corruption detection.
- Interrupted build handling.
- Concurrent build protection.
- Preservation of valid indexes.

Identify any guarantees that were not implemented or were only partially verified.

Explain why a persisted index must not be considered valid solely because a manifest exists.

Discuss the relationship between performance optimization and reliability.

Include a diagram showing the index lifecycle and failure paths.

## 15. Cold-build versus warm-start experiments

Present the actual Phase 12 benchmark scenarios.

For cold index construction, report available measurements for:

- Source discovery.
- Fingerprinting.
- Model loading.
- Chunking.
- Embedding generation.
- Semantic index construction.
- BM25 index construction.
- Index persistence.
- Total readiness time.

For warm persisted-index startup, report:

- Source discovery.
- Fingerprinting.
- Compatibility validation.
- Integrity validation.
- Index loading.
- Model loading.
- Total readiness time.

Calculate:

- Absolute time saved.
- Relative startup time reduction.
- Startup speed improvement ratio.

Use unrounded source measurements for calculations.

Report repeated measurements and variability where available.

Do not describe a cold index build as a cold filesystem-cache experiment unless that condition was established.

## 16. Computational cost analysis

Explain which operations are eliminated by persistent index reuse and which remain necessary.

Discuss:

- Avoided document embedding generation.
- Avoided passage reconstruction where applicable.
- Avoided lexical index construction.
- Remaining source validation.
- Remaining index deserialization.
- Remaining model initialization.
- Remaining semantic query inference.

Include a stacked timing chart showing the measured distribution of startup work.

Explain why persistence can dramatically reduce startup time without necessarily improving individual query latency.

Use actual benchmark results.

## 17. Storage and memory trade-offs

Present available measurements for:

- Source collection size.
- Semantic index size.
- BM25 index size.
- Metadata size.
- Total persisted index size.
- Peak memory during construction.
- Peak memory during loading.
- Resident memory after readiness.
- Query-time memory where measured.

Calculate storage consumption per document and per passage where appropriate.

Explain the relationship between embedding dimensions and vector storage.

Discuss serialization overhead.

Distinguish theoretical raw vector size from actual persisted index size.

Do not invent unavailable memory measurements.

Explain when increased disk usage may be justified by reduced computational work.

## 18. Retrieval correctness

Dedicate a substantial section to correctness preservation.

Compare fresh-build and persisted-index retrieval results.

Document verification of:

- Document identifiers.
- Passage identifiers.
- Ranking order.
- Semantic scores.
- BM25 scores.
- Hybrid rankings.
- Exact-identifier results.
- Passage provenance.
- Document and passage counts.

Discuss the numerical tolerances actually used.

Explain why a faster system that returns different or incorrect results cannot automatically be considered an improvement.

Connect this discussion to the project's earlier numerical embedding parity experiments.

## 19. Historical benchmark regression verification

Document the Phase 9 and Phase 11 regression results recorded during Phase 12.

Explain:

- Which metrics were reproduced.
- Which query results were reproduced.
- Which non-timing metadata matched.
- Which differences were observed.
- Which differences were expected.

Investigate the known 47-byte semantic index JSON representation difference referenced in later Phase 13 evidence.

Verify its origin before explaining it.

Do not modify historical artifacts to make comparisons appear identical.

## 20. Real-world scalability evaluation

Present the sanitized Phase 12 private development collection acceptance results.

Include available measurements for:

- Source document count.
- Passage count.
- Source collection size.
- Source fingerprinting time.
- Optimized chunking time.
- Cold index construction time.
- Warm startup time.
- Persisted index size.
- Memory consumption.
- Retrieval parity.

Compare against Phase 11 only where measurement conditions and source identity support the comparison.

Disclose any changes in source documents, configuration or workload conditions.

Discuss the practical implications for local technical knowledge bases.

Do not publish private source text, query text, document titles, filenames or filesystem paths.

Use existing sanitized evidence.

Clearly distinguish publicly reproducible experiments from private acceptance observations.

## 21. Performance engineering lessons

Discuss the broader engineering lessons supported by the experiments.

Include:

- Measure before optimizing.
- Separate one-time computational work from recurring work.
- Preserve observable behavior during optimization.
- Treat cache compatibility as a correctness requirement.
- Make performance improvements reproducible.
- Record negative findings and unexpected differences.
- Avoid unnecessary external infrastructure.
- Separate source preparation from query execution.

Explain why local inference systems benefit from conventional software engineering practices rather than relying exclusively on model improvements.

## 22. Architectural implications

Discuss implications for:

- Enterprise document search.
- Manufacturing documentation.
- Local technical knowledge bases.
- Offline information retrieval.
- Edge computing.
- Resource-constrained deployments.
- Retrieval-augmented generation infrastructure.

Explain how persistence can make local retrieval systems more practical without requiring external vector databases or hosted inference services.

Clearly state that the project did not evaluate generative answer quality.

## 23. Reproducibility guide

Provide complete executable instructions for public readers.

Include:

- Repository checkout.
- Exact tested Phase 12 revision.
- Required software dependencies.
- Model cache preparation.
- Public dataset locations.
- Environment configuration.
- Cold index construction.
- Warm persisted-index startup.
- Explicit index rebuilding.
- Cache-only startup where supported.
- Index inspection.
- Stale-index detection.
- Corrupt-index detection.
- Performance benchmark execution.
- Retrieval parity verification.
- Chart generation.
- Automated test execution.

Use actual supported commands and environment variables.

Verify commands against the historical Phase 12 revision where necessary.

Use an isolated Git worktree or equivalent isolated environment for historical reproduction.

Do not revert or modify the current Phase 13 application.

Explain differences between reproducing Phase 12 and running the current application.

Do not require access to private development collection documents.

## 24. Threats to validity

Discuss:

- Hardware-specific performance measurements.
- Single-model evaluation.
- Dataset size and composition.
- Limited document formats.
- Operating-system filesystem caching.
- Background workload interference.
- Timing variability.
- Memory measurement limitations.
- Serialization format dependencies.
- Limited real-world acceptance coverage.
- Lack of independent replication.
- Lack of incremental indexing during Phase 12.

Explain how each limitation affects interpretation of the results.

Do not claim statistical significance unless supported by actual analysis.

## 25. Future research

Discuss potential follow-up experiments involving:

- Incremental document indexing.
- Document-level change detection.
- Selective embedding regeneration.
- Content-addressed embedding reuse.
- Index compaction.
- Alternative serialization formats.
- Parallel document preparation.
- Larger document collections.
- Alternative embedding models.
- GPU acceleration.
- Memory-mapped index representations.

Identify contextual enrichment and tail balancing as subsequent Phase 13 research.

Explain that Phase 13 introduces additional compatibility and storage considerations.

Do not implement future research features during Phase 12A.

## 26. Exercises for the reader

Include practical exercises:

1. Measure a cold index build.
2. Measure a warm persisted-index startup.
3. Calculate the startup speed improvement.
4. Compare document embedding time with query embedding time.
5. Inspect the persisted index metadata.
6. Modify an isolated source document and observe invalidation.
7. Change the chunking configuration and inspect compatibility.
8. Corrupt an isolated test index and observe rejection.
9. Compare fresh-build and persisted-index retrieval results.
10. Calculate storage consumption per passage.
11. Investigate how collection size affects fingerprinting time.
12. Profile an alternative document preparation algorithm.
13. Propose an incremental indexing experiment.

Explain what each exercise investigates without prescribing an expected conclusion.

## 27. Conclusion

Summarize the findings supported by the Phase 12 evidence.

Emphasize:

- Document preparation and embedding generation can dominate startup costs.
- Profiling identifies optimization opportunities that model selection alone cannot address.
- Persistent indexes avoid unnecessary repeated computational work.
- Source fingerprinting and compatibility validation are essential for correctness.
- Performance improvements must preserve retrieval behavior.
- Storage, memory and startup time involve architectural trade-offs.
- Local information retrieval can benefit substantially from conventional performance engineering.

Avoid unsupported universal claims.

## 28. Charts and supporting research artifacts

Follow the chart organization established by Paper 04.

Create a reproducible chart-generation script and supporting chart data under:

`docs/whitepapers/charts/`

Suggested figures:

1. Local information retrieval processing pipeline.
2. Historical versus optimized heading-aware chunking performance.
3. Persistent index lifecycle.
4. Cold-build versus warm-start timing comparison.
5. Startup processing-stage distribution.
6. Persisted storage footprint.
7. Retrieval correctness verification.

Only create charts supported by actual measurements.

Use consistent figure numbering beginning with Fig. 03.

Use SVG output suitable for GitHub publication.

Verify that all chart values match the source artifacts.

Do not overwrite Paper 04 chart files.

## 29. References and supporting evidence

Reference:

- Actual Phase 12 implementation files.
- Committed benchmark artifacts.
- Evaluation datasets.
- Historical tested Git revisions.
- Phase 11 research.
- Phase 13 research where relevant.
- Existing white papers.
- Relevant tutorial chapters.
- Verified external technical literature, if used.

Do not fabricate academic references.

Distinguish historical evidence from newly reproduced measurements.

## 30. Publication and organization

Update:

`docs/whitepapers/README.md`

Register Paper 03 in its correct numerical position.

Preserve actual publication chronology.

Include:

- Paper number.
- Title.
- Publication date.
- Abstract.
- Related tutorial chapters.
- Supporting benchmark artifacts.
- Reproducibility instructions.

Add links from:

- Root README.
- Tutorial index.
- Phase 12 implementation guide.
- Benchmark methodology documentation.
- Relevant benchmark documentation.

Preserve all existing links and white paper content.

Maintain the three complementary learning paths in the project README.

## 31. Verification and completion

Verify:

- Every numerical claim against its source artifact.
- Every calculated improvement against unrounded measurements.
- Every chart against its underlying data.
- Every mathematical definition against the implementation.
- Every documented command against actual supported usage.
- All local Markdown links.
- Historical revision references.
- Public reproducibility.
- Correct distinction between Phase 12 and Phase 13 behavior.
- Absence of private source information.
- Preservation of historical benchmark artifacts.
- Preservation of current application behavior.

Investigate any discrepancies discovered during paper preparation.

Correct inaccurate explanatory documentation where justified by authoritative evidence.

Do not alter historical experimental results.

Record all corrections in the completion report.

Run appropriate focused tests and historical reproduction commands in isolation.

Confirm the current working application remains unchanged.

Commit the white paper, chart generator, supporting research artifacts and documentation updates.

Report:

- Starting and ending Git revisions.
- Historical tested revision.
- Files created and modified.
- White paper sections.
- Figures and tables.
- Verified performance measurements.
- Retrieval correctness evidence.
- Commands executed.
- Discrepancies discovered.
- Documentation corrections.
- Research limitations.
- Remaining questions.

## Constraints

- Research and documentation task only.
- Do not modify current application behavior.
- Do not revert Phase 13 or Phase 13A.
- Do not modify retrieval algorithms.
- Do not modify chunking behavior.
- Do not modify persistence behavior.
- Do not change default configurations.
- Do not change relevance labels.
- Do not overwrite historical benchmark artifacts.
- Do not fabricate experimental evidence.
- Do not conceal negative findings.
- Do not publish private source information.
- Do not introduce application dependencies.
- Do not begin Phase 14.
- Do not push without explicit approval.

Stop after completing Phase 12A.
