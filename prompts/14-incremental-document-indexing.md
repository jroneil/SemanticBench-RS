# SemanticBench-RS — Phase 14: Incremental Document Indexing and Computational Reuse

> **Sanitization note.** Historical private-collection references in this prompt use anonymous
> labels (`PRIVATE-Q###`, `PRIVATE-SOURCE-###`, `PRIVATE-ID-###`). Private source paths,
> query text, section headings and business-specific descriptions are not published; the
> private collection is not distributed. All measured counts and conclusions are preserved.

## 1. Objective

Implement and experimentally evaluate incremental document indexing for SemanticBench-RS.

The system currently supports persistent indexes that eliminate repeated document embedding generation when the source collection and configuration remain unchanged.

Phase 14 shall extend this architecture to support collections containing added, modified, deleted and renamed documents.

Reuse compatible document passages and embeddings wherever correctness can be established.

The resulting incremental index must produce equivalent retrieval results to a complete rebuild of the same source collection under the same configuration.

Correctness takes priority over performance.

Maintain the project's three complementary learning paths:

- Learn by building through traditional tutorials.
- Learn with AI through preserved development prompts.
- Learn through research using reproducible experiments and technical white papers.

This is the final planned major implementation phase.

## 2. Establish the starting baseline

Read:

- AGENTS.md
- README.md
- Architecture and implementation documents.
- docs/12-persistent-directory-indexes-and-performance.md
- docs/13-contextual-passage-enrichment.md
- docs/whitepapers/03-index-persistence-and-performance.md
- docs/whitepapers/04-contextual-passage-enrichment.md
- docs/BENCHMARK-METHODOLOGY.md
- docs/RUN-AND-TEST.md
- Existing persistence implementation.
- Existing source fingerprint implementation.
- Semantic index implementation.
- BM25 index implementation.
- Hybrid retrieval implementation.
- Contextual enrichment implementation.
- Existing benchmark harnesses and automated tests.

Expected starting revision:

`45be81b7ab572656371116843d3e798c8c8df472`

Verify the actual starting revision and working-tree state.

Establish the current application baseline before modifying anything.

Confirm:

- Existing synthetic demonstration works.
- Existing directory indexing works.
- Persistent schema-2 indexes load correctly.
- Contextual enrichment settings remain independently configurable.
- Existing retrieval behavior is reproducible.
- Current Rust and frontend tests pass.

Do not silently repair unrelated defects.

Document any pre-existing failures before proceeding.

## 3. Research questions

Phase 14 shall investigate:

1. How much embedding computation can be avoided when only a small portion of a document collection changes?
2. What document-level identity information is required for safe computational reuse?
3. Can unchanged passage embeddings be reused without affecting retrieval correctness?
4. How do document additions and deletions affect global BM25 statistics?
5. What are the computational costs of rebuilding lexical indexes while reusing semantic embeddings?
6. How does the percentage of changed documents affect incremental indexing performance?
7. What happens when source documents are renamed?
8. How should incompatible model, tokenizer and chunking configurations invalidate reuse?
9. What additional storage and metadata costs accompany incremental indexing?
10. At what point does a complete rebuild become preferable to incremental processing?

Do not assume incremental indexing will outperform a full rebuild under every workload.

## 4. Architectural scope

Implement document-level incremental indexing.

The initial implementation should prioritize:

- Reliable document change detection.
- Reuse of unchanged document passages.
- Reuse of unchanged compatible semantic embeddings.
- Regeneration of passages and embeddings for added or modified documents.
- Removal of deleted documents and passages.
- Correct handling of renamed documents.
- Reconstruction of collection-wide lexical statistics.
- Deterministic index ordering.
- Safe persistent index publication.
- Retrieval equivalence with complete rebuilding.

Do not implement:

- Filesystem watchers.
- Continuous background indexing.
- Distributed indexing.
- External vector databases.
- Approximate nearest-neighbor search.
- GPU acceleration.
- Generative AI.
- RAG.
- Model fine-tuning.
- Cross-encoder reranking.
- Document classification.
- Diversity-aware retrieval.

Keep the architecture understandable and appropriate for an educational reference implementation.

## 5. Document identity and fingerprints

Extend the existing source identity architecture to support deterministic document-level change detection.

Investigate the existing document identifiers before selecting the implementation.

