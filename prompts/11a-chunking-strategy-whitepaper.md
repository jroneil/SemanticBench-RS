# Phase 11A — Document Structure and Chunking Strategy White Paper

> **Sanitization note.** Historical private-collection references in this prompt use anonymous
> labels (`PRIVATE-Q###`, `PRIVATE-SOURCE-###`). Private source paths, query text, section
> headings and business-specific descriptions are not published; the private collection is
> not distributed. All measured counts and conclusions are preserved.

## Objective

Produce a standalone technical white paper documenting the experimental findings from Phase 11 of SemanticBench-RS.

The paper should explain how document chunking strategies affect semantic, lexical and hybrid information retrieval, using actual experimental evidence from the project.

This paper is both a research report and an educational resource accompanying the SemanticBench-RS tutorial.

## 1. Review the source material

Read:

- AGENTS.md
- README.md
- docs/11-heading-aware-chunking.md
- benchmarks/chapter-11-chunking.json
- datasets/chunking/
- Existing chunking implementation.
- evaluate_chunking.rs
- Existing semantic, BM25 and hybrid search implementations.
- Phase 9 benchmark results.
- Phase 10 directory indexing implementation and observations.
- Phase 11 real-world acceptance evidence.
- Existing semantic-search paraphrase sensitivity white paper.

Use actual repository evidence as the authoritative source.

Do not invent experimental results, citations, implementation details or measurements.

## 2. Create the white paper

Create:

`docs/whitepapers/02-document-structure-and-chunking-strategy.md`

Title:

# The Impact of Document Structure and Chunking Strategy on Semantic, Lexical and Hybrid Information Retrieval

Subtitle:

An Experimental Study Using Rust, Hugging Face, Candle and Technical Manufacturing Documentation

Identify the author using the established repository author information.

Include the publication date, tested Git revision and paper version.

## 3. Abstract

Summarize:

- The research question.
- The evaluated chunking strategies.
- The experimental methodology.
- The principal retrieval findings.
- The computational trade-offs.
- The limitations of the evaluation.
- The practical implications for document retrieval systems.

Make the abstract understandable to a software engineer unfamiliar with SemanticBench-RS.

## 4. Introduction

Explain why document preparation is an important part of information retrieval.

Discuss:

- Why documents are divided into passages.
- Model input-length restrictions.
- The relationship between passage boundaries and meaning.
- Why relevant documents can contain poorly ranked passages.
- Why selecting a better embedding model may not resolve poor document segmentation.
- Why retrieval quality must be evaluated separately from numerical embedding correctness.

Connect this discussion to the earlier SemanticBench-RS white paper on paraphrase sensitivity.

Distinguish the hypotheses from the conclusions supported by the experiments.

## 5. Technical background

Provide accessible explanations of:

- Tokenization.
- Embeddings.
- Cosine similarity.
- BM25.
- Hybrid retrieval.
- Fixed-token chunking.
- Sliding-window overlap.
- Heading-aware chunking.
- Document-level retrieval.
- Passage-level retrieval.
- Exact-identifier retrieval.
- Recall@K.
- Mean Reciprocal Rank.
- Duplicate-document results.

Include mathematical definitions and small worked examples where appropriate.

Verify the metric definitions against the actual evaluation implementation.

Explain why document-level success does not necessarily imply passage-level success.

## 6. Research questions

Investigate:

1. Does preserving document structure improve passage-level retrieval?
2. Does overlapping adjacent passages improve retrieval accuracy?
3. Do semantic and lexical search benefit equally from heading-aware chunking?
4. Does heading-aware chunking improve exact-identifier context?
5. What is the computational cost of structure-aware document preparation?
6. Do improvements observed in a controlled synthetic dataset transfer to a larger real-world technical document collection?

Do not assume that every research question has a definitive answer.

## 7. Chunking strategies

Explain the actual implementation of each evaluated configuration:

- Fixed 128 tokens, zero overlap.
- Fixed 128 tokens, 16-token overlap.
- Heading-aware 128 tokens, zero overlap.
- Heading-aware 128 tokens, 16-token overlap.
- Heading-aware 254 tokens, 32-token overlap.

