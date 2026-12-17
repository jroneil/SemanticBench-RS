# SemanticBench-RS — Phase 14A: Incremental Indexing Research White Paper

> **Sanitization note.** Historical private-collection references in this prompt use anonymous
> labels (`PRIVATE-Q###`, `PRIVATE-SOURCE-###`, `PRIVATE-ID-###`). Private source paths,
> query text, section headings and business-specific descriptions are not published; the
> private collection is not distributed. All measured counts and conclusions are preserved.

## 1. Objective

Produce a comprehensive, technically accurate and reproducible research white paper based on the completed Phase 14 incremental document indexing implementation and experimental results.

Create:

`docs/whitepapers/05-incremental-indexing.md`

Title:

**Beyond Full Rebuilds: Incremental Indexing, Computational Reuse and Retrieval Correctness in Local Information Retrieval**

Subtitle:

*A Reproducible Experimental Study Using Rust, Hugging Face and Candle*

This paper is the fifth numbered experimental research paper in the SemanticBench-RS research collection.

It must explain how deterministic software engineering can reduce repeated neural-network inference while preserving retrieval correctness, document provenance and index integrity.

This is a research documentation phase. Do not introduce application features or change application behavior.

## 2. Establish the authoritative evidence

Read:

- AGENTS.md
- README.md
- `docs/14-incremental-document-indexing.md`
- `prompts/14-incremental-document-indexing.md`
- `benchmarks/chapter-14-incremental-indexing.json`
- All Phase 14 supporting benchmark artifacts.
- `backend/src/incremental.rs`
- `backend/src/directory_index.rs`
- `backend/src/source.rs`
- `backend/tests/incremental.rs`
- `backend/examples/simple_incremental_index.rs`
- `backend/examples/evaluate_incremental_indexing.rs`
- `datasets/incremental-indexing/`
- Relevant API and frontend implementation.
- Existing persistence and contextual enrichment white papers.
- Benchmark methodology documentation.
- RUN-AND-TEST.md.
- Relevant Git history.

Expected Phase 14 revisions:

- Starting revision: `45be81b7ab572656371116843d3e798c8c8df472`
- Implementation revision: `400dd96a938a706e64b30d5742788acdba23451f`
- Benchmark tested revision: `400dd96a938a706e64b30d5742788acdba23451f`
- Final documentation revision: `7f44f29e22a5e07efaadd594618a2113e09e01fa`

Verify these revisions against the repository.

Record the actual starting revision for Phase 14A.

The committed clean benchmark artifact is the authoritative source for experimental measurements.

If the completion report, implementation guide and benchmark artifact disagree, investigate the discrepancy and document the correction.

Do not silently reconcile contradictory evidence.

## 3. Research questions

Organize the paper around the following research questions:

1. Can local semantic indexes be updated without repeating inference for unchanged documents?
2. Under what conditions can existing embeddings safely be reused?
3. Does incremental indexing preserve the retrieval results of an independent complete rebuild?
4. How does the percentage of modified documents affect computational reuse and execution time?
5. What happens when documents are added, deleted, renamed or modified?
6. How do contextual enrichment and document provenance affect embedding reuse?
7. Why must BM25 collection statistics be reconstructed when the underlying collection changes?
8. What storage and validation costs accompany incremental indexing?
9. Under what measured conditions does incremental indexing become less advantageous than a complete rebuild?
10. How can incompatible, corrupt or changing source state be handled without publishing an invalid index?

Answer these questions using actual implementation and experimental evidence.

## 4. Abstract

Write a concise research abstract covering:

- The computational cost of repeated embedding inference.
- The proposed document-level incremental indexing approach.
- Conservative reuse and compatibility validation.
- Independent complete-rebuild comparison.
- The 15 experimental scenarios.
- Measured performance improvements.
- Correctness results.
- Storage overhead.
- Negative findings and limitations.

Do not claim universal performance improvements or mathematical equivalence beyond the tested conditions.

## 5. Introduction

Explain why document collections change over time.

Examples include:

- Manufacturing procedures being revised.
- New inspection instructions being added.
- Obsolete policies being removed.
- Documents being renamed or reorganized.
- Technical documentation being expanded.
- Knowledge repositories receiving regular updates.

