# SemanticBench-RS — Phase 13A: Contextual Passage Enrichment White Paper

## Objective

Produce a standalone technical white paper documenting the experimental findings from Phase 13 of SemanticBench-RS.

The paper should investigate how passage balancing and deterministic contextual enrichment affect semantic, lexical and hybrid information retrieval.

Explain the observed improvements, computational costs, architectural trade-offs and unresolved retrieval problems.

Maintain the project's three complementary learning paths:

- Learn by building through traditional tutorials.
- Learn with AI through preserved development prompts.
- Learn through research using white papers and reproducible experiments.

This is a research and documentation task. Do not modify application behavior.

## 1. Review the authoritative evidence

Read:

- AGENTS.md
- README.md
- docs/13-contextual-passage-enrichment.md
- benchmarks/chapter-13-contextual-enrichment.json
- datasets/contextual-enrichment/
- datasets/chunking/
- Phase 13 evaluation harness.
- Phase 13 contextual enrichment implementation.
- Tail-balancing implementation.
- Persistent index compatibility implementation.
- Sanitized private acceptance evidence.
- Phase 11 chunking benchmark.
- Phase 12 persistence benchmark.
- Existing white papers.
- docs/RUN-AND-TEST.md

Verify the reported Phase 13 completion revisions:

- Starting revision: e1a8fc6.
- Implementation revision: 0fa8a58.
- Accepted evidence revision: 9b014aa.
- Final documentation revision: 037e6c8.
- Benchmark tested revision: 9b014aa.

Use actual repository artifacts as the authoritative source.

If any reported value differs from the committed evidence, investigate and document the discrepancy.

Do not fabricate experimental results or implementation details.

## 2. Create the white paper

Create:

`docs/whitepapers/04-contextual-passage-enrichment.md`

Title:

# Beyond Token Boundaries: The Effects of Contextual Enrichment and Passage Balancing on Information Retrieval

Subtitle:

A Reproducible Experimental Study of Semantic, Lexical and Hybrid Retrieval Using Rust, Hugging Face and Candle

Include:

- Established repository author information.
- Publication date.
- Paper version.
- Tested implementation revision.
- Benchmark artifact references.
- Related tutorial chapters.
- Reproducibility instructions.

The paper must be understandable independently of the implementation tutorial.

## 3. Abstract

Summarize:

- The problem of context loss during document segmentation.
- The effects of short trailing passages.
- Deterministic heading-based contextual enrichment.
- The experimental configurations.
- The observed semantic and hybrid retrieval improvements.
- The procedural completeness results.
- The storage and computational trade-offs.
- The unresolved real-world retrieval problems.
- The limitations of the experimental methodology.

Do not imply that contextual enrichment universally improves information retrieval.

## 4. Introduction

Explain why a passage can be numerically relevant but operationally incomplete.

Discuss:

- Loss of document structure during segmentation.
- Ambiguous instructions.
- Short trailing passages.
- Repeated technical terminology.
- Missing procedural context.
- Differences between document relevance and passage usefulness.

Connect this research to the previous SemanticBench-RS white papers.

Explain how the project has progressively investigated:

1. Numerical embedding correctness.
2. Paraphrase sensitivity.
3. Document chunking strategies.
4. Index persistence and computational costs.
5. Contextual passage enrichment.

Verify the titles and numbering of existing papers before referencing them.

## 5. Technical background

Provide accessible explanations of:

- Semantic embeddings.
- Cosine similarity.
- BM25.
- Hybrid retrieval.
- Heading-aware chunking.
- Passage balancing.
- Contextual enrichment.
- Model token budgets.
- Passage provenance.
- Mean Reciprocal Rank.
- Recall@K.
- Procedural completeness.
- Duplicate-document retrieval.

Include mathematical definitions and small worked examples where useful.

Verify metric definitions against the actual implementation.

Explain why the retrieval representation does not necessarily need to be identical to the source representation.

## 6. Research questions

Investigate:

1. Does balancing short trailing passages improve retrieval usefulness?
2. Does adding heading hierarchy improve semantic retrieval?
3. Does adding heading hierarchy improve lexical retrieval?
4. Does contextual enrichment improve hybrid ranking?
5. Do semantic and hybrid retrieval benefit from different configurations?
6. Does repeated contextual information increase duplicate-document results?
7. Can contextual enrichment preserve exact-identifier correctness?
8. What computational and storage costs accompany these improvements?
9. Do controlled experimental improvements transfer to real-world technical documentation?

