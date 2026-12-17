# AI Where It Matters: Integrating Neural Networks with Traditional Software Engineering

## A Practical Study of Local Artificial Intelligence Using Hugging Face, Rust and Candle

**Paper number:** 00  
**Title:** AI Where It Matters: Integrating Neural Networks with Traditional Software Engineering  
**Subtitle:** A Practical Study of Local Artificial Intelligence Using Hugging Face, Rust and Candle  
**Author:** Joe ONeil  
**Project:** SemanticBench-RS  
**Repository:** [https://github.com/jroneil/SemanticBench-RS](https://github.com/jroneil/SemanticBench-RS)  
**Publication date:** December 15, 2026 (retrospective; written after Phase 14)  
**Paper version:** 1.0  
**Status:** Technical white paper — retrospective introductory paper  
**Referenced repository revision:** `7f44f29e22a5e07efaadd594618a2113e09e01fa`  
**Phase 14 implementation revision:** `400dd96a938a706e64b30d5742788acdba23451f`  
**Related tutorials:** [Chapter 01](../../tutorial/01-hugging-face.md), [Chapter 02](../../tutorial/02-python-reference.md), [Chapter 03](../../tutorial/03-rust-candle-inference.md), [Chapter 04](../../tutorial/04-embedding-correctness-and-parity.md), [Chapter 05](../../tutorial/05-semantic-document-search.md), [Chapter 06](../../tutorial/06-bm25-keyword-search.md), [Chapter 07](../../tutorial/07-axum-rest-api.md), [Chapter 08](../../tutorial/08-nextjs-search-interface.md), [Phase 09](../09-identifier-aware-hybrid-retrieval.md), [Phase 10](../10-configurable-document-directory.md), [Phase 11](../11-heading-aware-chunking.md), [Phase 12](../12-persistent-directory-indexes-and-performance.md), [Phase 13](../13-contextual-passage-enrichment.md), [Phase 14](../14-incremental-document-indexing.md)  
**Related research papers:** [Paper 02](02-document-structure-and-chunking-strategy.md), [Paper 03](03-index-persistence-and-performance.md), [Paper 04](04-contextual-passage-enrichment.md), [Paper 05](05-incremental-indexing.md) and the unnumbered [preliminary paraphrase study](semantic-search-paraphrase-sensitivity.md)  
**Paper file:** [00-ai-where-it-matters.md](00-ai-where-it-matters.md)

> **Publication chronology.** Paper 00 is a retrospective conceptual introduction written after Phase 14. It is numbered 00 for reading order, not because it was the first paper published. The white paper [register](README.md) preserves the publication-time relationships among the earlier papers. This paper does not rewrite their records. No committed Markdown paper numbered 01 exists; the preliminary paraphrase study remains unnumbered.

## Abstract

AI-powered applications do not require conversational large language models, agents or hosted services. A pretrained neural network can supply one bounded capability while conventional software handles preparation, retrieval, persistence, validation and application behavior.

SemanticBench-RS illustrates this. It runs `sentence-transformers/all-MiniLM-L6-v2` locally with Hugging Face model files and Rust Candle, uses 384-dimensional embeddings for semantic search, and combines them with deterministic BM25 and hybrid ranking. Phase 12 added validated persistent indexes; Phase 13 added deterministic heading context and optional tail balancing; Phase 14 added document-level incremental indexing with fingerprints, conservative change planning, safe reuse of compatible passages and embeddings, full BM25 reconstruction and source-snapshot revalidation. No phase adds a generative model, agent, hosted inference dependency or chat interface.

The paper argues that AI is a specialized component, not the whole architecture. It distinguishes learned inference from deterministic preprocessing, similarity, statistical retrieval and application logic; examines reuse; compares local and hosted inference; and argues for deterministic verification. It separates AI-assisted development from runtime behavior. The author reports that AI assistants performed approximately 98% of execution effort under human direction—an author estimate, not an independent measurement.

## 1. Introduction

A common image of an AI application is a chat window connected to a hosted language model. That is one design, not the only one. A retrieval system can use a learned representation of meaning while keeping authorization, storage, ranking, validation and business decisions in ordinary software. The AI component answers a bounded question—what numerical representation should be used for this text?—and the application decides what to do with it.

SemanticBench-RS demonstrates that separation with one embedding model, local CPU inference, native BM25 and hybrid rank fusion. It does not run a language model, generate answers, call a hosted inference API or delegate decisions to an agent.

The central thesis is:

**AI should be an architectural component, not necessarily the entire architecture.**

## 2. What makes an application AI-powered?

Traditional software executes rules written by developers. Machine-learning-powered software contains a component whose behavior is learned from examples. Generative AI produces new content; conversational AI adds dialogue; agentic systems plan and act through tools. These overlap: an application can be machine-learning-powered without being generative, generative without being conversational, and conversational without being agentic.

An application need not generate text to qualify as AI-powered. Semantic search uses an embedding network; image classification a vision network; speech recognition an acoustic model; anomaly detection, recommendation and named-entity recognition can also use learned models. None requires chat, and many do not require a hosted service. Conversely, not every statistical algorithm is a neural network: BM25 is deterministic statistical retrieval with explicit term-frequency and length calculations, not a model trained by gradient descent. And not every AI system is generative: SemanticBench-RS returns a fixed vector, not an answer.

![Figure 00-1. Traditional software versus an AI-powered application. The learned model is one component surrounded by explicit preparation, aggregation, validation and output handling.](charts/fig-00-1-traditional-vs-ai.svg)

## 3. Pretrained models and inference

A neural network is a set of parameterized functions. The parameters—weights—are adjusted during training. Pretraining is large-scale training on a broad corpus; fine-tuning adapts a pretrained model to a narrower task. Inference uses the trained model to compute an output for new input; it does not change weights.

SemanticBench-RS performs inference only. It does not train or fine-tune. The pinned model is `sentence-transformers/all-MiniLM-L6-v2`, revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`, producing a 384-dimensional vector. The runtime supports this one model; additional models are optional future work. The repository includes a Python reference for comparison, but the application runs Rust.

The transformer is a neural architecture built around attention. An encoder reads a token sequence and produces contextual token representations. A tokenizer converts text to token IDs and an attention mask; the mask distinguishes real tokens from padding. The project performs mean pooling over attended states and L2 normalization. Those are explicit calculations around the learned encoder, not separate networks.

Hugging Face is a model and dataset distribution platform; using it does not mean inference is hosted by Hugging Face. SemanticBench-RS caches pinned model files and executes the model locally. Candle is a Rust machine-learning framework for tensor operations and model execution, not a model provider. Model distribution can be cached and pinned; inference locality determines network dependence, data movement and much of the cost and privacy analysis.

## 4. Generative models versus embedding models

Generative models produce sequences over many decoding steps. Embedding models produce numerical representations.

| Aspect | Generative model | Embedding model |
|---|---|---|
| Input | Prompt or conversation | Text passage, query or item |
| Output | Generated content over many steps | Fixed-dimensional vector |
| Typical use | Chat, summarization, transformation | Semantic search, clustering, classification |
| Compute | Often expensive; autoregressive decoding | One encoder pass per input |
| Evaluation | Human/task checks, factual and safety tests | Numerical parity, retrieval quality, provenance |
| Common failures | Fabrication, instruction drift, prompt sensitivity | Ambiguity, domain mismatch, truncation, misleading similarity |

SemanticBench-RS returns a vector; the application compares it with stored vectors and uses BM25 and provenance to produce a retrieval result. It does not answer “what is the correct procedure?”

An embedding can represent a relationship between phrases that share few words. A user might write “Vendor sent us bad parts.” A procedure titled “Supplier nonconforming material procedure” may rank near the top because the learned representation places the phrases near one another. This is the value of embeddings: they capture some meaning without requiring exact vocabulary.

An embedding model lacks human understanding, cannot resolve all ambiguity and may reflect training-data and domain bias. It may prefer a passage that sounds relevant but does not satisfy operational constraints. That is why semantic search is combined with exact identifiers, BM25, source text and human inspection.

## 5. From text to numerical representation

The pipeline is shown in Figure 00-2.

![Figure 00-2. Text-to-embedding pipeline used by SemanticBench-RS. Only the transformer forward pass executes learned parameters; tokenization, masking, pooling and normalization are explicit surrounding operations.](charts/fig-00-2-text-to-embedding.svg)

1. **Input text**—a document passage or query.
2. **Tokenization**—text is split into tokens, including subword pieces, with special tokens added.
3. **Token identifiers and attention mask**—integer IDs and a mask distinguishing real tokens from padding.
4. **Transformer inference**—Candle executes the pretrained encoder; this step uses learned weights.
5. **Token-level representations**—one contextual vector per token position.
6. **Mean pooling**—average attended token states; padding is excluded by the mask.
7. **L2 normalization**—divide the pooled vector by its norm.
8. **Embedding vector**—a fixed 384-dimensional vector.

The model has a 256-token input window including special tokens, leaving at most 254 content tokens. That limit is why chunking exists and why chunking policy changes retrieval. The model card reports approximately 22.7 million parameters; the implementation uses CPU float32 inference through Candle 0.11.1 and Hugging Face Tokenizers 0.22.2.

A short, rounded, eight-component slice could look like `[0.386, -0.142, 0.254, 0.609, -0.497, 0.091, 0.315, -0.203]`. This is illustrative and normalized, **not** an actual model output; the real vector has 384 components. Coordinates are not readily interpretable as “supplier quality” or “safety.” Meaning is distributed, which is why the application compares vectors and evaluates retrieval rather than labeling dimensions.

Only the transformer forward pass uses learned parameters; tokenization, masking, pooling and normalization are deterministic. The model and preprocessing are a coupled compatibility contract.

## 6. How semantic search works

Semantic search separates document preparation from query execution (Figure 00-3).

![Figure 00-3. Document indexing and query execution as separate paths. Document embeddings are produced during preparation; query execution embeds the query and compares it with stored representations.](charts/fig-00-3-index-and-query.svg)

During preparation, the application discovers, reads and normalizes documents, constructs passages, prepares semantic input, runs the embedding model and stores embeddings with provenance. The bundle also includes BM25 data and validation metadata. The directory default is heading-aware 128-token/0-overlap chunking; the synthetic demonstration keeps fixed 128-token/16-overlap.

During query execution, the application creates the query embedding with the same model, compares it with stored vectors, ranks passages and returns source text with provenance. A query does not re-embed the collection. The comparison is a similarity calculation, not another inference operation.

Cosine similarity is the angle between vectors: `cosine(q, d) = (q · d) / (||q|| ||d||)`. Because stored and query vectors are L2-normalized, the denominator is approximately one and the dot product is the cosine. In a two-dimensional illustration, let `q = (1, 0)`, `d_A = (0.8, 0.6)` and `d_B = (0.2, 0.98)`. Then `q · d_A = 0.8` and `q · d_B = 0.2`, so A ranks above B. These are illustrative, not model outputs.

A similarity score is not a probability or calibrated confidence. It is a relative score within a model, collection and query. A score of 0.8 does not mean “80% likely to be correct.” The interface exposes the score and source text so the user can interpret it.

## 7. Traditional search remains valuable

BM25 ranks passages using term frequency, inverse document frequency and length normalization. SemanticBench-RS uses `k1 = 1.2` and `b = 0.75`. These are explicit parameters, not learned embeddings. BM25 does not know that “vendor” and “supplier” are related; it does know that an exact token such as `RCV-204` or `CAL-002` occurs in a passage.

A user searching for `RCV-204` may need the exact string; an embedding tokenizer can split identifiers, while the lexical path preserves them. Hybrid treats recognized identifiers as a hard constraint. The identifier map is source-only: heading context can make an identifier visible to semantic or BM25 ranking but does not create an exact source match. BM25 remains valuable for product names, codes, rare terms and short queries.

Semantic retrieval has complementary strengths and failures. A preliminary paraphrase study found that two similar supplier-quality queries produced materially different rankings. The implementation achieved close numerical agreement—maximum component difference approximately `2.12 × 10⁻⁷`—yet the most applicable supplier-rejection procedure ranked first for one query and fell outside the top five for the other. Numerical parity did not guarantee usefulness.

Hybrid retrieval uses reciprocal rank fusion with `k = 60`: each method contributes an inverse rank, and exact identifiers act as a hard eligibility constraint. In the Phase 09 18-query comparison, hybrid reached Recall@1 of 0.864, Recall@5 of 0.939 and MRR@10 of 0.932, compared with semantic Recall@1 of 0.591 and BM25 Recall@1 of 0.682. This supports keeping hybrid for that collection; it is a small-sample result. Phase 11 and Phase 13 show that the best method depends on passage boundaries, context and labels. Hybrid combines fallible methods; it is not a certificate of correctness.

## 8. Where SemanticBench-RS uses AI

One learned component runs at runtime: the embedding model. It is called for document and query embeddings. The figures use the same visual key: neural inference (NN), mathematical/statistical retrieval (MATH), conventional processing (APP) and data/persistence (DATA).

| Component | Classification |
|---|---|
| Hugging Face embedding model | Neural-network inference |
| Document embedding generation | Neural-network inference |
| Query embedding generation | Neural-network inference |
| Tokenization | Deterministic preprocessing |
| Pooling and normalization | Mathematical processing |
| Vector similarity | Mathematical retrieval |
| BM25 | Statistical information retrieval |
| Hybrid ranking | Deterministic ranking algorithm |
| Document chunking | Conventional software |
| Heading-aware chunking | Conventional software |
| Contextual heading enrichment | Deterministic transformation |
| Tail balancing | Conventional software |
| Source fingerprinting | Conventional software |
| Persistent indexes | Conventional software |
| Incremental indexing | Conventional software |
| Index validation | Conventional software |
| REST API | Conventional software |
| Next.js frontend | Conventional software |

“Document embedding generation” is neural inference because it invokes the encoder, but the stage also includes deterministic tokenization, masking, pooling and normalization. Components can be essential without executing a learned model.

## 9. Architecture of a practical AI-powered application

Figure 00-4 shows the architecture. A Next.js interface behind a same-origin proxy talks to an Axum REST API. Document preparation discovers and normalizes source, constructs passages, generates embeddings and builds persistent indexes. Query execution embeds the query, performs semantic and BM25 retrieval with exact identifier constraints, fuses ranks and returns passages with provenance. One local Candle BERT encoder and its model files serve both document and query calls.

![Figure 00-4. SemanticBench-RS architecture. Neural inference is limited to the embedding model and its two call sites; the rest is explicit software, retrieval algorithms and persistent data.](charts/fig-00-4-semanticbench-architecture.svg)

The neural network is a specialized component, not the controller. It receives text and returns vectors. It does not decide whether a document is authorized, an index is valid, a source snapshot is current or a result is suitable for a transaction. Those decisions belong to explicit code.

The separation supports maintainability, reproducibility and testability: the model has a narrow text-in/vectors-out interface; retrieval and persistence can be tested without changing weights; model revision, tokenizer, dimensions, pooling and normalization are explicit. It isolates failures. A corrupt index or incompatible configuration can be rejected without treating the model as broken, and a source change can discard a candidate while preserving the previous valid index.

A future model could use a similar interface, but replacement is not effortless: dimensions, tokenization, pooling, context and stored vectors may change, requiring re-embedding and validation. The current project supports one model.

## 10. Improving the system without changing the model

The completed phases change what the model sees, what is stored, how retrieval is combined or how work is validated.

**Document preparation.** Paper 02 reports that heading-aware 128/0 raised passage Recall@1 from 0.500 to 0.910 for semantic retrieval, 0.350 to 0.820 for BM25 and 0.430 to 0.870 for hybrid on a 10-document, 29-query collection; hybrid MRR@10 rose from 0.660 to 0.960. Chunking is not neutral; labels aligned with heading boundaries may favor heading-aware chunking, so this is not a universal win.

**Contextual enrichment.** On an eight-document, 33-query collection, Phase 13 configuration F raised semantic passage MRR from 0.714 to 0.789, BM25 from 0.798 to 0.899 and hybrid from 0.724 to 0.842. F increased input tokens, persisted bytes and duplicate occurrences; a sanitized private acceptance had an unresolved PRIVATE-Q004 regression.

**Traditional retrieval.** BM25 and hybrid RRF complement semantic retrieval; the best method depends on passage boundaries, query type and labels.

**Persistence.** Phase 12 showed persisted embeddings can be reused across starts. Public process readiness moved from 3,818.99 ms cold to 152.79 ms warm. The model still loads and query inference still runs; document embedding and index construction are avoided.

**Incremental indexing.** Phase 14 showed compatible embeddings can be reused when part of a collection changes. In S6, one of 100 documents changed; 99 of 101 embeddings were reused (98.02%), with 1,578.13 ms versus 211.91 ms. At 100% change, complete rebuild was slightly faster (2,738.52 ms versus 2,840.75 ms). The benefit depends on changed fraction and fixed costs.

**Verification.** Numerical parity, retrieval evaluation, deterministic tests and independent full-rebuild comparisons detect regressions. They do not make the model universally correct, but they make the architecture safer to change.

These results support a specific claim: changing the system around a model can improve usefulness without changing weights. They do not support the claim that every optimization improves retrieval accuracy.

## 11. Reducing unnecessary AI computation

Inference can be expensive. Discovery, tokenization, chunking, validation and persistence also cost time, but document embedding can dominate a cold build.

Persistence is the first mechanism. Phase 12 stores validated generations keyed by source fingerprint and compatibility. A warm startup reuses documents, passages, embeddings and BM25 without re-embedding. Public process readiness moved from 3,818.99 ms to 152.79 ms; the private acceptance moved from 896,630 ms to 2,280 ms. These include process and model initialization.

Incremental indexing is the second. Phase 14 compares current source with a schema-3 catalog. Unchanged compatible documents reuse passages and embeddings; changed or added documents regenerate; deleted documents are removed. Renamed documents are handled conservatively, and embeddings are reused only when the actual semantic input is identical. BM25 is rebuilt because adding or removing a document changes collection-wide statistics and may change unchanged passages' scores. The candidate is validated and the live source reread before publication.

![Figure 00-5. Persistence and incremental indexing reduce unnecessary inference. Unchanged compatible work is reused; changed documents are regenerated; BM25 is reconstructed; validation and publication still run.](charts/fig-00-5-reuse-and-incremental.svg)

The 1,000-document case is illustrative. If one document changes and compatibility and passage counts allow it, most document embeddings may be reusable. That does not mean most application time is saved: source reading, model loading, BM25 reconstruction, validation and publication still run. Document reuse, passage-embedding reuse, inference-time reduction and total application-time reduction are different quantities.

Phase 14's S6 makes the distinction concrete: 98.02% of embeddings were reused, but total library time was 211.91 ms versus 1,578.13 ms, a 7.45× speedup—not a 98% reduction in every cost. Different hardware, cache state, corpus and validation would produce different numbers.

## 12. Local inference versus hosted services

Local inference can run after model files are cached. It has no per-query hosted API charge, but consumes hardware, electricity, disk, memory, downloads, updates and operator time. The absence of a hosted charge is not the absence of cost. It can reduce third-party data movement, but the operator must protect source directories, persisted indexes (which contain source text and embeddings), logs, backups and model files. Local deployment does not automatically guarantee security or privacy.

Hosted embedding APIs require network access and send text or vectors to the provider; they offer managed scaling but introduce provider terms, retention, residency and version-change concerns. Hosted conversational LLM APIs add multi-token generation, prompt management, safety evaluation and often higher usage charges. They may be appropriate where capability, scaling or convenience outweigh locality and control.

The decision is per workload. Latency, network dependence, data sensitivity, hardware, maintenance, auditability, cost and required evaluation matter. SemanticBench-RS demonstrates one local option; it does not claim local inference is universally preferable. Model and dependency licenses must be verified.

## 13. Measuring AI effectiveness

Developers should evaluate AI components rather than assume correctness.

**Numerical parity.** Python reference and Rust are compared for token IDs, masks, dimensions, finite values, normalization, cosine agreement and component error. On the paraphrase study inputs, maximum component difference was approximately `2.12 × 10⁻⁷`. This shows implementation agreement under tested conditions, not that retrieval returns the right document.

**Retrieval relevance.** The project uses document- and passage-level Recall@k and MRR with labeled queries and relevant documents. Phase 11 and 13 report multiple configurations. Labels were authored during the project and not independently cross-annotated; results compare configurations on the same collection, not general quality.

**Exact identifiers.** Accuracy, false positives and false negatives are evaluated separately. Phase 13 distinguishes source-grounded identifiers from contextual ones; only source evidence is eligible for exact hybrid matching. The map is a deterministic safeguard around the model.

**Provenance.** Results point to source text, relative path, heading, parent path, line range and context. Provenance can be checked without a learned model. If the identifier is right but the heading is wrong, the problem may be chunking or context; if the heading is right but content is poor, ranking or granularity.

**Cost and regression.** The project separates model load, preparation, embedding, BM25, persistence, planning, reuse, validation and publication. Phase 12 measures process readiness; Phase 14 measures library stages and does not claim process-startup timings. The 47-byte source-fingerprint representation difference is recorded rather than hidden. Phase 14 reports all 15 scenarios with identical incremental and complete-rebuild retrieval and maximum observed embedding difference about `1.13 × 10⁻⁷`.

## 14. Deterministic software around learned behavior

SemanticBench-RS treats the model as a component behind explicit interfaces and surrounds it with input validation, compatibility metadata, source fingerprints, reproducible chunking/context configuration, testable ranking and fusion, stable provenance, atomic publication, explicit failure reporting, regression tests and independent full-rebuild comparisons.

Learned behavior and runtime nondeterminism differ. A pretrained model can produce reproducible outputs under fixed weights, tokenizer, hardware and execution, so matching vectors is meaningful. That does not make the learned representation a specification that satisfies every application requirement. A model can be deterministic and still wrong for a user or domain.

The application should not rely on the AI component to validate every aspect of itself. The embedding model cannot certify that a source snapshot did not change, an index is complete, a vector has the right dimensions, an identifier appears in the passage or a previous generation should be retained. Those are responsibilities of deterministic code. The Phase 14 full-rebuild comparison is an independent check: incremental output is not trusted because the system produced it, but compared with a complete build of the same source and configuration.

## 15. Two different uses of AI in one project

Figure 00-6 separates two uses.

![Figure 00-6. AI-assisted development and AI-powered application behavior are different concerns. The development assistant is not a runtime dependency of the completed application.](charts/fig-00-6-development-vs-runtime-ai.svg)

**AI-assisted software development** occurs while the project is designed, implemented and documented. AI coding assistants generate code, tests, documentation and analysis; they investigate defects and help execute experiments under human direction. Preserved development prompts are project history, not runtime code. The finished application does not depend on a hosted coding assistant.

**AI-powered application behavior** occurs when a user runs the application. The runtime model maps text to embeddings; it does not generate prose, plan tasks or call a language model. Semantic retrieval, BM25 and hybrid ranking use embeddings and the source collection. The model is part of the product, not the development toolchain.

The economics differ: development assistance consumes tokens or subscription capacity; runtime inference consumes CPU time per batch or query on operator hardware. A project can use no AI during development and still deploy a local embedding model, or use AI during development and deploy no runtime AI. SemanticBench-RS uses both. Evaluation differs too: development assistance is judged by code, tests and documentation; runtime AI by relevance, parity, cost, latency and operational suitability.

## 16. Human-directed AI software engineering

SemanticBench-RS was developed in sequential phases with preserved prompts, Git revisions, acceptance criteria, tests and benchmarks. The author provided objectives, architectural direction, research questions, scope boundaries, acceptance criteria, prioritization, review and decisions about subsequent experiments. AI coding assistants performed much of implementation and documentation. The author estimates AI performed approximately 98% of execution effort under human guidance. This is an **author-reported estimate**, not an independently measured productivity statistic, and should not be generalized.

The method has concrete features: preserved prompts recording objectives and verification; sequential phases; identified revisions; automated tests; reproducible benchmarks; research documentation checked against committed evidence; and correction of inaccurate findings. The final Phase 14 suite passed 83 Rust tests, including 12 incremental tests, plus frontend fixture and real-backend integration tests.

Corrections are worth naming. During Phase 13A preparation, a PRIVATE-Q004 acceptance row reported the direct-source rank as `2→2`; the sanitized raw evidence recorded F's rank as `null`, with the baseline rank outside the candidate top five. The paper used the raw value and the guide was corrected. Phase 12/13 also recorded a 47-byte source-fingerprint representation difference rather than treating it as an exact match. These show discrepancies were detected and corrected against authoritative data, not that the process is infallible.

The record includes owner review and automated verification; it does not document a formal independent peer-review process. The author remains responsible for scope, claims and release decisions, and human architectural judgment remains essential, because the hardest questions are about what a capability should be and what evidence makes a change acceptable.

## 17. Three complementary learning paths

Figure 00-7 shows three paths.

![Figure 00-7. The build, AI and research paths share one codebase, dataset and evidence record. Architecture, implementation, experiments, research documentation, verification and refinement form a feedback loop.](charts/fig-00-7-learning-paths.svg)

**Learn by building** uses Chapters 01–08 and Phase 09–14 guides to execute concepts: load a model, generate reference embeddings, implement Candle inference, validate parity, build semantic and BM25 search, expose an API, construct a frontend, add hybrid retrieval, chunk documents, persist indexes, enrich context and incrementally index.

**Learn with AI** preserves prompts showing how a human directs an AI assistant through structured phases. They are not a substitute for understanding; a reader can study the implementation without an assistant.

**Learn through research** provides white papers, datasets, benchmarks, negative findings and reproducible instructions. The papers include unfavorable results: overlap did not improve the controlled chunking collection; context increased duplicates and costs; a private acceptance had a regression; incremental indexing became slower at high change fractions. The paths share one codebase and evidence record.

## 18. Lessons for enterprise software architects

The pattern applies beyond this project. Potential applications—not implemented SemanticBench features—include manufacturing procedure search, enterprise knowledge management, customer-support retrieval, technical maintenance documentation, regulatory discovery, local engineering knowledge bases and natural-language interfaces to existing applications.

AI is often appropriate for semantic interpretation, classification, similarity detection and unstructured information. Conventional software is often preferable for authorization, financial calculations, inventory transactions, data integrity, business rules, scheduling constraints, audit records and transactional consistency. These are not absolute boundaries. AI may assist a workflow—suggesting a document, classifying a report or summarizing a note—without becoming the final authority for a transaction, payment, authorization or audit record.

The useful pattern keeps learned output as an input to an explicit decision. A semantic result suggests a procedure; a human or policy engine decides whether it applies. A classifier triages a report; a workflow records the outcome. A model helps detect an anomaly; a financial system calculates the posting. The architecture should make boundaries visible, record model and source versions, and preserve override and rejection.

## 19. Limitations and responsible interpretation

SemanticBench-RS is an educational and experimental reference implementation, not a certified production enterprise search platform.

- **Model coverage.** One runtime embedding model; its representation and training data may not suit every domain.
- **Domain and labels.** Public collections are small synthetic manufacturing documents. Labels were authored, not independently cross-annotated; results do not establish general retrieval quality.
- **Private limits.** The sanitized private acceptance uses anonymous labels; private source descriptions, section headings and identity metadata are not published. It is exploratory, unlabeled and limited to six queries; it was not rerun for Paper 00.
- **Training-data uncertainty.** The pretrained model may have seen related data; the project cannot fully characterize that influence.
- **Ambiguity and identifiers.** Embeddings can miss exact identifiers or return a semantically similar but operationally wrong passage. BM25 and exact constraints mitigate but do not solve ambiguity.
- **Context trade-offs.** Context and tail balancing improved some configurations and regressed others; they increase tokens, storage and duplicate retrieval in some settings.
- **Hardware and measurement.** Timings are single-machine CPU observations. Phase 14 measures library stages, not process startup; OS page cache was not dropped.
- **Local data protection.** Persisted indexes contain source text and embeddings; local inference reduces third-party data movement but does not make indexes or backups secure by default.
- **Licensing.** The repository, model, datasets and dependencies have their own licenses; users must verify them for intended use. This is not legal advice.
- **No generative answer evaluation.** SemanticBench does not generate answers, so it cannot evaluate answer faithfulness, hallucination or citation generation.
- **No universal guarantees.** The paper does not establish universal adoption of any single architecture.

## 20. Practical exercises

Use public collections and documented commands; do not use private data.

1. Run the Python embedding example in [Chapter 02](../../tutorial/02-python-reference.md).
2. Run the equivalent Rust Candle example in [Chapter 03](../../tutorial/03-rust-candle-inference.md).
3. Compare embeddings for semantically similar and unrelated sentences.
4. Compare semantic and BM25 retrieval in [Chapter 06](../../tutorial/06-bm25-keyword-search.md).
5. Search for an exact technical identifier and inspect its source passage and identifier mode.
6. Inspect the original source passage and line range.
7. Compare original passage text with enriched semantic input when heading context is enabled.
8. Measure cold and warm index startup as described in the [Phase 12 guide](../12-persistent-directory-indexes-and-performance.md).
9. Modify one isolated document and inspect the incremental change plan and last-operation metadata in the [Phase 14 guide](../14-incremental-document-indexing.md).
10. Identify which operations execute the neural network and which are deterministic.
11. Propose an AI integration architecture for an existing conventional application, stating where outputs are advisory and where deterministic checks are required.

## 21. Conclusion

The project supports these principles:

- AI is a specialized capability that can be integrated into conventional software.
- Not every component of an AI-powered application needs to use AI.
- Pretrained models make local AI integration accessible to software developers.
- Traditional algorithms remain valuable.
- Application architecture can improve AI usefulness without changing model weights.
- Computational reuse can reduce unnecessary inference.
- Deterministic verification remains essential.
- Human architectural judgment remains important in AI-assisted development.

**Use AI where learned representations provide value. Use conventional software where predictable behavior, correctness and efficiency are required.**

## References and supporting evidence

### Project sources

1. [SemanticBench-RS repository](https://github.com/jroneil/SemanticBench-RS).
2. [README](https://github.com/jroneil/SemanticBench-RS/blob/main/README.md) and [AGENTS.md](https://github.com/jroneil/SemanticBench-RS/blob/main/AGENTS.md).
3. [Architecture](../ARCHITECTURE.md), [implementation](../IMPLEMENTATION.md), [benchmark methodology](../BENCHMARK-METHODOLOGY.md) and [run-and-test](../RUN-AND-TEST.md) guides.
4. [Phase 14 incremental indexing guide](../14-incremental-document-indexing.md) and [benchmark artifact](../../benchmarks/chapter-14-incremental-indexing.json).
5. [Phase 12 persistence guide](../12-persistent-directory-indexes-and-performance.md), [Phase 13 contextual enrichment guide](../13-contextual-passage-enrichment.md), [Phase 11 chunking guide](../11-heading-aware-chunking.md) and [Phase 09 hybrid retrieval guide](../09-identifier-aware-hybrid-retrieval.md).
6. [Paper 02](02-document-structure-and-chunking-strategy.md), [Paper 03](03-index-persistence-and-performance.md), [Paper 04](04-contextual-passage-enrichment.md), [Paper 05](05-incremental-indexing.md) and the [preliminary paraphrase study](semantic-search-paraphrase-sensitivity.md).
7. [Paper 00 prompt](../../prompts/14b-introductory-ai-architecture-whitepaper.md), [Phase 14 implementation prompt](../../prompts/14-incremental-document-indexing.md) and the preserved development prompts.
8. [Rust model and embedding code](../../backend/src/lib.rs), [search](../../backend/src/search.rs), [BM25](../../backend/src/bm25.rs), [hybrid](../../backend/src/hybrid.rs), [directory/incremental lifecycle](../../backend/src/directory_index.rs), [incremental planning](../../backend/src/incremental.rs) and [REST API](../../backend/src/api/mod.rs).
9. [Public incremental dataset](../../datasets/incremental-indexing/README.md) and [benchmark harness](../../backend/examples/evaluate_incremental_indexing.rs).
10. [Paper 00 diagram generator](charts/generate_paper00_diagrams.py) and [figure source data](charts/paper00-sources.json).

### External sources

11. [Sentence-Transformers all-MiniLM-L6-v2 model card](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2), Hugging Face. Accessed December 15, 2026.
12. [Hugging Face Hub documentation](https://huggingface.co/docs/hub/index), Hugging Face. Accessed December 15, 2026.
13. [Hugging Face Tokenizers documentation](https://huggingface.co/docs/tokenizers/index), Hugging Face. Accessed December 15, 2026.
14. [Candle: Minimalist ML framework for Rust](https://github.com/huggingface/candle), Hugging Face. Accessed December 15, 2026.
15. Vaswani, A., Shazeer, N., Parmar, N., Uszkoreit, J., Jones, L., Gomez, A. N., Kaiser, L. and Polosukhin, I. “Attention Is All You Need.” *Advances in Neural Information Processing Systems 30* (2017). [arXiv:1706.03762](https://arxiv.org/abs/1706.03762).
16. Devlin, J., Chang, M.-W., Lee, K. and Toutanova, K. “BERT: Pre-training of Deep Bidirectional Transformers for Language Understanding.” *Proceedings of NAACL-HLT* (2019). [arXiv:1810.04805](https://arxiv.org/abs/1810.04805).
17. Reimers, N. and Gurevych, I. “Sentence-BERT: Sentence Embeddings using Siamese BERT-Networks.” *Proceedings of EMNLP-IJCNLP* (2019). [arXiv:1908.10084](https://arxiv.org/abs/1908.10084).
18. Robertson, S. and Zaragoza, H. “The Probabilistic Relevance Framework: BM25 and Beyond.” *Foundations and Trends in Information Retrieval* 3(4):333–389 (2009). [doi:10.1561/1500000019](https://doi.org/10.1561/1500000019).

The project-specific claims in this paper are based on the committed repository evidence. The external works provide general background on transformer models, sentence embeddings and BM25; they are not claims about the Phase 14 results. The paper uses no new private source content. The sanitized private observations referenced in the earlier papers remain the approved publication boundary.