Maintain sufficient metadata to establish:

- Stable document identity.
- Normalized relative source path.
- Source content fingerprint.
- Relevant source metadata.
- Document preparation configuration.
- Passage construction configuration.
- Semantic enrichment configuration.
- Lexical enrichment configuration.
- Model and tokenizer compatibility.
- Transformation implementation version.

Use a cryptographically strong content fingerprint consistent with the existing SHA-256 source fingerprint architecture.

Do not rely exclusively on:

- Modification timestamps.
- File size.
- Directory enumeration order.
- Absolute filesystem paths.

Document how path changes affect identity and reuse.

Distinguish document identity from document content identity.

Explain why two documents containing identical text may still require distinct provenance.

## 6. Document change classification

Implement deterministic classification of source documents into:

- Unchanged.
- Added.
- Modified.
- Deleted.
- Renamed, where safely identifiable.
- Incompatible with previous processing configuration.

Produce a change plan before performing expensive computation.

Include counts for every classification.

For renamed documents, investigate whether existing semantic embeddings can be reused safely.

Reuse is permitted only when the actual semantic input remains equivalent and all relevant compatibility conditions are satisfied.

If document titles, relative paths or derived metadata influence contextual enrichment, account for those changes explicitly.

Do not assume that identical file content automatically implies identical retrieval input.

Where rename detection is ambiguous, use a conservative delete-and-add strategy.

Document the selected rename policy.

## 7. Incremental indexing plan

Implement a reusable planning component that determines:

- Which documents require processing.
- Which existing documents can be reused.
- Which passages can be reused.
- Which embeddings require regeneration.
- Which documents and passages must be removed.
- Whether global compatibility requires a complete rebuild.
- Whether incremental indexing is safe.
- Why any fallback occurred.

The planning component should be independently testable without loading the embedding model.

Provide deterministic plan output suitable for inspection and debugging.

Support a read-only planning or inspection command where appropriate.

Do not publish an updated index during planning.

## 8. Semantic embedding reuse

Reuse existing semantic embeddings only when all required compatibility conditions are satisfied.

At minimum, consider:

- Model identity.
- Model revision.
- Tokenizer identity.
- Embedding dimensions.
- Pooling behavior.
- Normalization behavior.
- Chunking strategy.
- Chunk token limit.
- Chunk overlap.
- Tail-balancing settings.
- Semantic context policy.
- Context token budget.
- Context transformation version.
- Actual semantic input identity.

Preserve the distinction between:

- Original source passage.
- Semantic embedding input.
- BM25 input.
- Source provenance.

Do not reuse embeddings merely because passage identifiers match.

Validate reused embeddings for expected dimensions and existing integrity requirements.

For modified documents, initially regenerate all affected document passages and embeddings unless finer-grained reuse can be demonstrated without unnecessary architectural complexity.

Passage-level content-addressed reuse within modified documents is optional future research, not a Phase 14 requirement.

Report:

- Total embeddings required.
- Embeddings reused.
- Embeddings generated.
- Embeddings removed.
- Embedding reuse percentage.
- Embedding generation time.

## 9. BM25 correctness

Dedicate particular attention to BM25.

BM25 scoring depends on collection-wide statistics, including:

- Collection document or passage count, according to the actual implementation.
- Term document frequency.
- Inverse document frequency.
- Average indexed text length.
- Individual indexed text lengths.
- Term frequencies.

Adding, modifying or deleting documents can change the scores of otherwise unchanged passages.

The initial Phase 14 implementation may reconstruct the complete BM25 index from the current valid passage collection.

This is preferable to implementing an incorrect partial lexical update.

Preserve the actual BM25 input representation, including optional lexical heading context.

Do not reuse obsolete collection-wide statistics.

Document:

- Which lexical work is reused.
- Which lexical work is reconstructed.
- Why the chosen approach preserves correctness.
- The measured cost of lexical reconstruction.

Do not claim fully incremental BM25 indexing if the implementation reconstructs the lexical index.

## 10. Hybrid retrieval correctness

Ensure hybrid retrieval operates over the same current semantic and lexical passage collection.

Verify:

- Identical current passage membership.
- Consistent document identities.
- Consistent passage identities.
- No deleted passages.
- No stale semantic inputs.
- No stale BM25 inputs.
- Correct identifier grounding.
- Deterministic ranking behavior.
- Correct score fusion.