Distinguish answered research questions from those requiring further investigation.

## 7. Passage balancing

Explain the actual pair-local tail-balancing implementation.

Include:

- Why short trailing passages occur.
- How adjacent passages are selected.
- How tokens are redistributed.
- How section boundaries are preserved.
- How source ordering is preserved.
- How source line ranges remain traceable.
- How maximum token limits are enforced.
- How naturally short sections are handled.

Provide before-and-after examples using the public fictional dataset.

Include diagrams illustrating balanced and unbalanced passage boundaries.

Explain why blindly merging all short passages would be inappropriate.

Discuss cases where a short passage is independently useful.

## 8. Contextual enrichment architecture

Explain the separation between:

- Original source passage.
- Semantic embedding input.
- BM25 indexing input.
- Context metadata.
- Source provenance.

Provide a worked example showing the same source passage represented differently for semantic and lexical retrieval.

Explain how the system uses actual document headings rather than generated summaries.

Discuss the advantages of deterministic contextual enrichment:

- Reproducibility.
- Low computational complexity.
- Source traceability.
- No generative inference requirement.
- No external inference service.
- Reduced risk of introducing unsupported generated statements.

Do not claim that deterministic context eliminates all retrieval errors.

Include an architecture diagram showing the transformation from source document to independently enriched semantic and lexical indexes.

## 9. Token-budget management

Explain:

- The embedding model's maximum input length.
- Special-token requirements.
- Source passage token limits.
- Contextual prefix token consumption.
- Context shortening and omission.
- Preservation of original source passage content.

Document the actual implemented token-budget policy.

Include worked examples showing:

- A short heading hierarchy.
- A deeply nested heading hierarchy.
- A passage close to the maximum input length.
- A case where contextual information must be shortened or omitted.

Explain why silently truncating source content could undermine retrieval correctness.

Use the actual tokenizer for illustrative token counts wherever practical.

## 10. Experimental methodology

Document:

- Model identity and pinned revision.
- Tokenizer identity.
- Embedding dimensions.
- Hardware and software environment.
- Semantic retrieval implementation.
- BM25 parameters.
- Hybrid ranking configuration.
- Chunking configuration.
- Tail-balancing configuration.
- Contextual enrichment policies.
- Persistent index format.
- Dataset composition.
- Query counts.
- Relevance labeling methodology.
- Procedural source-span annotations.
- Timing methodology.
- Index compatibility verification.

Describe the supplemental collection containing 33 frozen queries and 15 procedural source-span annotations.

Explain when the relevance labels were established relative to candidate evaluation.

Distinguish controlled public experiments from exploratory private acceptance.

Identify which experimental variables remained constant and which were changed.

## 11. Experimental configurations

Document the complete A–F primary comparison:

| Configuration | Tail balancing | Semantic context | BM25 context |
|---|---|---|---|
| A | Disabled | Disabled | Disabled |
| B | Enabled | Disabled | Disabled |
| C | Disabled | Heading hierarchy | Disabled |
| D | Disabled | Disabled | Heading hierarchy |
| E | Disabled | Heading hierarchy | Heading hierarchy |
| F | Enabled | Heading hierarchy | Heading hierarchy |

Verify these configurations against the actual benchmark artifact.

Document the secondary context-policy comparison separately.

Explain why independent semantic and lexical enrichment settings are necessary.

Discuss how the experimental design helps distinguish the effects of passage balancing from contextual enrichment.

Identify any interactions that cannot be isolated by the selected configuration matrix.

## 12. Controlled experimental results

Present the complete measured results for every evaluated configuration.

Include:

- Semantic document and passage Recall@K.
- BM25 document and passage Recall@K.
- Hybrid document and passage Recall@K.
- Mean Reciprocal Rank.
- Procedural completeness.
- Exact-identifier accuracy.
- Context-only identifier matches.
- Duplicate-document counts.
- Passage counts.
- Passage-length distributions.
- Contextual token overhead.
- Index storage footprint.
- Index construction time.
- Warm startup time.
- Query execution time.

Use committed benchmark artifacts as the numerical source.

Include readable tables and reproducible charts.

Preserve the original metric definitions.