Explain why the original 256-token configuration was reduced to 254 content tokens.

Document the model's input window and tokenizer special-token requirements.

Include diagrams showing:

- Arbitrary fixed-token boundaries.
- Overlapping token windows.
- Heading-aware section boundaries.
- Heading hierarchy.
- Short trailing passages.
- Passage provenance and source line ranges.

Use a small fictional manufacturing procedure to illustrate how each strategy divides identical source content.

Where possible, generate the illustrated chunks using the actual implementation.

## 8. Experimental methodology

Document:

- Model identifier and pinned revision.
- Tokenizer configuration.
- Embedding dimensions.
- Inference framework.
- Hardware and software environment.
- Search algorithms.
- Hybrid ranking configuration.
- Evaluation dataset composition.
- Number of documents and queries.
- Relevance labeling methodology.
- Passage-level relevance definitions.
- Identifier accuracy methodology.
- Timing methodology.
- Warm-up procedures.
- Duplicate-document measurements.

Explain which variables were held constant and which were changed.

Explain how the experiments isolate chunking strategy from model selection and ranking algorithm changes.

Disclose that the fictional evaluation collection contains 10 documents and 29 queries and was not independently cross-annotated.

## 9. Controlled experimental results

Present the complete measured results for all five configurations.

Include:

- Passage counts.
- Index build times.
- Semantic passage Recall@1 and Recall@5.
- BM25 passage Recall@1 and Recall@5.
- Hybrid passage Recall@1 and Recall@5.
- Mean Reciprocal Rank.
- Document-level retrieval metrics.
- Identifier accuracy.
- Identifier-bearing results outside labeled sections.
- Duplicate-document counts.
- Query execution timings.

Use the committed benchmark artifacts as the source of numerical values.

Create readable comparison tables and reproducible charts.

Calculate absolute percentage-point improvements separately from relative percentage improvements.

Explain the significance of the observed differences without claiming statistical significance unless an appropriate statistical analysis has actually been performed.

## 10. Analysis of heading-aware chunking

Investigate why heading-aware 128/0 performed well.

Discuss the observed improvements in passage-level Recall@1:

- Semantic: 0.500 to 0.910.
- BM25: 0.350 to 0.820.
- Hybrid: 0.430 to 0.870.

Discuss the hybrid MRR improvement from 0.660 to 0.960.

Verify these values against the benchmark artifact before publication.

Explain possible contributing factors:

- Preservation of procedural context.
- Reduced mixing of unrelated sections.
- More coherent passage boundaries.
- Improved concentration of relevant terms.
- Better alignment between labeled sections and retrieved passages.

Clearly distinguish measured findings from proposed explanations.

Do not claim that heading-aware chunking universally outperforms fixed-token chunking.

## 11. The unexpected effects of overlap

Dedicate a separate section to the overlap experiments.

Explain:

- Why overlap is commonly introduced.
- How overlap can preserve information across boundaries.
- How overlap can also duplicate content.
- How duplicate passages can occupy limited top-K result positions.
- How arbitrary boundaries can mix unrelated procedural content.
- Why overlap did not improve retrieval on this particular dataset.

Investigate the reported reduction in fixed-token 128/16 exact-identifier passage Recall@1 to zero.

Use actual query-level evidence to illustrate this behavior.

Distinguish identifier detection accuracy from the ranking of the correct identifier-bearing passage.

Do not conclude that overlap is universally harmful.

## 12. Exact identifiers and passage provenance

Discuss the importance of exact identifiers in technical documentation.

Examples may include:

- Equipment identifiers.
- Specification numbers.
- Procedure identifiers.
- Audit finding identifiers.
- Inspection records.

Explain the difference between:

- Finding the correct identifier.
- Finding the correct document.
- Finding the correct section.
- Finding the most useful passage.

Analyze why all configurations achieved perfect identifier accuracy in the reported evaluation while fixed-token configurations still produced identifier-bearing results outside labeled sections.

Explain how passage provenance helps users verify retrieved information.

