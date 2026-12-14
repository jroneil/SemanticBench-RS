# SemanticBench-RS — Chapter 3: Native Rust Inference with Candle

## Objective

Implement local CPU inference in Rust using Hugging Face Candle and the same pretrained `sentence-transformers/all-MiniLM-L6-v2` model used in Chapter 2.

This is a tutorial-first implementation. Prioritize simplicity, readability and understanding over production abstractions.

## 1. Review the existing project

Read:

- `AGENTS.md`
- Existing project architecture and implementation documents.
- Chapters 1 and 2.
- `reference-python/simple.py`
- `reference-python/reference.py`
- Existing Python reference fixture.

Preserve the established project structure and pinned model revision.

## 2. Introduce the Rust dependencies

Use the appropriate compatible versions of:

- `candle-core`
- `candle-nn`
- `candle-transformers`
- `hf-hub`
- `tokenizers`
- `serde`
- `serde_json`

Pin dependencies and commit the Cargo lockfile.

Explain the responsibility of each dependency and how it relates to the Python implementation.

## 3. Create a minimal Rust example

Create a standalone, readable Rust example equivalent to Python's `simple.py`.

Use the same three sentences from the existing Python example.

Demonstrate:

- Resolving the model files from Hugging Face.
- Reusing the existing Hugging Face cache where possible.
- Loading the model configuration.
- Loading the tokenizer.
- Loading pretrained safetensors weights.
- Creating input tensors and attention masks.
- Executing the transformer on the CPU.
- Performing attention-mask-aware mean pooling.
- Applying L2 normalization.
- Calculating cosine similarity.

Print:

- Embedding dimensions.
- First five embedding values.
- Cosine similarity matrix.

Keep the example self-contained. Do not hide the learning steps behind unnecessary abstractions.

## 4. Explain the inference pipeline

Document each stage in beginner-friendly language:

1. Input text.
2. Tokenization.
3. Token IDs and attention masks.
4. Input tensors.
5. Transformer forward pass.
6. Token-level hidden states.
7. Mean pooling.
8. L2 normalization.
9. Final sentence embedding.
10. Cosine similarity.

Explain which operations Python's `model.encode()` performs automatically and which operations Rust requires us to implement explicitly.

Distinguish pretrained model weights from the inference engine. Explain why the same model can execute through PyTorch or Candle without retraining.

## 5. Implement reusable Rust inference

After the minimal example works, implement a small reusable embedding component under the existing `backend/` structure.

Support:

- Single-sentence inference.
- Batch inference.
- Correct padding and truncation.
- Attention-mask-aware pooling.
- Normalized 384-dimensional embeddings.
- Explicit error handling.
- CPU-only execution.
- The exact model revision established in Chapter 2.

Avoid unnecessary traits, factories, services and architectural layers.

## 6. Basic verification

Add focused tests covering:

- Correct embedding dimensions.
- Finite numerical values.
- Unit-length normalized vectors.
- Identical sentence similarity.
- Related versus unrelated sentence similarity.
- Empty input.
- Unicode input.
- Padding and truncation.

Run the minimal Rust example and capture its actual output.

Demonstrate offline inference using cached model files.

Formal Python-to-Rust numerical parity testing belongs to Chapter 4. Do not claim numerical equivalence before that verification.

## 7. Write Chapter 3

Create `tutorial/03-rust-candle-inference.md`.

Include:

- Learning objectives.
- Dependency explanations.
- Setup instructions.
- Complete minimal Rust example.
- Step-by-step explanation of the inference pipeline.
- Actual execution results.
- Offline execution instructions.
- Comparison with the simple Python example.
- Explanation of the reusable Rust implementation.
- Lessons learned.
- Troubleshooting guidance.
- Preview of Chapter 4.

The reader should be able to reproduce the example without AI coding assistance.

## Constraints

- CPU only.
- Native Rust inference.
- No Python subprocesses.
- No Ollama.
- No remote inference APIs.
- No model training.
- No database.
- No web server.
- No frontend changes.
- Preserve Chapters 1 and 2.
- Do not introduce semantic search or BM25 yet.
- Do not begin Chapter 4.

## Completion criteria

- Rust implementation compiles.
- Minimal example executes successfully.
- Reusable embedding component works.
- Basic tests pass.
- Offline execution is verified.
- Chapter 3 contains actual execution results.
- Formatting and Clippy checks pass.
- Documentation and implementation are committed.
- Create the Chapter 3 milestone tag following the existing convention.

Report the files created, dependency versions, execution results, test results, limitations and Git revision.

Stop after Chapter 3. Do not push to the remote repository.