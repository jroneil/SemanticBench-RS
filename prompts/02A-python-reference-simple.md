Update Chapter 2 of the SemanticBench-RS tutorial to include the existing `reference-python/simple.py` as an introductory example.

**Objective**

Demonstrate how little Python code is required to download, load and execute a pretrained Hugging Face model locally.

**Requirements**

1. Read the existing Chapter 2 tutorial and `reference-python/simple.py`.
2. Add a new introductory section titled **Your First Local Hugging Face Model** before the existing reference implementation.
3. Include the complete, unchanged contents of `simple.py`.
4. Explain in beginner-friendly language:
   - How `SentenceTransformer` automatically downloads the model on the first execution.
   - Where Hugging Face caches the model files.
   - How subsequent executions reuse the cached model.
   - How inference executes locally on the CPU.
   - What a 384-dimensional embedding represents.
   - How normalized embeddings allow cosine similarity to be calculated using a dot product.
   - Why semantically similar sentences should produce higher similarity scores.
5. Include instructions for running the example using the existing Python virtual environment.
6. Execute `simple.py` and include the actual output in the tutorial. Do not fabricate results.
7. Demonstrate offline execution using `HF_HUB_OFFLINE=1` and document the result.
8. Explain the distinction between this minimal example and the existing reference implementation, which establishes reproducibility and numerical parity for the upcoming Rust implementation.

**Constraints**

- Do not modify `simple.py`.
- Do not modify `reference.py` or `test_reference.py`.
- Do not change dependencies, model versions, architecture or existing fixtures.
- Preserve all existing Chapter 2 content.
- Keep the new section simple and educational.
- Do not introduce additional abstractions or functionality.
- Do not begin Chapter 3.

Validate the updated tutorial, commit the documentation and simple example if not already committed, and report the changes and execution results.

Stop after completing this update. Do not push to the remote repository.