# SemanticBench-RS — Phase 13: Contextual Passage Enrichment and Tail Balancing

## Objective

Investigate whether balancing passage boundaries and incorporating document heading context into retrieval inputs improves semantic, BM25 and hybrid information retrieval.

Build upon the heading-aware chunking introduced in Phase 11 and the persistent indexing infrastructure introduced in Phase 12.

Treat this phase as a controlled research experiment rather than assuming that contextual enrichment will improve retrieval.

Maintain the three complementary learning paths:

- Traditional implementation tutorials.
- AI-assisted development using preserved prompts.
- Experimental research using reproducible benchmarks and white papers.

## 1. Review the existing implementation

Read:

- AGENTS.md
- README.md
- Architecture documentation.
- docs/10-configurable-document-directory.md
- docs/11-heading-aware-chunking.md
- docs/12-persistent-directory-indexes-and-performance.md
- benchmarks/chapter-11-chunking.json
- benchmarks/chapter-12-persistence.json
- datasets/chunking/
- Existing chunking implementation.
- Persistent index implementation.
- Semantic, BM25 and hybrid retrieval implementations.
- Existing white papers.
- docs/RUN-AND-TEST.md

Confirm Phase 12 acceptance before proceeding.

If Phase 12 is incomplete, report the blocking requirements rather than silently bypassing them.

Preserve all historical benchmark artifacts.

## 2. Establish the research questions

Investigate:

1. Do very short trailing passages reduce retrieval usefulness?
2. Can balanced passage boundaries improve procedural completeness?
3. Does adding parent-heading context improve semantic retrieval?
4. Does adding heading context improve or distort BM25 retrieval?
5. Does contextual enrichment improve hybrid retrieval?
6. Can contextual enrichment introduce misleading identifier matches?
7. Does combining tail balancing and contextual enrichment produce better results than either technique independently?
8. What additional computational and storage costs are introduced?

Do not assume that any proposed technique is beneficial.

## 3. Reproduce the Phase 11 baseline

Use the selected directory configuration:

- Heading-aware chunking.
- 128 content tokens.
- Zero overlap.
- No tail balancing.
- No contextual enrichment.

Run the existing Phase 11 evaluation collection.

Verify that non-timing results match the historical benchmark.

Record:

- Passage count.
- Passage token-length distribution.
- Minimum and maximum passage length.
- Median passage length.
- Number of passages shorter than 8, 16 and 32 tokens.
- Document-level retrieval metrics.
- Passage-level retrieval metrics.
- Identifier retrieval outcomes.
- Duplicate-document counts.
- Query execution timings.

Investigate any unexpected baseline differences before proceeding.

## 4. Investigate short trailing passages

Analyze the current heading-aware chunking behavior.

Identify cases where a long section produces a final passage containing only a small amount of text.

For example:

- A nearly empty final paragraph.
- A single procedural instruction.
- A short UI bullet.
- A warning separated from its supporting procedure.
- An isolated identifier.

Explain why a short passage may receive a high similarity score while providing insufficient useful context.

Also investigate cases where a short passage is independently useful.

Do not assume that short passages are inherently defective.

## 5. Implement optional tail balancing

Introduce a configurable tail-balancing strategy.

Preserve the existing unbalanced behavior as the baseline.

When enabled, consider redistributing tokens between adjacent passages within the same document section so that a very short trailing passage receives more meaningful context.

Requirements:

- Preserve the original source text.
- Preserve source ordering.
- Preserve section boundaries.
- Preserve source provenance.
- Preserve identifier occurrences.
- Respect the configured maximum token count.
- Respect the model's actual input-token limit.
- Avoid introducing unnecessary duplication.
- Never discard source content solely because a passage is short.

Prefer balancing at paragraph or sentence boundaries when practical.

Do not merge unrelated sections merely to satisfy a minimum passage length.

If a section is naturally short, preserve it as a valid standalone passage.

Make the minimum-tail threshold configurable.

