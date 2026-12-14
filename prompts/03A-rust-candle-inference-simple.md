# SemanticBench-RS — Complete Chapter 3 Reusable Rust Example

Review the existing Chapter 3 implementation in the repository.

The current chapter demonstrates the minimal Candle example thoroughly, but the reusable Rust embedding implementation receives only a brief explanation.

**Do not replace or remove the simple example.** It is intentionally included to demonstrate how native Rust inference works.

## Objective

Complete Chapter 3 by documenting and demonstrating the reusable Rust embedding implementation, equivalent in purpose to Python's `reference.py`.

### 1. Review existing files

- `backend/examples/simple.rs`
- `backend/src/lib.rs`
- `backend/tests/embeddings.rs`
- `reference-python/reference.py`
- `reference-python/fixtures/minilm.json`
- `tutorial/03-rust-candle-inference.md`

Reuse the existing `Embedder` rather than implementing a duplicate inference engine.

### 2. Add a complete Rust reference example

Create `backend/examples/reference.rs`.

Use the reusable `Embedder` from `backend/src/lib.rs`.

Match the nine input sentences used in Python's `reference.py`, including duplicates, Unicode, empty input and the long truncated sentence.

Generate:

- Nine 384-dimensional embeddings.
- The first five values of the first embedding.
- The first vector's L2 magnitude.
- A 9 × 9 cosine similarity matrix.
- Readable console output comparable to Python's reference output.

Also produce a JSON fixture, preferably at `backend/fixtures/minilm-rust.json`, containing the model revision, inputs, dimensions, full embeddings, cosine similarities and available runtime information.

Keep the schema comparable to the Python fixture where appropriate, but do not invent unavailable tokenizer metadata. Record precision and platform information accurately.

### 3. Expand the Chapter 3 tutorial

Retain all existing material.

Add a section titled **From the Simple Example to a Reusable Rust Embedder**.

Explain:

- Why we move from standalone demonstration code to a reusable library.
- How `Embedder::load()` initializes the model once.
- How `embed()` processes a single sentence.
- How `embed_batch()` processes multiple sentences.
- How padding and attention masks work.
- How mean pooling and L2 normalization produce sentence embeddings.
- How the example generates and saves reference data.
- How this implementation corresponds to Python's `reference.py`.

Include the complete `reference.rs` example, execution instructions, actual output and links to the reusable library and tests.

### 4. Verify behavior

Run:

- The existing simple Rust example.
- The new reusable reference example.
- Rust tests.
- Cargo formatting and Clippy.
- Offline execution using the existing cached model.

Capture actual results. Do not fabricate numerical values.

Check that the JSON fixture can be regenerated and that the reported values are finite and normalized.

Do not change the model revision, pooling algorithm, dependency versions or existing Python reference.

### 5. Preserve Chapter 4 boundaries

Chapter 3 should produce Rust output that Chapter 4 can compare against Python.

Do not implement formal Python–Rust numerical parity gates yet. That remains Chapter 4.

### 6. Completion

Update Chapter 3 and any applicable tutorial index or status references.

Commit the changes, report the files changed, verification results and revision, and stop.

Do not push without explicit approval.

## Important constraints

- Preserve `simple.rs` unchanged.
- Preserve the Python examples and existing fixtures.
- Reuse `backend/src/lib.rs`.
- No additional architectural layers.
- No web server, database or frontend.
- CPU only.
- Keep the chapter educational and reproducible.