Explain why rebuilding every embedding after a small source change can be computationally inefficient.

Distinguish:

- Initial index construction.
- Loading a compatible persisted index.
- Complete index reconstruction.
- Incremental index updates.
- Query-time retrieval.

Relate this research to the earlier SemanticBench-RS papers on persistence and contextual enrichment.

## 6. Technical background

Explain the following concepts in accessible technical language:

- Pretrained embedding models.
- Transformer inference.
- Document embeddings.
- Query embeddings.
- Semantic similarity.
- BM25 lexical retrieval.
- Hybrid retrieval.
- Document chunking.
- Persistent indexes.
- Content fingerprints.
- Cache invalidation.
- Deterministic data processing.

Explain why embedding generation is typically more computationally expensive than comparing fingerprints or reconstructing small lexical indexes in the tested application.

Do not generalize the relative costs to all hardware, models or corpus sizes.

Include an architecture diagram distinguishing neural-network inference from deterministic processing.

## 7. The complete-rebuild baseline

Describe the complete-rebuild process implemented before Phase 14.

Explain the stages:

1. Discover source documents.
2. Load and normalize document content.
3. Construct passages.
4. Apply configured contextual enrichment.
5. Generate embeddings.
6. Construct the semantic index.
7. Construct the BM25 index.
8. Validate index consistency.
9. Persist the completed index.
10. Publish the selected index.

Verify the actual ordering and implementation details against the source code.

Explain which operations must be repeated when no reusable state is available.

Use the complete rebuild as the correctness reference for incremental experiments.

## 8. Incremental indexing architecture

Describe the actual Phase 14 architecture.

Explain:

- The document catalog.
- Path-derived document identity.
- SHA-256 content identity.
- Processing configuration compatibility.
- Previous-index selection.
- Change planning.
- Reusable passage selection.
- Embedding reuse.
- New embedding generation.
- BM25 reconstruction.
- Candidate validation.
- Source snapshot revalidation.
- Atomic publication.
- Failure handling.

Include a diagram comparing the complete-rebuild and incremental-update pipelines.

Clearly identify which operations require model inference and which do not.

Explain why the implementation retains document-level rather than passage-level reuse for modified documents.

## 9. Document identity and content identity

Explain why document identity and content identity are separate concepts.

Describe the actual use of:

- Relative source paths.
- Path-derived document IDs.
- SHA-256 content fingerprints.
- Passage identities.
- Source provenance.
- Semantic input identity.

Explain why two documents containing identical text must remain distinct when they originate from different paths.

Discuss how this design preserves provenance and avoids incorrectly merging independent source documents.

Use actual public fixture examples where possible.

Do not use private source content.

## 10. Change classification

Describe how the implementation classifies documents as:

- Unchanged.
- Added.
- Modified.
- Deleted.
- Renamed.
- Incompatible with previous processing state.

Verify the actual terminology used by the implementation.

Explain how each classification affects:

- Passage reuse.
- Passage reconstruction.
- Embedding reuse.
- Embedding generation.
- Document identity.
- Provenance.
- Index membership.

Include a decision table.

Explain why ambiguous duplicate-content renames are conservatively handled as deletion and addition rather than assuming a unique rename relationship.

## 11. Safe embedding reuse

Explain the conditions required for safe embedding reuse.

Investigate the actual implementation checks for:

- Model identity.
- Model revision.
- Tokenizer identity.
- Processing configuration.
- Chunking configuration.
- Contextual enrichment.
- Semantic input identity.
- Persistence schema.
- Document identity and provenance.

Explain why identical source text alone is insufficient when the effective semantic input changes.

Include an example where a renamed document retains an identical semantic input and can reuse its embedding.

Include a separate example where a changed title or contextual input prevents reuse.

Use the actual Phase 14 tests as supporting evidence.

Do not claim that arbitrary embeddings can be reused across models or incompatible processing configurations.

## 12. BM25 and global collection statistics

Explain why BM25 is different from independent neural embedding generation.

Discuss:

- Document frequency.
- Collection size.
- Average passage length.
- Inverse document frequency.
- Term frequency.
- Global collection statistics.