Do not selectively report only favorable configurations.

## 13. Principal retrieval findings

Analyze the reported supplemental collection results:

| Metric | Baseline A | Combined F |
|---|---:|---:|
| Semantic passage MRR | 0.714 | 0.789 |
| BM25 passage MRR | 0.798 | 0.899 |
| Hybrid passage MRR | 0.724 | 0.842 |
| Hybrid procedural top-5 | 0.800 | 1.000 |

Verify every value against the benchmark artifact.

Calculate absolute and relative improvements separately.

Discuss the approximate relative improvements:

- Semantic passage MRR: 10.5%.
- BM25 passage MRR: 12.7%.
- Hybrid passage MRR: 16.3%.
- Hybrid procedural top-5: 25.0%.

Explain that these are relative improvements on the evaluated collection, not universal expected improvements.

Do not claim statistical significance unless an appropriate statistical analysis has been performed.

## 14. The semantic-versus-hybrid trade-off

Dedicate a separate section to the finding that configurations C and E achieved semantic passage MRR of 0.804, while configuration F achieved 0.789.

Explain:

- Why F was not the strongest semantic-only configuration.
- Why F nevertheless achieved the strongest reported hybrid ranking.
- Why procedural completeness may justify accepting a modest semantic ranking trade-off.
- Why different retrieval objectives may require different configurations.

Investigate representative query-level evidence.

Compare the actual semantic and lexical ranking contributions where available.

Do not infer causation solely from aggregate scores.

Discuss the distinction between optimizing an individual retrieval component and optimizing the combined system.

## 15. Procedural completeness as an evaluation metric

Explain why retrieving the correct document or section may be insufficient for operational tasks.

Describe the implemented procedural source-span annotations.

Explain:

- How procedural completeness is defined.
- How source-span coverage is measured.
- How the top-K result set is evaluated.
- How naturally short instructions are treated.
- How the metric differs from passage relevance.
- How the metric differs from generated answer correctness.

Investigate the reported improvement from 0.800 to 1.000 for hybrid procedural top-five.

Include representative examples from the public dataset.

Clearly state that the metric is based on the project's defined annotations and is not independently validated evidence of universal operational usefulness.

Do not claim that the project evaluated actual task execution or generative answer quality.

## 16. Contextual enrichment and BM25

Investigate why heading enrichment improved BM25 retrieval in the reported experiments.

Discuss:

- Term frequency.
- Document frequency.
- Inverse document frequency.
- Document-length normalization.
- Repeated heading terminology.
- Ambiguous body text.
- Shared terminology across multiple sections.

Use the actual BM25 heading-term audit.

Show examples where heading context improves ranking.

Show examples where repeated heading context introduces ranking distortion or duplication, if supported by the evidence.

Explain why the same contextual representation may not be optimal for both semantic and lexical retrieval.

## 17. Exact identifiers and source grounding

Investigate the reported exact hybrid identifier accuracy of 1.000 across all configurations.

Explain the distinction between:

- An identifier occurring in original passage text.
- An identifier occurring in source heading metadata.
- An identifier inherited through contextual enrichment.
- An identifier match supported by the relevant source section.
- A context-only identifier match.

Describe the implemented source-grounding rules and diagnostics.

Use public examples to illustrate potential false identifier matches.

Explain why perfect identifier accuracy on this collection does not establish perfect identifier retrieval on arbitrary documents.

## 18. Duplicate-document retrieval

Investigate the reported increase in duplicate-document results.

Explain how contextual enrichment can cause multiple passages from the same document to become more similar to a query.

Discuss the consequences for:

- Top-K result diversity.
- Unique document coverage.
- Procedural completeness.
- Repeated evidence.
- Downstream information retrieval applications.

Compare actual duplicate-document measurements across configurations.

Investigate whether additional passages from the same document were complementary or redundant.

Discuss possible future approaches:

- Document-level result grouping.
- Diversity-aware retrieval.
- Maximum Marginal Relevance.
- Document-type filtering.
- Reranking.

Clearly identify these as potential future experiments rather than implemented or validated solutions.

## 19. Computational and storage trade-offs

Analyze the reported overhead of configuration F:

- Approximately 10–19% more embedding input tokens.
- Approximately 34–35% more persisted bytes.
- Increased duplicate-document counts.

Verify the applicable datasets and measurement conditions for each reported range.