Preserve existing hybrid ranking algorithms and parameters.

Do not introduce ranking changes during Phase 14.

## 11. Deterministic index reconstruction

Incremental indexing must produce the same logical index as a complete rebuild of the current collection.

Preserve:

- Document ordering.
- Passage ordering.
- Document identifiers.
- Passage identifiers.
- Original source text.
- Source line ranges.
- Heading metadata.
- Semantic input text.
- BM25 input text.
- Context metadata.
- Identifier grounding.
- Token counts.

Investigate whether existing passage identifiers depend on global collection ordering.

If they do, establish a safe reconstruction strategy that does not incorrectly associate embeddings with changed identifiers.

Document any identifier remapping required.

Use deterministic tie-breaking consistent with the existing retrieval implementation.

Do not require byte-identical serialized indexes when legitimate nondeterministic metadata or publication timestamps differ.

Define and verify logical equivalence explicitly.

## 12. Persistent index schema

Review the existing schema-2 persistence format.

Extend the schema only as necessary to support incremental indexing.

If a new schema version is required:

- Document the version change.
- Document compatibility requirements.
- Define behavior for older indexes.
- Reject unsafe reuse.
- Preserve historical benchmark artifacts.
- Provide a safe rebuild path.

Include sufficient metadata to support:

- Per-document fingerprints.
- Document preparation identity.
- Passage-to-document relationships.
- Embedding compatibility.
- Source collection identity.
- Index integrity.
- Incremental build provenance.

Do not silently reinterpret older persisted indexes as compatible.

Avoid duplicating large source text or vector structures unnecessarily.

Measure any additional metadata storage.

## 13. Index lifecycle and operating modes

Preserve existing supported startup and persistence behavior.

Add an explicit incremental indexing operation or configuration mode consistent with the current architecture.

Document the exact implemented operating modes.

Potential modes include:

- Complete rebuild.
- Compatible persisted-index load.
- Incremental update.
- Cache-only load.
- Read-only change-plan inspection.

Use existing command and configuration conventions wherever possible.

Do not introduce overlapping or ambiguous options.

The normal synthetic demonstration must remain unchanged.

Directory indexing must not silently publish partially updated indexes.

Make fallback behavior explicit and observable.

An incompatible or corrupt previous index must not be used as a source of reusable embeddings.

## 14. Safe publication and failure handling

Preserve existing atomic publication and integrity guarantees.

Construct the candidate index independently of the currently valid index.

Validate the candidate before publication.

Investigate and test:

- Interrupted document processing.
- Failed embedding generation.
- Invalid source document.
- Corrupt previous index.
- Incompatible previous index.
- Failed serialization.
- Failed integrity validation.
- Failed publication.
- Concurrent build attempts.
- Source changes during indexing.

Prevent publication of an index that represents an inconsistent source snapshot.

Use an appropriate source revalidation strategy before publication.

Preserve the previous valid index when an update fails, consistent with existing lifecycle guarantees.

Do not claim guarantees beyond the implemented and tested behavior.

Document platform-specific limitations.

## 15. Source changes during indexing

Establish a defined policy for source mutations during an incremental update.

Investigate:

- A document modified after initial fingerprinting.
- A document deleted during processing.
- A document added during processing.
- A document renamed during processing.
- A collection changed before publication.

The published index must correspond to an identifiable validated source state.

Where consistency cannot be established, reject publication and report the reason.

Do not introduce filesystem watchers or continuous synchronization.

Provide deterministic tests using controlled mutation scenarios where practical.

## 16. API and frontend observability

Extend the existing information API to expose appropriate indexing metadata.

Include, where applicable:

- Last successful index operation.
- Index build or load mode.
- Source document count.
- Passage count.
- Added document count.
- Modified document count.
- Deleted document count.
- Renamed document count.
- Unchanged document count.
- Reused embedding count.
- Generated embedding count.
- Embedding reuse percentage.
- Indexing duration.
- Compatibility or fallback reason.

Distinguish current index state from the statistics of the operation that produced it.

Do not present historical build statistics as current runtime activity.

Update the frontend to display concise indexing information.

Keep the existing search interface and retrieval-input inspection functionality intact.

Do not add administrative authentication, remote indexing controls or a complex management interface.

