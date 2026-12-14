# SemanticBench-RS — Chapter 2: Python Reference Embeddings

## Objective

Complete Chapter 2 of the public tutorial by executing the pretrained `sentence-transformers/all-MiniLM-L6-v2` model using Python and generating reproducible reference embeddings for subsequent Rust Candle validation.

This is a tutorial-first learning exercise. Keep the implementation small, understandable and reproducible.

## 1. Review project baseline

Read:

- `AGENTS.md`
- `README.md`
- All four engineering documents under `docs/`
- `tutorial/README.md`
- `tutorial/01-hugging-face.md`

Verify Chapter 1 completion and inspect the current Git status. Report any blockers before proceeding.

Preserve the existing repository structure, including `frontend/semanticbench-ui/`.

## 2. Explain the concepts before implementation

Explain to the reader:

- What the sentence-transformers Python library provides.
- How it downloads and loads pretrained Hugging Face models.
- What happens when the `encode()` method is called.
- How text becomes token IDs and attention masks.
- How the transformer produces token-level representations.
- How mean pooling converts token representations into a sentence embedding.
- Why L2 normalization is useful.
- How cosine similarity compares embeddings.
- Why Python is being used as a trusted reference rather than the production runtime.

Relate these concepts to Chapter 1 and distinguish the responsibilities of the pretrained model, tokenizer, inference framework and application.

## 3. Establish the Python reference environment

Use the existing `reference-python/` directory.

- Create an isolated Python virtual environment.
- Use CPU inference only.
- Install only the dependencies necessary for the reference implementation.
- Record exact dependency versions.
- Pin the Hugging Face model to an immutable revision.
- Document installation and execution commands.
- Do not modify system Python or install global packages.
- Do not commit the virtual environment or downloaded model weights.

Report any dependency or environment blockers.

## 4. Implement the first embedding example

Create a minimal Python script that:

1. Loads the pretrained MiniLM model.
2. Accepts a small collection of sentences.
3. Generates normalized embeddings.
4. Displays the embedding dimensions.
5. Displays the first five vector components.
6. Calculates vector magnitude.
7. Calculates pairwise cosine similarity.
8. Displays the similarity results in a readable format.

Use examples such as:

- The equipment requires maintenance.
- The machine needs servicing.
- The operator inspected the measuring instrument.
- The purchase order was approved.
- The dog is playing outside.

Include identical sentences, semantically related sentences with different vocabulary, and unrelated sentences.

Explain the actual observed results without assuming that the model will always rank sentences as expected.

## 5. Generate reference fixtures for Rust

Create a small machine-readable JSON fixture containing:

- Model identifier.
- Exact model revision.
- Python and dependency versions.
- Inference device and numerical precision.
- Original input sentences.
- Token IDs.
- Attention masks.
- Relevant tokenizer configuration.
- Pooling method.
- Normalization settings.
- Complete embedding vectors.
- Expected cosine similarity values.

Include a small set of additional validation inputs covering:

- Different sentence lengths.
- Batched inputs requiring padding.
- Punctuation.
- Unicode characters.
- Input exceeding the configured sequence length.

Keep the fixture small enough to commit to Git.

Do not manually construct expected embedding values. Generate them from the actual reference implementation.

## 6. Verify correctness and reproducibility

Add lightweight automated verification covering:

- Expected embedding dimensions.
- Finite numerical values.
- Approximately unit-length normalized vectors.
- Identical-input similarity approximately equal to one.
- Cosine similarity symmetry.
- Consistency between individual and batched inference within a documented tolerance.
- Correct padding and truncation behavior.
- Successful fixture generation.

Run the reference implementation more than once and verify numerical reproducibility within an appropriate documented tolerance.

Record actual measured results. Do not fabricate benchmark data or claim Rust parity before Rust inference has been implemented.

## 7. Write the public tutorial chapter

Create:

`tutorial/02-python-reference.md`

Include:

- Chapter objectives.
- Prerequisites.
- Environment setup instructions.
- Explanation of the Python libraries.
- Model loading walkthrough.
- Complete runnable code examples.
- Explanation of embedding output.
- Explanation of cosine similarity.
- Actual execution results.
- Reference fixture format and purpose.
- Verification instructions.
- Common problems and troubleshooting.
- What the reader learned.
- Preparation for Chapter 3.

Explain the code in manageable sections rather than presenting a large unexplained implementation.

Update the tutorial index and relevant project status documentation.

## 8. Git and completion

Review all changes and verify that no credentials, virtual environments, model weights or generated dependency caches are included.

After successful verification, create a Chapter 2 commit and corresponding Git tag.

Do not push to a remote repository without approval.

## Scope restrictions

Do not implement:

- Rust Candle inference.
- Axum endpoints.
- Next.js screens.
- Document indexing.
- BM25.
- Vector databases.
- Additional embedding models.
- Ollama integration.
- GPU acceleration.
- RAG.
- Production infrastructure.

Do not begin Chapter 3.

## Completion report

Provide:

1. Files created or modified.
2. Python environment and dependency versions.
3. Exact Hugging Face model revision.
4. Actual embedding dimensions.
5. Example embedding output.
6. Actual cosine similarity results.
7. Reference fixture location and contents.
8. Verification and reproducibility results.
9. Git commit and tag.
10. Blockers or limitations.
11. What we learned in Chapter 2.
12. Readiness for Chapter 3.

Stop after completing Chapter 2 and wait for approval.

Guiding principle: Learn the technology. Prove the results. Teach the reader. Keep the project small.