Explain why adding or deleting documents can affect the scores of otherwise unchanged passages.

Describe the actual Phase 14 decision to reconstruct BM25 from the complete current passage collection.

Clearly state:

**Phase 14 implements incremental semantic embedding reuse, not a fully incremental BM25 indexing algorithm.**

Explain why reconstructing the lexical index is a conservative correctness decision.

Include a small illustrative example showing how changing a collection can alter lexical scoring.

Label illustrative examples separately from measured experimental results.

## 13. Persistence schema evolution

Explain the relationship between:

- Phase 12 persistence.
- Phase 13 contextual enrichment persistence.
- Phase 14 schema-3 persistence.

Describe the actual schema-3 additions, including:

- `document_catalog.json`
- Persisted build-operation metadata.
- Document content fingerprints.
- Compatibility information.
- Reuse evidence.

Explain that schema-2 indexes remain readable where supported but are not accepted as incremental reuse evidence.

Distinguish readable persistence from reusable persistence.

Describe the storage and compatibility implications of maintaining previous index entries.

Do not claim automatic migration or compatibility behavior that is not implemented.

## 14. Operational modes and read-only planning

Explain the actual behavior of supported directory index modes.

Pay particular attention to:

- Automatic compatible-index loading or complete rebuilding.
- Explicit complete rebuild.
- Cache-only operation where supported.
- Explicit incremental indexing.
- Read-only index planning.

Document the actual supported commands and environment variables.

Explain that:

`DIRECTORY_INDEX_MODE=incremental`

explicitly requests incremental indexing.

Explain that the read-only planning operation does not load the model and does not publish an index.

Verify this behavior against the implementation.

Explain why planning before expensive computation is useful.

Do not imply that automatic mode performs incremental indexing if it does not.

## 15. Candidate validation and publication safety

Describe the index publication lifecycle.

Explain how the implementation:

- Constructs a candidate index.
- Validates its consistency.
- Revalidates the source snapshot.
- Rejects detected source mutations.
- Preserves the previous current pointer on failure.
- Publishes a valid completed candidate.

Include a state-transition or sequence diagram.

Distinguish:

- Atomic index publication.
- Source snapshot revalidation.
- Full filesystem snapshot isolation.

Do not claim that source revalidation eliminates every possible filesystem race.

Explicitly document the absence of filesystem snapshot isolation and any other relevant concurrency limitations.

## 16. Experimental methodology

Describe the actual public experimental datasets and mutations.

Include:

- The 20-document base fixture.
- The generated 100-document collection.
- Document additions.
- Document modifications.
- Document deletions.
- Document renames.
- Mixed changes.
- Contextual enrichment.
- Incompatible configuration.
- Corrupt persistence candidates.
- Frozen query collections.
- Expected document catalogs and passages.

Explain how each incremental result is compared with an independent complete rebuild.

Document:

- Tested Git revision.
- Working-tree status.
- Model identity.
- Tokenizer identity.
- Processing configuration.
- Hardware and operating environment where recorded.
- Timing boundaries.
- Repetition counts.
- Numerical tolerances.
- Correctness comparison rules.

Distinguish measured in-process library execution from process startup.

Phase 12 remains the process-readiness reference.

Do not invent missing environmental information.

## 17. Experimental scenario definitions

Provide a complete table of the 15 Phase 14 scenarios.

Include:

- S0: No changes.
- S1: Addition.
- S2: Modification.
- S3: Deletion.
- S4: Rename.
- S5: Mixed changes.
- S6: 1% modified.
- S7: 5% modified.
- S8: 10% modified.
- S9: 25% modified.
- S10: 50% modified.
- S11: 100% modified.
- S12: Incompatible configuration fallback.
- S13: Corrupt candidate fallback.
- C1: Contextual enrichment modification.

For each scenario, document:

- Previous document count.
- Current document count.
- Changed document count.
- Passage count.
- Embeddings reused.
- Embeddings generated.
- Reuse percentage.
- Complete rebuild time.
- Incremental update time.
- Speedup.
- Correctness result.
- Number of timing samples.

Verify all values against the committed benchmark artifact.

## 18. Experimental performance results