## 17. Standalone educational example

Create:

`backend/examples/simple_incremental_index.rs`

The example should illustrate incremental indexing concepts using a small public document collection.

Demonstrate:

1. Constructing an initial document catalog.
2. Computing document fingerprints.
3. Modifying a document.
4. Adding a document.
5. Deleting a document.
6. Comparing previous and current document catalogs.
7. Producing a change plan.
8. Identifying reusable and non-reusable work.
9. Constructing the updated logical collection.

Keep this example understandable without requiring the complete application architecture.

Clearly distinguish simplified educational behavior from production-quality persistence and validation.

Include a complete executable example rather than isolated code fragments.

## 18. Public incremental evaluation dataset

Create:

`datasets/incremental-indexing/`

Provide a deterministic public fictional manufacturing document collection suitable for controlled incremental indexing experiments.

Include:

- Initial source documents.
- Deterministic mutation definitions.
- Expected document change classifications.
- Expected source identities.
- Expected passage membership where practical.
- Search queries.
- Exact-identifier queries.
- Expected source relevance.
- Procedural source-span annotations where useful.

Include documents containing:

- Repeated headings.
- Short trailing passages.
- Exact technical identifiers.
- Shared terminology.
- Similar document content.
- Identical content under different document identities.
- Nested heading hierarchies.

Freeze the mutation definitions and relevance labels before evaluating candidate performance.

Preserve all existing historical datasets.

Use temporary isolated source copies during mutation experiments.

Do not modify the committed baseline collection during benchmark execution.

## 19. Controlled experimental scenarios

Evaluate at least the following scenarios:

| Scenario | Source change |
|---|---|
| S0 | No changes |
| S1 | One document added |
| S2 | One document modified |
| S3 | One document deleted |
| S4 | One document renamed |
| S5 | Mixed additions, modifications and deletions |
| S6 | Approximately 1% of documents modified |
| S7 | Approximately 5% modified |
| S8 | Approximately 10% modified |
| S9 | Approximately 25% modified |
| S10 | Approximately 50% modified |
| S11 | All documents modified |
| S12 | Incompatible processing configuration |
| S13 | Corrupt or incomplete previous index |

Use a sufficiently large deterministic generated collection for percentage-based experiments.

Avoid unnecessarily expensive benchmark sizes.

Document actual document counts and actual change percentages.

Include representative configuration changes involving:

- Chunking strategy.
- Chunk size.
- Tail balancing.
- Semantic context policy.
- BM25 context policy.
- Model or tokenizer compatibility metadata.

Distinguish actual model-change experiments from compatibility metadata tests.

Use at least:

- The established directory baseline configuration.
- A Phase 13 contextual enrichment configuration.

A full factorial comparison is not required.

Explain the selected experimental matrix.

## 20. Full-rebuild comparison

For every applicable incremental scenario, construct an independent complete rebuild from the resulting source collection.

Compare:

- Document catalog.
- Passage membership.
- Passage ordering.
- Source text.
- Source provenance.
- Semantic input.
- BM25 input.
- Context metadata.
- Embedding dimensions.
- Embedding values.
- Semantic rankings.
- BM25 rankings.
- Hybrid rankings.
- Exact-identifier results.
- Procedural retrieval results.

Use existing numerical tolerances where appropriate.

Investigate any difference before accepting the incremental result.

Do not weaken existing tolerances simply to make a test pass.

If a difference is legitimate, document its cause and determine whether it affects retrieval correctness.

A scenario with unresolved correctness differences must not be reported as a successful optimization.

## 21. Performance benchmark harness

Create:

`backend/examples/evaluate_incremental_indexing.rs`

Produce:

`benchmarks/chapter-14-incremental-indexing.json`

The benchmark artifact shall include:

- Tested Git revision.
- Working-tree state.
- Hardware and software environment.
- Model identity and revision.
- Tokenizer identity.
- Dataset identity.
- Source fingerprints.
- Processing configuration.
- Scenario definitions.
- Document counts.
- Passage counts.
- Actual change percentages.
- Change classification results.
- Embedding reuse counts.
- Embedding generation counts.
- Lexical reconstruction measurements.
- Complete rebuild timings.
- Incremental update timings.
- Persistent index sizes.
- Additional metadata storage.
- Correctness comparison results.
- Failure and fallback results.