Investigate the storage contribution of:

- Original source text.
- Semantic input text.
- BM25 input text.
- Context metadata.
- Semantic embeddings.
- Lexical index structures.
- Persistence manifests.

Do not assume that all additional storage is caused by longer embeddings.

Explain that embedding dimensions remain unchanged when the same model is used.

Separate observed storage growth from hypotheses about its causes.

Discuss how the additional costs affect:

- Initial indexing.
- Warm startup.
- Memory consumption.
- Disk consumption.
- Larger document collections.

Include actual measurements wherever available.

## 20. Persistent index correctness

Explain how Phase 13 extends the Phase 12 persistence architecture.

Document schema-2 compatibility requirements, including:

- Tail-balancing settings.
- Semantic enrichment settings.
- BM25 enrichment settings.
- Context token budgets.
- Context transformation version.
- Source fingerprint.
- Model identity.

Explain why indexes created using different retrieval inputs cannot be treated as interchangeable.

Document the 15 isolated persistent build/reload experiments.

Discuss the reported cache and query parity results.

Explain why a performance optimization is only useful if it preserves the intended retrieval behavior.

## 21. Real-world technical documentation acceptance

Present the sanitized private development collection acceptance findings.

Discuss the three previously identified retrieval problems.

### PRIVATE-Q001

Explain how the short trailing passage problem was improved.

Describe the actual outcome without claiming complete resolution unless the evidence supports it.

### PRIVATE-Q002

Explain how the direct source was restored to the hybrid top five.

### PRIVATE-Q004

Explain why the secondary audit-style source remained ranked above the direct procedural source.

Treat this negative result as an important research finding.

Investigate whether document purpose, terminology overlap or other factors may contribute to the unresolved ranking problem.

Clearly distinguish hypotheses from measured evidence.

Discuss why passage balancing and contextual enrichment alone may be insufficient to distinguish different document purposes.

Document the identifier checks:

- PRIVATE-ID-001 found.
- CAL-002 absent.

Do not publish private query text, document text, titles, filenames, relative paths or absolute paths.

Use only the existing sanitized acceptance evidence.

Do not present the private acceptance experiment as independently reproducible by public readers.

## 22. Configuration selection

Explain the recommendation to retain configuration A as the default.

Discuss the evidence supporting:

- F as an experimental configuration for hybrid retrieval and procedural completeness.
- E as an alternative when semantic passage MRR is the priority.
- C as a potentially simpler semantic-only enrichment alternative.

Compare the measured benefits and costs.

Explain why a configuration with better experimental results may still be inappropriate as a universal default.

Include a decision matrix based on:

- Retrieval objective.
- Procedural completeness.
- Storage budget.
- Indexing cost.
- Result diversity.
- Identifier correctness.
- Available evaluation evidence.

Do not modify application defaults.

## 23. Architectural implications

Discuss implications for:

- Enterprise document search.
- Manufacturing quality systems.
- Operational knowledge bases.
- Technical support systems.
- Local information retrieval.
- Retrieval-augmented generation.
- Source-grounded information systems.

Explain why retrieval architecture should distinguish:

1. Source representation.
2. Passage construction.
3. Semantic representation.
4. Lexical representation.
5. Ranking.
6. Result presentation.
7. Source verification.

Discuss how these distinctions allow independent experimentation without compromising source integrity.

Clearly state that generative answer quality was not evaluated.

## 24. Reproducibility guide

Provide a complete executable walkthrough for public readers.

Include:

- Repository checkout.
- Tested Git revision.
- Required dependencies.
- Model cache preparation.
- Public dataset locations.
- Environment configuration.
- Commands for each A–F configuration.
- Commands for secondary context-policy experiments.
- Evaluation harness execution.
- Benchmark report locations.
- Instructions for interpreting JSON results.
- Chart reproduction.
- Persistent index inspection.
- Frontend retrieval-input inspection.
- Automated test execution.

Use actual implemented configuration names and commands.

Verify every command.

Do not require access to private development collection documents.

Clearly separate reproducible public findings from private exploratory observations.

## 25. Threats to validity

Discuss:

- Limited evaluation collection size.
- Single embedding model.
- Manufacturing-oriented document domain.
- Potential synthetic dataset construction bias.
- Relevance annotation limitations.
- Procedural source-span annotation limitations.
- Lack of independent cross-annotation where applicable.
- Possible alignment between headings and relevance labels.
- Limited private acceptance query coverage.
- Configuration selection bias.
- Duplicate-document effects.
- Unresolved PRIVATE-Q004 ranking.
- Lack of statistical significance testing.
- Lack of actual operational task-completion measurements.
- Lack of generative answer-quality evaluation.

Explain how each limitation affects the interpretation and generalizability of the results.

## 26. Future research

Propose separate research experiments for:

- Incremental indexing.
- Document-level result grouping.
- Diversity-aware retrieval.
- Document-type classification.
- Metadata-based filtering.
- Cross-encoder reranking.
- Alternative contextual enrichment policies.
- Multiple embedding models.
- Domain-specific embedding fine-tuning.
- Larger independently annotated datasets.
- Procedural retrieval evaluation.
- Retrieval effectiveness across different technical domains.

Do not implement these features during Phase 13A.

## 27. Exercises for the reader

Include practical research exercises:

1. Reproduce the A–F comparison.
2. Compare semantic and hybrid MRR.
3. Investigate why the strongest semantic configuration differs from the strongest hybrid configuration.
4. Create a document containing a short trailing passage.
5. Compare balanced and unbalanced retrieval.
6. Place identical instructions under different headings.
7. Investigate contextual BM25 term-frequency changes.
8. Measure contextual token overhead.
9. Inspect context-only identifier matches.
10. Compare procedural completeness and ordinary passage relevance.
11. Measure duplicate-document retrieval.
12. Compare persisted index sizes.
13. Evaluate a small collection of the reader's own technical documents.
14. Propose an alternative contextual enrichment strategy and test it.

Explain what each exercise investigates without prescribing the expected conclusion.

## 28. Conclusion

Summarize the findings supported by the evidence.

Emphasize:

- Passage construction materially affects retrieval usefulness.
- Deterministic heading context can improve retrieval without generative inference.
- Semantic and lexical retrieval can benefit from different representations.
- The strongest individual retrieval configuration is not necessarily the strongest combined configuration.
- Procedural completeness provides information beyond conventional ranking metrics.
- Retrieval improvements introduce measurable storage and computational costs.
- Contextual enrichment can increase duplicate-document retrieval.
- Exact-identifier correctness requires explicit source grounding.
- Improved controlled benchmarks do not eliminate all real-world relevance problems.
- Configuration selection should depend on the retrieval objective and supporting evidence.

Avoid universal claims.

## 29. References and supporting evidence

Reference:

- Actual repository implementation files.
- Committed benchmark artifacts.
- Public evaluation datasets.
- Sanitized private acceptance evidence.
- Previous white papers.
- Relevant tutorial chapters.
- Verified external technical literature, if used.

Do not fabricate academic citations.

Include links to the exact tested repository revision where practical.

## 30. Publication and organization

Update:

`docs/whitepapers/README.md`

Register the new white paper with:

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
- Phase 13 implementation guide.
- Relevant benchmark documentation.

Preserve existing white paper links.

Ensure the project README continues to explain the three complementary learning paths.

## 31. Verification and completion

Verify:

- Every numerical claim against its source artifact.
- Every mathematical definition against the implementation.
- Every chart against its underlying data.
- Every documented command against actual supported usage.
- All repository links.
- Correct tested revision references.
- Public reproducibility.
- Accurate representation of negative findings.
- Absence of private source information.
- Preservation of historical research artifacts.

Commit the white paper, supporting charts, reproducibility instructions and documentation updates.

Report:

- Starting and ending Git revisions.
- Files created and modified.
- White paper sections.
- Charts and tables.
- Verified evidence sources.
- Commands executed.
- Research limitations.
- Remaining questions.

## Constraints

- Research and documentation task only.
- Do not modify application behavior.
- Do not modify retrieval algorithms.
- Do not modify chunking or contextual enrichment behavior.
- Do not change default configurations.
- Do not change relevance labels.
- Do not overwrite historical benchmark results.
- Do not fabricate experimental evidence.
- Do not conceal negative findings.
- Do not publish private source information.
- Do not introduce new application dependencies.
- Do not begin Phase 14.
- Do not push without explicit approval.

The finished paper must be suitable for independent publication on GitHub and useful to readers who have not completed the implementation tutorial.

Stop after completing Phase 13A.