The Phase 14 completion report contains the following preliminary transcription of the committed results:

| Scenario | Complete ms | Incremental ms | Speedup |
|---|---:|---:|---:|
| S0 | 779.71 | 99.23 | 7.86× |
| S1 | 855.16 | 195.65 | 4.37× |
| S2 | 811.12 | 216.06 | 3.75× |
| S3 | 792.58 | 102.84 | 7.71× |
| S4 | 791.60 | 118.68 | 6.67× |
| S5 | 874.04 | 240.63 | 3.63× |
| S6 | 1578.13 | 211.91 | 7.45× |
| S7 | 1738.38 | 304.37 | 5.71× |
| S8 | 1763.23 | 453.64 | 3.89× |
| S9 | 1900.93 | 864.81 | 2.20× |
| S10 | 2149.22 | 1527.26 | 1.41× |
| S11 | 2738.52 | 2840.75 | 0.96× |
| S12 | 869.15 | 946.70 | 0.92× |
| S13 | 805.49 | 882.48 | 0.91× |
| C1 | 897.97 | 196.78 | 4.56× |

Verify every value against the raw artifact before publication.

Use the committed artifact rather than this prompt as the authoritative evidence.

Discuss:

- No-change performance.
- Addition and modification costs.
- Deletion without new embedding generation.
- Rename-only reuse.
- Mixed document changes.
- Contextual enrichment costs.
- Incompatible and corrupt candidate overhead.

Do not combine measurements from different collections as though they represent identical workloads.

## 19. Modification rate and computational reuse

Analyze the 100-document generated collection separately.

Expected reported results:

| Documents modified | Embeddings reused | Embeddings generated | Reuse | Speedup |
|---:|---:|---:|---:|---:|
| 1% | 99 | 2 | 98.02% | 7.45× |
| 5% | 95 | 10 | 90.48% | 5.71× |
| 10% | 90 | 20 | 81.82% | 3.89× |
| 25% | 75 | 50 | 60.00% | 2.20× |
| 50% | 50 | 100 | 33.33% | 1.41× |
| 100% | 0 | 200 | 0.00% | 0.96× |

Verify these values against the artifact.

Explain why the percentage of modified documents differs from the percentage of regenerated embeddings.

Discuss how modified documents can produce additional passages.

Distinguish:

- Document reuse.
- Passage reuse.
- Embedding reuse.
- Avoided neural-network inference.
- Overall execution-time improvement.

Do not equate a 98% embedding reuse rate with a 98% reduction in total processing time.

## 20. Diminishing returns and crossover behavior

Analyze how the incremental indexing advantage declines as modification rates increase.

Explain that:

- At 50% document modification, incremental indexing remained faster in the measured experiment.
- At 100% modification, complete rebuilding was slightly faster.
- The exact crossover threshold was not measured.
- No adaptive rebuild threshold was implemented.

Do not describe 100% modification as the exact crossover point.

Explain the additional costs associated with incremental processing:

- Loading previous state.
- Validating previous state.
- Computing document changes.
- Checking compatibility.
- Reconstructing current indexes.
- Publishing a new candidate.

Discuss why a complete rebuild can become preferable when little or no reusable state remains.

Identify adaptive rebuild selection as future research rather than an implemented feature.

## 21. Retrieval correctness

Explain the independent complete-rebuild comparison.

Verify and report the actual results for:

- Document catalog membership.
- Passage membership.
- Passage identity.
- Source provenance.
- Semantic input.
- BM25 input.
- Embedding values.
- Semantic rankings.
- BM25 rankings.
- Hybrid rankings.
- Retrieval scores.
- Exact-identifier outcomes.

Expected completion results:

- All 15 scenarios reported `correctness.all_equal: true`.
- Maximum embedding difference was approximately `1.1269e-7`.
- The configured embedding tolerance was `1e-5`.

Verify the actual numerical tolerances and comparison rules.

Explain the difference between:

- Exact structural equality.
- Numerical equality within tolerance.
- Equivalent tested rankings.
- Real-world relevance.

Do not claim byte-identical embeddings if the comparison permits numerical differences.

Do not claim that complete-rebuild equivalence establishes perfect search relevance.

## 22. Failure handling and conservative fallback