Record timing stages for:

- Source discovery.
- Source reading.
- Fingerprinting.
- Change planning.
- Previous-index loading.
- Compatibility validation.
- Passage generation.
- Embedding generation.
- Embedding reuse.
- BM25 reconstruction.
- Candidate validation.
- Serialization.
- Publication.
- Total operation time.

Only report independently measured stages.

Do not fabricate unavailable measurements.

## 22. Performance methodology

Measure complete rebuilding and incremental updating under comparable conditions.

Separate:

- Process startup time.
- Model initialization time.
- Source preparation time.
- Index construction time.
- Index update time.
- Index publication time.
- Query execution time, if separately measured.

Use repeated measurements where practical.

Record:

- Individual samples.
- Median.
- Minimum.
- Maximum.
- Number of repetitions.
- Known workload interference.

Do not confuse filesystem-cache effects with application-level computational reuse.

Do not compare an incremental operation that excludes validation with a full rebuild that includes validation without clearly disclosing the difference.

Calculate:

- Absolute time saved.
- Relative time reduction.
- Speedup ratio.
- Embedding reuse percentage.
- Storage overhead.
- Processing time per changed document.

Use unrounded measurements for calculations.

Do not claim statistical significance without appropriate analysis.

## 23. Performance crossover analysis

Investigate the relationship between changed-document percentage and incremental indexing performance.

Determine whether there is a measured crossover point at which a complete rebuild becomes equally fast or faster.

Consider:

- Previous-index loading overhead.
- Source fingerprinting overhead.
- Compatibility validation.
- Document change planning.
- Embedding reuse.
- BM25 reconstruction.
- Serialization.
- Candidate integrity validation.

Include a comparison table for every evaluated change percentage.

If no crossover occurs in the measured range, report that result.

Do not invent a threshold.

Do not automatically implement an adaptive rebuild threshold based solely on a small experimental collection.

Any future automatic selection policy should be justified by broader evidence.

## 24. Optional real-world acceptance

Where the previously approved private development collection documentation collection is available, conduct a limited read-only real-world acceptance experiment.

Do not modify the original source tree.

Use an isolated temporary copy or another safe isolated mutation mechanism.

Evaluate:

1. Unchanged persisted collection.
2. One modified document.
3. One added document.
4. One deleted document.
5. A small mixed change set.

Use the previously established private query acceptance suite where applicable.

Compare incremental results with an independent complete rebuild.

Verify:

- Source identity.
- Document and passage counts.
- Query ranking parity.
- Identifier correctness.
- Source provenance.
- Embedding reuse.
- Update performance.

Avoid repeatedly rebuilding the full private collection unnecessarily.

Plan the acceptance workload to balance research value and computational cost.

If private acceptance cannot be performed safely or within reasonable resource limits, document the limitation.

Do not publish:

- Private document text.
- Private query text.
- Document titles.
- Filenames.
- Relative source paths.
- Absolute source paths.
- Private source identifiers not already approved for publication.

Publish sanitized aggregate evidence only.

Clearly distinguish private exploratory acceptance from publicly reproducible experiments.

## 25. Automated tests

Add comprehensive tests covering:

### Document identity and planning

- Unchanged documents.
- Added documents.
- Modified documents.
- Deleted documents.
- Renamed documents.
- Ambiguous rename detection.
- Duplicate content under distinct identities.
- Deterministic ordering.
- Content changes with unchanged file size.
- Content changes with unchanged modification timestamp.

### Semantic reuse

- Compatible embedding reuse.
- Incompatible model identity.
- Incompatible tokenizer identity.
- Changed chunking settings.
- Changed tail-balancing settings.
- Changed semantic context settings.
- Changed semantic input.
- Invalid embedding dimensions.
- Corrupt persisted embeddings.

### Lexical and hybrid correctness

- Added-document global statistics.
- Deleted-document global statistics.
- Modified-document term frequencies.
- Average indexed text length changes.
- Semantic and BM25 passage membership parity.
- Hybrid ranking parity.
- Exact-identifier correctness.
- Context-only identifier diagnostics.

### Persistence and publication

- Successful incremental update.
- No-change operation.
- Unsupported schema.
- Corrupt previous index.
- Failed candidate validation.
- Interrupted update.
- Source mutation during indexing.
- Failed publication.
- Preservation of previous valid index.
- Concurrent operation handling consistent with existing guarantees.