Document the actual algorithm and its limitations.

## 6. Implement optional contextual enrichment

Introduce a mechanism for enriching retrieval inputs using existing document metadata.

Evaluate the following context sources:

- Document title.
- Current section heading.
- Parent heading.
- Complete heading hierarchy.

Example source passage:

"Select the receipt and enter the reversal reason before confirming."

Example contextual embedding input:

"Receiving Operations > Receipt History > Reverse Receipt

Select the receipt and enter the reversal reason before confirming."

The enriched input must remain distinct from the original source passage.

Maintain separate representations for:

- Original passage text.
- Semantic embedding input.
- BM25 indexing input.
- Source provenance.

The frontend must continue displaying the original source text rather than presenting generated context as original document content.

Do not use a generative model to create contextual descriptions.

Use deterministic context derived from actual source metadata.

## 7. Handle the token budget correctly

The model supports a maximum input window of 256 tokens, including tokenizer special tokens.

The existing maximum content allowance is 254 tokens.

Contextual enrichment consumes part of this allowance.

Implement token-budget validation for the complete embedding input, including:

- Document title.
- Heading hierarchy.
- Separators.
- Original passage content.
- Special tokens.

Do not silently truncate source passage content.

Define a deterministic policy for cases where heading context consumes too much of the available token budget.

Possible approaches include:

- Limiting contextual prefix length.
- Prioritizing the most relevant heading levels.
- Reserving a defined minimum budget for source passage content.
- Adjusting passage construction when necessary.

Document the selected policy.

Verify token counts using the actual model tokenizer.

Record cases where context was shortened or omitted.

## 8. Separate semantic and lexical enrichment

Semantic embeddings and BM25 may respond differently to repeated heading context.

Support independently configurable enrichment for:

- Semantic retrieval.
- BM25 retrieval.

Evaluate whether adding heading terms to BM25 artificially increases the frequency of terms repeated across many passages.

Investigate:

- Repeated document titles.
- Repeated heading identifiers.
- Increased term frequency.
- Changes in document frequency.
- Changes in BM25 length normalization.
- Duplicate-document retrieval.
- False identifier matches.

Do not change BM25 parameters during the primary comparison.

Preserve the existing hybrid ranking configuration.

Ensure that exact-identifier detection remains grounded in actual source evidence.

Distinguish identifiers appearing in source passages from identifiers inherited through contextual metadata.

## 9. Define the experimental configurations

At minimum, evaluate:

| Configuration | Tail balancing | Semantic context | BM25 context |
|---|---|---|---|
| A: Baseline | No | No | No |
| B: Tail balancing | Yes | No | No |
| C: Semantic heading context | No | Heading hierarchy | No |
| D: Lexical heading context | No | No | Heading hierarchy |
| E: Both retrieval contexts | No | Heading hierarchy | Heading hierarchy |
| F: Combined candidate | Yes | Heading hierarchy | Heading hierarchy |

Keep the model, retrieval algorithms, source documents and evaluation queries constant.

Use heading-aware 128/0 as the common starting configuration.

Record the actual token-budget policy and resulting passage counts for each configuration.

Where practical, perform a secondary comparison between:

- Current heading only.
- Full heading hierarchy.
- Document title plus heading hierarchy.

Keep secondary experiments separate from the primary evaluation.

Avoid an unnecessarily large configuration matrix.

## 10. Extend the public evaluation collection

Preserve the existing Phase 11 dataset and relevance labels unchanged.

Create a separate supplemental collection under:

`datasets/contextual-enrichment/`

Include fictional technical documents containing:

- Ambiguous instructions under different headings.
- Similar procedures for different equipment.
- Long procedures with short trailing passages.
- Naturally short but useful sections.
- Repeated terminology across unrelated sections.
- Nested heading hierarchies.
- Identifiers appearing only in headings.
- Identifiers appearing only in body text.
- Identical body text under different headings.
- Procedures where surrounding context changes the meaning.

