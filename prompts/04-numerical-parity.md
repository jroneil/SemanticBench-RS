# SemanticBench-RS — Chapter 4: Embedding Correctness and Numerical Parity

## Objective

Establish reproducible numerical agreement between the Python Sentence Transformers reference implementation and the native Rust Candle implementation.

This chapter must demonstrate how to validate an alternative inference engine using deterministic reference data, explicit tolerances and automated tests.

Maintain the tutorial-first approach. Explain what we are testing, why it matters and how the reader can reproduce the results independently.

## 1. Review the existing implementation

Read:

- `AGENTS.md`
- Project architecture and implementation documents.
- Chapters 1–3.
- `reference-python/simple.py`
- `reference-python/reference.py`
- `reference-python/test_reference.py`
- `reference-python/fixtures/minilm.json`
- `backend/examples/simple.rs`
- `backend/examples/reference.rs`
- `backend/src/lib.rs`
- `backend/tests/embeddings.rs`
- `backend/fixtures/minilm-rust.json`

Preserve the existing model revision, dependencies, examples and architecture.

## 2. Establish the parity contract

Document the conditions required for a meaningful comparison:

- Identical pretrained model revision.
- Identical input sentences and ordering.
- Identical tokenizer vocabulary and configuration.
- Identical special tokens.
- Identical padding and truncation policies.
- Identical attention masks.
- Identical attention-mask-aware mean pooling.
- Identical L2 normalization.
- CPU execution with float32 precision.

Explain why floating-point calculations across different inference engines may produce small numerical differences.

Do not require byte-for-byte equality for floating-point values.

## 3. Tokenization parity

Expose the actual Rust tokenization results through a small, reusable diagnostic mechanism.

Compare Python and Rust:

- Token IDs.
- Attention masks.
- Sequence lengths.
- Padding positions.
- Special tokens.
- Truncation boundaries.

Require exact equality for token IDs and attention masks when using the same batch configuration.

Use the existing nine reference inputs, including:

- Related sentences.
- Unrelated sentences.
- Duplicate sentences.
- Unicode and punctuation.
- Empty strings.
- Long inputs exceeding the 256-token limit.

Do not duplicate tokenizer logic solely for testing. Validate the tokenizer actually used by the Rust inference component.

## 4. Embedding numerical parity

Compare all 3,456 embedding components across the nine 384-dimensional vectors.

Calculate and report:

- Maximum absolute difference.
- Mean absolute difference.
- Root mean square error.
- Per-sentence maximum absolute difference.
- Cosine similarity between corresponding Python and Rust embeddings.
- L2 magnitude of each vector.
- Maximum absolute difference across the complete cosine similarity matrices.

Establish explicit acceptance tolerances before evaluating the results.

Review the existing benchmark methodology for approved tolerances. If none are established, use these proposed initial gates:

- Maximum embedding component absolute difference: 1e-4.
- Corresponding Python–Rust embedding cosine similarity: at least 0.99999.
- Maximum cosine similarity matrix difference: 1e-4.
- Unit-vector magnitude deviation: no more than 1e-5.
- Token IDs and attention masks: exact equality.

Do not silently relax tolerances to obtain passing results.

If a gate fails, investigate the underlying cause and document the findings.

## 5. Behavioral parity

Verify that both implementations exhibit consistent behavior for:

- Single-sentence inference.
- Batched inference.
- Identical sentences.
- Related versus unrelated sentences.
- Empty strings.
- Unicode.
- Padding invariance.
- Truncation invariance.
- Repeated execution.

Distinguish numerical correctness from semantic retrieval quality. Agreement between inference engines does not establish that the model is suitable for every search task.

## 6. Create a runnable parity example

Create `backend/examples/parity.rs`.

The example should:

- Load the existing Python reference fixture.
- Execute the reusable Rust `Embedder`.
- Validate fixture metadata and input compatibility.
- Compare actual Rust tokenization and embeddings against Python.
- Calculate numerical error metrics.
- Print a readable per-sentence comparison.
- Print an overall PASS or FAIL result.
- Return a nonzero exit status when any acceptance gate fails.

Reuse existing implementation code.

Keep the example readable enough to include in the tutorial.

The parity example must run without Python being installed, provided the committed Python fixture and required model files are available.

## 7. Automated regression tests

Create `backend/tests/parity.rs`.

Add focused automated tests for:

- Model and fixture compatibility.
- Exact tokenizer parity.
- Embedding component parity.
- Corresponding vector cosine similarity.
- Similarity matrix parity.
- Padding and truncation behavior.
- Repeatability.
- Rejection of malformed or incompatible fixtures.
- Detection of deliberately altered reference values.

Include negative tests demonstrating that the parity checks actually detect incorrect results.

Do not silently skip required tests when fixtures or cached model files are missing.

## 8. Generate reproducible evidence

Produce a machine-readable parity report containing:

- Model identifier and revision.
- Reference fixture identity.
- Rust and Python dependency information where available.
- Execution environment.
- Acceptance tolerances.
- Observed numerical differences.
- Per-sentence results.
- Overall acceptance status.

Store the report in an appropriate location under `benchmarks/` or `backend/fixtures/`.

Use actual measured results. Do not fabricate evidence.

Preserve the original Python reference fixture.

## 9. Debug versus release execution

Run the parity example in both debug and release modes.

Record whether both compilation profiles satisfy the numerical acceptance gates.

Include a brief observation about execution time if useful, but do not present these observations as formal performance benchmarks.

Explain that Python uses optimized native PyTorch operations and that Rust debug builds are not appropriate for performance comparisons.

Formal performance benchmarking remains Chapter 9.

Do not introduce performance optimizations during this chapter.

## 10. Write Chapter 4

Create:

`tutorial/04-embedding-correctness-and-parity.md`

Include:

- Learning objectives.
- Why numerical parity matters.
- The Python reference as a verification baseline.
- Tokenization parity.
- Floating-point precision and tolerances.
- Explanation of the error metrics.
- Complete runnable parity example.
- Automated regression tests and their purpose.
- Actual observed results.
- A Python versus Rust comparison table.
- Debug versus release observations.
- Offline execution instructions.
- Troubleshooting guidance.
- Limitations of numerical parity.
- Preview of Chapter 5.

Explain the mathematics in accessible language for experienced software developers who are new to machine learning.

## 11. Verification and completion

Execute:

- Existing Python reference tests.
- Existing Rust behavioral tests.
- New Rust parity tests.
- The parity example in debug mode.
- The parity example in release mode.
- Offline execution.
- Cargo formatting checks.
- Clippy with warnings treated as errors.

Update the tutorial index, README and implementation status documents.

Commit the implementation, documentation and verified evidence.

Create the Chapter 4 milestone tag following the existing convention.

Report:

- Files created and modified.
- Actual numerical differences.
- Acceptance tolerances.
- Tokenization parity results.
- Test results.
- Debug and release observations.
- Remaining limitations.
- Git revision.

## Constraints

- Preserve Chapters 1–3.
- Preserve the simple examples.
- Preserve the original Python reference fixture.
- Do not change model revision or dependency versions without explicit approval.
- CPU only.
- No Python subprocesses in Rust.
- No Ollama.
- No remote inference APIs.
- No database, web server or frontend changes.
- No premature performance optimization.
- No unnecessary architectural abstractions.
- Do not begin Chapter 5.

Stop after completing Chapter 4. Do not push without explicit approval.