Document the implemented metadata:

- Source path.
- Section heading.
- Heading hierarchy.
- Source line range.
- Token count.
- Chunking strategy.

## 13. Real-world technical documentation evaluation

Document the private development collection acceptance experiment.

Include the reported collection characteristics:

- 1,126 source documents.
- 16,612 historical fixed-token passages.
- 19,369 heading-aware passages.

Compare the historical and candidate index build observations.

Explain the difference between the controlled fictional evaluation and exploratory real-world acceptance.

Discuss the six real-world acceptance queries and their observed results. They are labeled PRIVATE-Q001 through PRIVATE-Q006.

Include both improvements and regressions.

Specifically examine:

- PRIVATE-Q001 operational procedure.
- PRIVATE-Q002 source documentation.
- PRIVATE-Q003 access-control documentation.
- PRIVATE-Q004 approval procedure.
- PRIVATE-Q005 recovery procedure.
- PRIVATE-Q006 readiness documentation.

Explain the PRIVATE-Q001 case where a 13-token trailing list item ranked above the complete procedure.

Explain the PRIVATE-Q004 case where a secondary audit-style source ranked above the direct procedural source.

Explain the PRIVATE-Q002 source-coverage regression.

Do not conceal unfavorable results.

Do not publish proprietary source documents, sensitive internal details or complete private filesystem paths.

Use sanitized excerpts or document descriptions where necessary.

## 14. Computational performance and scalability

Analyze:

- Passage generation cost.
- Embedding generation cost.
- Index construction cost.
- Query execution cost.
- Passage count growth.
- Duplicate-document retrieval.

Discuss the reported chunking-only measurements:

- Fixed-token: approximately 10.6 seconds.
- Heading-aware: approximately 232.8 seconds.

Calculate the observed performance ratio.

Explain why this requires profiling before attributing the cost to any particular implementation detail.

Discuss the historical full-tree index build of approximately 11.4 minutes and candidate build of approximately 18.9 minutes.

Explicitly disclose that the candidate build ran alongside other verification workloads.

Do not present these full-tree timings as a controlled performance comparison.

Explain the practical importance of persisted indexes and avoiding unnecessary rebuilds.

## 15. Architectural implications

Discuss implications for:

- Enterprise document search.
- Manufacturing quality systems.
- Technical knowledge bases.
- Local semantic search.
- Retrieval-augmented generation systems.
- Search systems requiring source traceability.

Explain why document preparation, retrieval, ranking and provenance should be treated as separate architectural concerns.

Discuss how poor retrieval could affect downstream generative systems, while making clear that this project did not experimentally evaluate generative answer quality.

## 16. Reproducibility guide

Provide a complete, executable walkthrough.

Include:

- Repository checkout instructions.
- Required dependencies.
- Model cache preparation.
- Dataset location.
- Environment configuration.
- Commands for each chunking strategy.
- Commands for executing the evaluation harness.
- Expected report locations.
- Instructions for interpreting the JSON results.
- Instructions for reproducing charts.
- Instructions for testing the frontend passage-context display.

Use actual supported commands and environment variables.

Include the actual usage of:

- DOCUMENT_CHUNK_STRATEGY
- DOCUMENT_CHUNK_TOKENS
- DOCUMENT_CHUNK_OVERLAP
- HF_HOME
- HF_HUB_OFFLINE

Do not require access to the private development collection repository to reproduce the controlled experiments.

Clearly separate publicly reproducible experiments from private real-world observations.

## 17. Threats to validity and limitations

Discuss:

- Small synthetic evaluation collection.
- Lack of independent relevance annotation.
- Possible evaluation dataset construction bias.
- Possible alignment between heading boundaries and relevance labels.
- Single embedding model.
- Limited document formats and domains.
- Limited real-world query coverage.
- Uncontrolled full-tree timing observations.
- Short trailing passages.
- Real-world top-ranking regressions.
- Lack of persisted directory indexes.
- Absence of parent-heading context in embedding inputs.
- Lack of statistical significance testing.

Explain how each limitation affects interpretation of the findings.

## 