Create independently defined evaluation queries and relevance labels before examining candidate rankings.

Include difficult negative examples.

Do not construct the dataset solely to demonstrate the expected benefits of contextual enrichment.

Document the labeling methodology and its limitations.

## 11. Implement the evaluation harness

Create:

`backend/examples/evaluate_contextual_enrichment.rs`

The harness should:

- Load the public evaluation collections.
- Execute each selected configuration.
- Build or load compatible isolated indexes.
- Execute identical queries across configurations.
- Record actual ranked results.
- Calculate retrieval metrics.
- Record passage-length statistics.
- Record contextual token overhead.
- Record computational and storage costs.
- Produce a machine-readable JSON report.

Store results in:

`benchmarks/chapter-13-contextual-enrichment.json`

Include the tested model revision, source fingerprint, index identity and exact configuration.

Make the harness executable without access to private document collections.

## 12. Measure retrieval quality

For semantic, BM25 and hybrid retrieval, record:

- Document Recall@1.
- Document Recall@5.
- Passage Recall@1.
- Passage Recall@5.
- Mean Reciprocal Rank.
- Exact-identifier accuracy.
- Identifier false positives and false negatives.
- Identifier-bearing results outside relevant source sections.
- Duplicate-document counts.
- Unique relevant documents returned.
- Query execution timings.

Use metric definitions consistent with previous phases.

If passage boundaries change, evaluate relevance against stable source sections or annotated source spans rather than historical passage identifiers.

Explain how relevance is determined when two configurations produce different passage boundaries.

Do not change existing relevance judgments to favor a candidate.

## 13. Evaluate procedural completeness

Introduce a clearly defined supplemental measurement for procedural usefulness.

Investigate whether retrieved passages contain sufficient source context to support the user's requested task.

Examples:

- A complete operational instruction.
- A prerequisite and its associated action.
- A warning and the procedure to which it applies.
- A sequence of related steps.
- A short instruction that remains useful independently.

Use predefined source-span annotations or documented manual judgments.

Keep procedural completeness separate from established Recall@K and MRR metrics.

Do not represent subjective manual judgments as independently validated ground truth.

Do not introduce a generative model as an automatic relevance judge.

## 14. Analyze query-level improvements and regressions

Do not rely exclusively on aggregate benchmark scores.

Identify individual queries where:

- Tail balancing improves retrieval.
- Tail balancing makes retrieval worse.
- Heading context resolves ambiguity.
- Heading context introduces irrelevant matches.
- BM25 enrichment distorts ranking.
- Semantic enrichment improves section identification.
- Combined enrichment produces duplicate results.
- A naturally short passage is preferable to a longer passage.

For representative cases, show:

- Original document section.
- Original passage.
- Enriched retrieval input.
- Retrieved passage ranking.
- Score changes within the same retrieval method.
- Relevant source evidence.
- Explanation of the observed outcome.

Distinguish measured results from hypotheses about why they occurred.

## 15. Integrate with persistent indexes

Extend the Phase 12 index compatibility identity to include every new setting affecting indexed content.

Include:

- Tail-balancing strategy.
- Minimum-tail threshold.
- Context-enrichment strategy.
- Semantic context configuration.
- BM25 context configuration.
- Context token-budget policy.
- Relevant implementation or schema version.

Ensure that incompatible persisted indexes are rejected.

Do not reuse embeddings generated with a different contextual input.

Verify that:

- Identical configurations reuse compatible indexes.
- Changed enrichment settings invalidate affected indexes.
- Changed tail-balancing settings invalidate affected indexes.
- Fresh-build and persisted-index results remain equivalent.
- Failed candidate builds do not damage existing valid indexes.

Preserve the Phase 12 persistence and safe-publication guarantees.

## 16. Measure computational costs

Record:

- Passage count.
- Passage token-length distribution.
- Average contextual prefix length.
- Total embedding input tokens.
- Context truncation or omission counts.
- Chunking time.
- Embedding generation time.
- Index construction time.
- Persisted index size.
- Peak memory where measurable.
- Warm startup time.
- Semantic query latency.
- BM25 query latency.
- Hybrid query latency.