### API and frontend

- Index operation metadata.
- Change classification counts.
- Embedding reuse counts.
- Correct display of historical operation statistics.
- Compatibility and fallback reporting.
- Existing search functionality.

Include negative tests demonstrating that unsafe reuse is rejected.

## 26. Historical regression verification

Reproduce existing deterministic benchmark results where applicable.

Preserve:

- Phase 9 hybrid retrieval results.
- Phase 11 chunking results.
- Phase 12 persistence correctness.
- Phase 13 contextual enrichment results.
- Existing exact-identifier behavior.
- Existing source provenance behavior.
- Existing synthetic demonstration.

Do not overwrite historical benchmark artifacts.

Compare timing-independent metrics and retrieval results separately from timings.

Document expected schema-related storage differences.

Do not treat new serialization metadata as a retrieval regression unless it changes relevant behavior.

Investigate unexpected differences.

## 27. Implementation tutorial

Create:

`docs/14-incremental-document-indexing.md`

The guide must be understandable to a developer who has not used AI to build the project.

Include:

1. Learning objectives.
2. Why incremental indexing matters.
3. Difference between persistence and incremental indexing.
4. Document identity and content fingerprints.
5. Standalone educational example.
6. Complete executable example commands.
7. Change classification.
8. Incremental planning architecture.
9. Semantic embedding reuse.
10. BM25 global-statistic reconstruction.
11. Hybrid retrieval correctness.
12. Deterministic index reconstruction.
13. Persistent schema changes.
14. Safe publication.
15. Failure handling.
16. API and frontend observability.
17. Controlled experimental methodology.
18. Benchmark execution.
19. Performance results.
20. Retrieval correctness results.
21. Real-world acceptance results where available.
22. Limitations.
23. Troubleshooting.
24. Reader exercises.
25. Future research.

Include relevant code excerpts and explain their relationship to the complete implementation.

Provide actual executable commands rather than pseudocode-only instructions.

Explain why each important architectural decision was made.

## 28. Educational diagrams

Include diagrams illustrating:

### Complete rebuild

Source collection → chunking → embedding generation → BM25 construction → validation → publication.

### Incremental update

Current source collection → document fingerprints → change plan → reused and regenerated passages/embeddings → BM25 reconstruction → validation → publication.

### Compatibility decision

Previous index → integrity check → compatibility check → document change detection → load, incremental update or full rebuild.

### BM25 global statistics

Illustrate how adding or removing one document can change the lexical scores of unchanged documents.

### Failure recovery

Show how an unsuccessful candidate update preserves the previous valid index.

Keep diagrams consistent with the actual implementation.

## 29. Reader exercises

Include practical exercises:

1. Build an initial persistent directory index.
2. Inspect its document fingerprints.
3. Run a no-change incremental plan.
4. Modify one document.
5. Inspect the change classification.
6. Measure embedding reuse.
7. Compare incremental indexing with a complete rebuild.
8. Add a document containing a shared technical term.
9. Observe changes in BM25 scoring.
10. Delete a document and verify that it no longer appears.
11. Rename a document and inspect the reuse decision.
12. Change a contextual enrichment setting.
13. Observe compatibility invalidation.
14. Corrupt an isolated test index and verify safe rejection.
15. Compare performance across several change percentages.
16. Investigate the storage cost of document-level metadata.
17. Propose a finer-grained passage reuse strategy.

Explain what each exercise investigates.

Do not prescribe unsupported expected performance results.

## 30. Documentation integration

Update:

- Root README.
- Tutorial index.
- Architecture documentation.
- Implementation documentation.
- Benchmark methodology.
- docs/RUN-AND-TEST.md.
- Relevant persistence documentation.
- Relevant contextual enrichment documentation.

Preserve existing historical explanations and research findings.

Clearly distinguish:

- Phase 12 persistence.
- Phase 13 contextual enrichment.
- Phase 14 incremental indexing.

Add links to the new guide, examples, dataset and benchmark artifact.

Maintain the three complementary learning paths.

Preserve the complete Phase 14 prompt at:

`prompts/14-incremental-document-indexing.md`

Do not create the Phase 14A white paper yet.

## 31. Acceptance criteria

Phase 14 is complete only when:

- Document-level change detection is deterministic.
- Unchanged compatible embeddings can be reused.
- Added documents are correctly indexed.
- Modified documents are correctly regenerated.
- Deleted documents are removed.
- Renamed documents are handled safely.
- Incompatible configurations prevent unsafe reuse.
- Corrupt indexes prevent unsafe reuse.
- BM25 global statistics are correct.
- Hybrid retrieval remains correct.
- Source provenance is preserved.
- Incremental results match independent complete rebuilds within established tolerances.
- Failed updates do not publish invalid indexes.
- Performance measurements are reproducible.
- Negative results are documented.
- Historical retrieval behavior remains intact.
- The educational example is executable.
- The implementation guide is complete.
- Existing and new tests pass.

A performance improvement is not required for every scenario.

Correctness and accurate reporting are mandatory.

## 32. Final verification

Run:

- cargo fmt --check.
- Clippy with -D warnings.
- Complete Rust test suite.
- Focused incremental indexing tests.
- Persistence tests.
- Contextual enrichment tests.
- Historical regression checks.
- Public incremental benchmark harness.
- Frontend typecheck.
- Frontend lint.
- Frontend production build.
- Frontend fixture and unit tests.
- Real-backend integration tests.
- Repository Markdown link validation.
- Private-data leakage checks where applicable.

Verify all documented commands.

Generate final benchmark evidence from an identified clean tested revision.

If subsequent documentation commits change HEAD, clearly identify the benchmark's tested revision.

Do not misrepresent dirty-worktree benchmark evidence as clean.

## 33. Restore the normal demonstration

After all experiments:

- Remove temporary experimental source copies.
- Remove temporary experimental worktrees.
- Preserve committed research evidence.
- Preserve valid existing indexes.
- Restore the normal synthetic application.

Verify:

- Backend: 127.0.0.1:8080.
- Frontend: 127.0.0.1:3000.
- 48 synthetic documents.
- 48 synthetic passages.
- Fixed-token chunking, 128 tokens and 16 overlap.
- Tail balancing disabled.
- Contextual enrichment disabled.
- Existing default demonstration behavior unchanged.
- Backend health endpoint succeeds.
- Frontend loads successfully.

Do not change the default directory retrieval configuration.

## 34. Completion report

Commit the implementation, tests, examples, datasets, benchmark artifacts and documentation.

Report:

### Revisions

- Starting revision.
- Implementation revision.
- Benchmark tested revision.
- Final documentation revision.
- Current HEAD.
- Working-tree status.

### Implementation

- Files created and modified.
- Change detection architecture.
- Embedding reuse strategy.
- BM25 reconstruction strategy.
- Persistence schema changes.
- Compatibility rules.
- Failure recovery behavior.
- API and frontend changes.

### Experimental results

For each scenario, report:

- Document count.
- Changed document count.
- Change percentage.
- Passage count.
- Embeddings reused.
- Embeddings generated.
- Reuse percentage.
- Complete rebuild time.
- Incremental update time.
- Speedup ratio.
- Retrieval parity.
- Storage overhead.

### Correctness

- Semantic retrieval parity.
- BM25 retrieval parity.
- Hybrid ranking parity.
- Exact-identifier parity.
- Source provenance parity.
- Failure handling results.
- Historical regression results.

### Verification

- Test counts.
- Commands executed.
- Benchmark artifacts.
- Documentation verification.
- Demonstration restoration.

### Research findings

- Most effective reuse scenarios.
- Least effective reuse scenarios.
- Measured performance crossover, if any.
- Unexpected results.
- Negative findings.
- Remaining limitations.
- Recommended future research.

## 35. Constraints

- Preserve the existing application architecture.
- Prefer simple, understandable implementations.
- Correctness before performance.
- Do not change retrieval algorithms.
- Do not change relevance labels after evaluation.
- Do not change default demonstration behavior.
- Do not change default directory retrieval configuration.
- Do not overwrite historical benchmark artifacts.
- Do not fabricate experimental evidence.
- Do not conceal negative findings.
- Do not publish private source information.
- Do not introduce unnecessary dependencies.
- Do not expand into continuous indexing or filesystem watching.
- Do not begin Phase 14A.
- Do not begin Phase 15.
- Do not push without explicit approval.

Stop after completing Phase 14.