Analyze the incompatible-configuration and corrupt-candidate scenarios.

Explain:

- Why the previous state was rejected.
- How the fallback was selected.
- Why a complete rebuild was necessary.
- Why the fallback was slower than directly requesting a complete rebuild.
- How the application reports the operation.
- What evidence remains available for diagnosis.

Discuss the source-mutation rejection test.

Explain how rejecting unsafe reuse preserves correctness at the expense of additional computation.

Include the negative findings rather than presenting only successful reuse scenarios.

## 23. Storage overhead and cache growth

Analyze the actual persisted index sizes.

Expected reported values:

- 20-document base index: 181,850 bytes.
- 20-document catalog: 6,362 bytes.
- 100-document complete index: 359,874 bytes.
- 100-document catalog: 29,995 bytes.
- S1 incremental cache: 367,327 bytes.
- S1 complete rebuild: 185,143 bytes.
- S11 incremental cache: 962,433 bytes.
- S11 complete rebuild: 604,823 bytes.

Verify the exact meanings and values against the artifact.

Distinguish:

- Selected index entry size.
- Previous index entry size.
- Document catalog size.
- Total cache size.
- Corrupt retained entry size.

Explain why retaining previous entries increases total storage consumption.

Do not describe total cache growth as the overhead of the document catalog alone.

Discuss the absence of an implemented eviction or quota policy.

Explain that cache files may contain source document text and must be protected accordingly.

## 24. Where AI computation was avoided

Provide an accessible explanation of the relationship between incremental indexing and AI.

Explain that the pretrained embedding model remains unchanged.

The application avoids unnecessary neural-network inference by determining which existing embeddings remain valid.

Distinguish:

- AI inference.
- Deterministic content hashing.
- Document change classification.
- Cache compatibility validation.
- Embedding reuse.
- BM25 reconstruction.
- Index publication.

Use the actual measured embedding reuse results.

Include a clearly labeled hypothetical larger-document example if useful.

Do not extrapolate measured execution-time speedups to untested collection sizes.

Explain why improving an AI-powered application does not necessarily require changing, retraining or replacing the AI model.

## 25. Relationship to earlier research

Connect Phase 14 to the earlier white papers.

Explain the progression:

- Numerical inference verification.
- Semantic retrieval and paraphrase sensitivity.
- Document structure and chunking.
- Index persistence and startup performance.
- Contextual enrichment and passage balancing.
- Incremental indexing and computational reuse.

Explain that each phase improves a different part of the information retrieval system.

Distinguish the Phase 12 warm-start optimization from the Phase 14 incremental-update optimization.

Do not multiply performance improvements from separate experiments to produce an unsupported combined speedup.

Reference the actual existing paper titles and filenames.

## 26. Historical regression verification

Review the Phase 14 historical regression evidence.

Expected results:

- Phase 9 reproduced with zero non-timing differences.
- Phase 11 reproduced with the five previously documented 47-byte semantic-index representation differences.
- Historical benchmark artifacts remained unchanged.

Verify the actual evidence.

Explain the origin of the known SHA-256 representation differences.

Distinguish representation changes from retrieval changes.

Do not overwrite historical benchmark artifacts.

## 27. Reproducibility

Provide complete, verified instructions for reproducing the public Phase 14 experiments.

Include:

- Required repository revision.
- Required software.
- Model preparation.
- Hugging Face cache preparation.
- Offline execution configuration.
- Rust dependency preparation.
- Example execution.
- Benchmark harness execution.
- Dataset location.
- Output artifact location.
- Correctness verification.
- Result interpretation.

Use actual executable commands from the repository.

Include instructions for running:

- The standalone incremental indexing example.
- The incremental indexing tests.
- The complete public incremental benchmark.
- Read-only index planning.
- Explicit incremental indexing.

Where historical reproduction requires an isolated Git worktree, provide verified instructions.

Do not overwrite the committed benchmark artifact during reproduction.

Write new measurements to a temporary location.

Explain that timing measurements are expected to vary.

Deterministic structural and correctness results should be compared according to the actual benchmark rules.

## 28. Threats to validity and limitations

Discuss the limitations of the experiments, including:

- Small authored public datasets.
- Generated modification workloads.
- One tested hardware environment where applicable.
- Limited model and tokenizer coverage.
- Limited timing repetitions.
- S0 and S2 repeated three times.
- Most other scenarios measured once.
- No statistical confidence intervals.
- In-process rather than process-startup timing.
- No Phase 14 private development collection acceptance rerun.
- No adaptive rebuild threshold.
- No passage-level reuse inside modified documents.
- No continuous filesystem watcher.
- No distributed indexing.
- No cache eviction or quota policy.
- No reader lease mechanism.
- No full filesystem snapshot isolation.
- No production-scale performance certification.

Verify these limitations against the actual implementation and evidence.

Do not claim that a private acceptance experiment occurred when it did not.

Discuss how the experimental design supports conclusions about tested correctness while limiting broader performance generalization.

## 29. Future research

Identify potential follow-up research without implementing it.

Possible topics include:

- Passage-level reuse inside modified documents.
- Adaptive complete-rebuild selection.
- Larger and independently authored document collections.
- Multiple embedding models.
- GPU inference.
- Incremental lexical indexing.
- Cache eviction and retention policies.
- Filesystem snapshot isolation.
- Background document monitoring.
- Concurrent readers and writers.
- Distributed indexing.
- Additional contextual enrichment configurations.
- Long-running document update workloads.

Explain the research questions each extension would address.

Do not add these items to the required release scope.

## 30. Reader exercises

Provide practical educational exercises that readers can perform using the existing implementation.

Include exercises such as:

1. Run the standalone incremental indexing example.
2. Build a public directory index.
3. Run an incremental update without changing any documents.
4. Add one document and inspect the operation metadata.
5. Modify one document and compare document and embedding reuse.
6. Delete a document and verify that it disappears from retrieval.
7. Rename a document without changing its semantic input.
8. Examine a contextual change that prevents embedding reuse.
9. Compare incremental results with a complete rebuild.
10. Inspect cache storage growth.
11. Run read-only change planning.
12. Analyze the modification-rate performance curve.
13. Explain why BM25 must account for collection-wide changes.
14. Propose an experiment for identifying the rebuild crossover threshold.

Provide expected observations.

Use isolated public fixture copies.

Do not require readers to modify the committed benchmark datasets or private documents.

## 31. Conclusion

Summarize the actual findings.

Emphasize:

- Safe reuse of unchanged embeddings.
- Conservative document identity handling.
- Independent complete-rebuild equivalence across tested scenarios.
- Significant measured improvements for small-change workloads.
- Diminishing benefits as more embeddings require regeneration.
- Additional costs associated with compatibility validation and retained cache state.
- Correctness-preserving fallback behavior.
- The continuing importance of deterministic software engineering in AI-powered applications.

The conclusion should communicate the following principle:

**The most efficient neural-network computation is often the computation that can safely be avoided.**

Qualify this principle with the requirement that reuse must preserve semantic input identity, compatibility and retrieval correctness.

## 32. Figures and charts

Create approximately seven to nine publication-quality SVG figures.

Use a reproducible chart-generation script under:

`docs/whitepapers/charts/`

Suggested script:

`generate_incremental_indexing_charts.py`

Suggested figures:

- Figure 05-1: Complete rebuild versus incremental indexing architecture.
- Figure 05-2: Document change classification and reuse decisions.
- Figure 05-3: Complete versus incremental execution time by scenario.
- Figure 05-4: Speedup versus percentage of modified documents.
- Figure 05-5: Embeddings reused versus embeddings generated.
- Figure 05-6: Persistence storage and cache growth.
- Figure 05-7: Candidate validation and publication lifecycle.
- Figure 05-8: Incompatible and corrupt candidate fallback overhead.
- Figure 05-9: Retrieval correctness and numerical tolerance summary.

Use actual benchmark values for measured charts.

Read benchmark data directly where practical.

Clearly distinguish measured data from explanatory architecture diagrams.

Include units, legends, captions and measurement context.

Do not smooth the modification-rate curve in a way that implies unmeasured results.

Do not invent an exact crossover threshold.

Ensure figures remain readable in GitHub Markdown.