Compare costs against the Phase 13 baseline.

Distinguish measured computational costs from projected production implications.

## 17. Real-world acceptance

If the read-only ForgeLogicWorks document collection remains available, evaluate the strongest justified candidate against the Phase 11/12 baseline.

Verify the source fingerprint before comparison.

Use the same six real-world acceptance queries covering:

- Authentication.
- Backup and restore.
- Production readiness.
- Reverse receipt.
- Stock count.
- Inspection.

Pay particular attention to the previously observed regressions.

### Reverse receipt

Investigate whether tail balancing prevents the 13-token trailing UI bullet from outranking the complete UAT procedure.

### Stock count

Investigate whether heading context improves retrieval of the direct operational procedure rather than the authorization audit finding.

### Inspection

Investigate whether contextual enrichment restores relevant inspection documentation to the hybrid top five.

Repeat the existing identifier checks for RR-P0-01 and CAL-002.

Record improvements, unchanged outcomes and regressions.

Do not tune the candidate repeatedly against these six queries and then present them as independent validation.

If the external source collection has changed, disclose the difference.

Do not publish private source documents or sensitive filesystem paths.

## 18. Update application information and frontend

Expose the active configuration through the existing application information API.

Include:

- Chunking strategy.
- Tail-balancing status.
- Minimum-tail threshold.
- Semantic enrichment strategy.
- BM25 enrichment strategy.
- Context token-budget policy.

Extend the passage context display to distinguish:

- Original source passage.
- Source heading hierarchy.
- Context used for retrieval.

Provide an optional expandable view showing the actual enriched retrieval input for educational inspection.

Clearly label this as retrieval input rather than original source content.

Preserve the normal search interface and synthetic demonstration.

Do not introduce a separate administration application.

## 19. Select a recommended configuration

Compare all candidate configurations using:

- Retrieval quality.
- Procedural completeness.
- Identifier correctness.
- Duplicate-document behavior.
- Computational cost.
- Storage overhead.
- Real-world acceptance results.

Prefer the simplest configuration that demonstrates a meaningful and defensible improvement.

Do not automatically change the directory default because a candidate achieves the highest aggregate score.

Keep the existing Phase 11 default unless the evidence supports a change and the trade-offs are explicitly documented.

If the evidence is inconclusive, retain the baseline and expose the alternatives as experimental configurations.

Negative or inconclusive findings are acceptable research outcomes.

## 20. Automated verification

Add focused tests covering:

- Disabled tail balancing preserves existing behavior.
- Short trailing passage redistribution.
- Naturally short section preservation.
- Exact source-content preservation.
- Section-boundary preservation.
- Source line-range correctness.
- Token-budget enforcement.
- Long heading hierarchies.
- Unicode content.
- Empty headings.
- Repeated headings.
- Context-free passage behavior.
- Semantic-only enrichment.
- BM25-only enrichment.
- Combined enrichment.
- Deterministic enriched inputs.
- Identifier provenance.
- Context-induced false identifier matches.
- Persistent index compatibility.
- Stale index rejection.
- Fresh-build and persisted-index retrieval parity.
- Frontend context display.
- Existing synthetic demonstration behavior.

Use isolated fixtures and temporary index directories.

Preserve all existing tests.

## 21. Write the implementation and tutorial guide

Create:

`docs/13-contextual-passage-enrichment.md`

Include:

- Learning objectives.
- Research questions.
- Phase 11 retrieval limitations.
- Explanation of tail passages.
- Complete tail-balancing example.
- Complete contextual enrichment example.
- Token-budget calculations.
- Semantic versus lexical enrichment.
- Architecture diagrams.
- Detailed implementation walkthrough.
- Evaluation collection design.
- Experimental methodology.
- Complete benchmark results.
- Query-level improvements and regressions.
- Persistence compatibility.
- Computational costs.
- Real-world acceptance observations.
- Recommended configuration.
- Threats to validity.
- Remaining limitations.

Include relevant implementation source code throughout the guide.

The reader must be able to understand and reproduce the implementation without AI assistance.

## 22. Provide complete run-and-test instructions

Update:

- README.md
- docs/RUN-AND-TEST.md
- Tutorial index.
- Architecture documentation.
- Implementation status documents.

Provide complete copy-and-paste commands for:

- Running the unchanged baseline.
- Enabling tail balancing.
- Enabling semantic enrichment.
- Enabling BM25 enrichment.
- Running the combined configuration.
- Building compatible persistent indexes.
- Inspecting enriched retrieval inputs.
- Executing the evaluation harness.
- Running automated tests.
- Starting the frontend.
- Manually comparing retrieval results.

Identify the starting directory, environment variables, prerequisites and expected behavior for every command.

Use actual implemented configuration names.

Verify every documented command.

Do not repeat the incomplete startup and testing documentation problem identified in Chapter 8.

## 23. Exercises for the reader

Include practical exercises:

1. Construct a document containing a short trailing passage.
2. Compare balanced and unbalanced passage boundaries.
3. Place identical instructions under different headings.
4. Compare semantic retrieval with and without heading context.
5. Investigate repeated heading terms in BM25.
6. Inspect how contextual prefixes consume the model's token budget.
7. Investigate a context-induced identifier match.
8. Compare document-level retrieval with procedural completeness.
9. Evaluate the reader's own Markdown document collection.
10. Propose an alternative contextual enrichment strategy.

Explain what each exercise investigates without prescribing its conclusion.

## 24. Verification and completion

Execute:

- Complete Rust test suite.
- Numerical embedding parity tests.
- Semantic search tests.
- BM25 tests.
- Hybrid search tests.
- Directory source tests.
- Chunking tests.
- Persistence tests.
- New contextual enrichment tests.
- HTTP integration tests.
- Cargo formatting checks.
- Clippy with warnings treated as errors.
- Frontend type checking.
- Frontend lint.
- Frontend production build.
- Frontend fixture tests.
- Real-backend browser integration tests.
- Phase 9 benchmark regression.
- Phase 11 baseline regression.
- Phase 12 persistence regression.
- Phase 13 contextual enrichment evaluation.
- Offline application verification.

Restore the normal application to its original synthetic demonstration after testing.

Confirm:

- 48 synthetic documents.
- 48 synthetic passages.
- Original fixed 128/16 configuration.
- No contextual enrichment.
- No tail balancing.
- Backend on port 8080.
- Frontend on port 3000.

Commit the implementation, evaluation datasets, tests, documentation and verified experimental evidence.

Report:

- Starting and ending Git revisions.
- Files created and modified.
- Implemented strategies.
- Experimental configurations.
- Passage-length statistics.
- Retrieval quality results.
- Procedural completeness observations.
- Identifier accuracy.
- Computational costs.
- Storage overhead.
- Real-world acceptance results.
- Recommended configuration.
- Automated test results.
- Remaining limitations.
- Recommended Phase 14 scope.

## Constraints

- Preserve the original synthetic demonstration.
- Preserve historical benchmark artifacts.
- Preserve existing relevance labels.
- Preserve existing model configurations.
- Preserve numerical embedding correctness.
- Preserve existing retrieval algorithms.
- Preserve persistent index integrity guarantees.
- Preserve original source text and provenance.
- Preserve existing white papers.
- Preserve historical development prompts.
- CPU-only local inference.
- No generative LLM.
- No generated contextual summaries.
- No external inference APIs.
- No external database.
- No vector database.
- No model fine-tuning.
- No retrieval reranking.
- No incremental indexing.
- No filesystem watching.
- No fabricated experimental evidence.
- No concealment of negative findings.
- No private document publication.
- Do not begin Phase 14.

Stop after completing Phase 13.

Do not push without explicit approval.