Visually inspect every generated figure.

## 33. References and supporting evidence

Include appropriate references for:

- Transformer-based embedding models.
- Sentence embeddings.
- BM25.
- SHA-256.
- Content-addressed caching.
- Rust.
- Candle.
- Hugging Face.
- Relevant information retrieval evaluation methodology.
- Earlier SemanticBench-RS research papers.
- Public Phase 14 benchmark artifacts.

Verify reference titles and URLs.

Do not fabricate academic citations.

Clearly distinguish external technical references from original project research.

## 34. Update the white paper collection

Update:

`docs/whitepapers/README.md`

Register Paper 05 using its actual title and filename.

Include:

- Abstract or concise description.
- Related implementation phase.
- Related tutorial or implementation guide.
- Public benchmark artifact.
- Reproduction instructions.
- Research limitations.
- Recommended reading order.

Update relevant links in:

- Root README.md.
- tutorial/README.md.
- `docs/14-incremental-document-indexing.md`
- Benchmark methodology documentation.
- RUN-AND-TEST.md where appropriate.

Preserve historical publication chronology.

Do not claim Paper 00 is complete unless it actually exists and has been verified.

Do not perform the comprehensive Phase 14C tutorial reconciliation.

## 35. Research verification

Before publication:

1. Verify every experimental table against the committed benchmark artifact.
2. Recalculate reported speedups from authoritative measurements.
3. Verify embedding reuse percentages.
4. Verify document and passage counts.
5. Verify storage measurements.
6. Verify correctness comparisons and numerical tolerances.
7. Verify timing repetition counts.
8. Verify historical regression statements.
9. Verify the tested Git revision.
10. Verify the actual supported commands.
11. Verify source code references.
12. Verify all generated charts.
13. Verify all internal Markdown links.
14. Check for private-data leakage.
15. Review the complete Git diff.

Run the focused incremental indexing tests.

Run the public benchmark harness into a temporary artifact where practical.

Compare deterministic correctness results against the committed evidence.

Do not require identical timing measurements.

If a historical reproduction requires a separate worktree, use the actual tested revision and remove the temporary worktree afterward.

Run the existing application test suite as appropriate.

Record every verification actually performed.

Do not claim tests or reproduction steps were executed if they were not.

## 36. Preserve application state

Do not unnecessarily interrupt the normal demonstration.

If temporary verification requires restarting the application, restore:

- Backend on 127.0.0.1:8080.
- Frontend on 127.0.0.1:3000.
- Synthetic document source.
- 48 documents.
- 48 passages.
- Fixed-token chunking with 128 tokens and 16 overlap.
- Tail balancing disabled.
- Contextual enrichment disabled.

Remove temporary experimental files and processes.

Preserve valid existing indexes.

Do not modify private document collections.

## 37. Completion report

Commit the research documentation and supporting chart-generation files.

Report:

- Starting Git revision.
- Historical Phase 14 tested revision.
- Final documentation revision.
- Current HEAD.
- Working-tree status.
- White paper filename.
- Paper length and section count.
- Figures created.
- Tables created.
- Files created.
- Files modified.
- Research claims verified.
- Experimental results reproduced.
- Numerical discrepancies discovered.
- Documentation corrections made.
- Tests executed.
- Link validation results.
- Private-data leakage verification.
- Remaining research limitations.

Provide a concise summary of the paper's principal findings.

Identify any unresolved discrepancies rather than concealing them.

## Constraints

- Research documentation only.
- Preserve this prompt under `prompts/14a-incremental-indexing-whitepaper.md`.
- Do not change application behavior.
- Do not change model inference.
- Do not change retrieval algorithms.
- Do not change persistence or incremental indexing behavior.
- Do not change experimental datasets or relevance labels.
- Do not overwrite historical benchmark artifacts.
- Do not introduce adaptive indexing policies.
- Do not introduce cache eviction.
- Do not fabricate measurements.
- Do not conceal negative findings.
- Do not expose private document content or filesystem paths.
- Do not claim unperformed verification.
- Do not begin Phase 14B.
- Do not begin Phase 14C.
- Do not begin Phase 15.
- Do not push without explicit approval.

Stop after completing Phase 14A.

