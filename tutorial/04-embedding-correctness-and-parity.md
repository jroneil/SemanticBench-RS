# Chapter 4: Embedding correctness and numerical parity

> **Historical scope.** This chapter belongs to the Chapters 01–08 build sequence. The current checkout includes Phases 09–14. Existing Git checkpoint: `chapter-04`. For the current integrated application, see the [tutorial index](README.md) and the [Phase 14C reconciliation report](../docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md).

## Objectives and prerequisites

Verify that the Chapter 3 CPU Candle implementation follows the same preprocessing and produces numerically close results to the Chapter 2 Python reference. You need the pinned model cached, the Rust toolchain and dependencies from Chapter 3, and the committed [Python fixture](../reference-python/fixtures/minilm.json). Python is needed only to regenerate the Python fixture or run its tests; the Rust parity example itself does not invoke Python.

## Why compare?

Two implementations can both return 384 numbers yet disagree because of tokenization, padding, pooling, or normalization. The Python Sentence Transformers fixture provides a reproducible baseline, not an infallible oracle. We compare all nine inputs in order using the same model revision, vocabulary and tokenizer settings, special tokens, right padding to the longest batch member, right truncation at 256 tokens, attention masks, attention-mask-aware mean pooling, L2 normalization, CPU and float32. Identical token IDs and masks mean the same sequence lengths, padding positions, special tokens and truncation boundaries for this batch.

The Rust diagnostic calls the exact tokenizer used by `Embedder::embed_batch`; no second tokenizer implementation is substituted. Inputs include duplicates, semantically related and unrelated sentences, punctuation, Unicode, an empty string, and text longer than the limit. The fixture's metadata and dimensions are validated before inference.

## Floating-point tolerances and metrics

Different implementations can sum or multiply in different orders, and float32 rounds intermediate results. Exact byte equality is inappropriate for vectors even when both pipelines are correct. Before running the comparison, we adopted these stricter gates than the preliminary values in the [benchmark methodology](../docs/BENCHMARK-METHODOLOGY.md):

| Check | Acceptance |
|---|---|
| Token IDs and attention masks | Exact equality |
| Maximum absolute component difference | ≤ 0.0001 |
| Corresponding-vector cosine | ≥ 0.99999 |
| Maximum difference across the 9 × 9 similarity matrix | ≤ 0.0001 |
| Python and Rust vector magnitude deviation from 1 | ≤ 0.00001 |

Absolute difference is the size of a component's error. The maximum finds the worst of all 3,456 components; the mean summarizes their average error; root mean square error (RMSE) takes the square root of the mean squared error and gives larger errors more weight. For each sentence we also report its worst component error, each vector's L2 magnitude, and the cosine between the Python and Rust vectors. The similarity-matrix maximum compares all 81 pairwise sentence scores. A failure is investigated, not fixed by silently loosening a gate.

## Run the parity example

The complete example is below. It reads the committed fixture, loads the reusable model, delegates comparison to [parity.rs](../backend/src/parity.rs), prints the report, saves machine-readable evidence, and returns an error when a gate fails. Missing or incompatible inputs are errors as well.

```rust
use semanticbench::{
    parity::{run, Fixture},
    Embedder, Result,
};
use std::{env, fs, io, path::PathBuf};

fn main() -> Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let fixture_path = root.join("../reference-python/fixtures/minilm.json");
    let report_path = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("../benchmarks/parity-report.json"));
    let fixture = Fixture::read(&fixture_path)?;
    let model = Embedder::load()?;
    let report = run(&model, &fixture, "reference-python/fixtures/minilm.json")?;
    println!(
        "token IDs exact: {}; attention masks exact: {}",
        report.token_ids_match, report.attention_masks_match
    );
    for s in &report.per_sentence {
        println!(
            "{}: max error {:.9e}, cosine {:.9}, norms {:.9} / {:.9}",
            s.index, s.max_absolute_difference, s.cosine, s.python_norm, s.rust_norm
        );
    }
    println!(
        "max {:.9e}; mean {:.9e}; RMSE {:.9e}; matrix max {:.9e}",
        report.max_absolute_difference,
        report.mean_absolute_difference,
        report.rmse,
        report.max_similarity_matrix_difference
    );
    if let Some(parent) = report_path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        &report_path,
        format!("{}\n", serde_json::to_string_pretty(&report)?),
    )?;
    println!(
        "report: {}; {}",
        report_path.display(),
        if report.passed { "PASS" } else { "FAIL" }
    );
    if !report.passed {
        return Err(io::Error::other("parity acceptance gate failed").into());
    }
    Ok(())
}
```

From the repository root, using the Chapter 3 cache:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
HF_HUB_OFFLINE=1 cargo run --manifest-path backend/Cargo.toml --locked --offline --example parity -- /tmp/parity-debug.json
HF_HUB_OFFLINE=1 cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example parity -- /tmp/parity-release.json
```

Omit the path to write `benchmarks/parity-report.json` instead. The example needs the model files and Cargo dependencies cached for offline execution. `HF_HUB_OFFLINE=1` prevents model downloads; Cargo's `--offline` prevents dependency downloads. Neither command needs Python installed.

## Observed results

On Ubuntu 26.04.1, x86_64, Rust 1.100.0, using the committed Python 3.14.4 fixture and model revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`, both debug and release runs passed. The fixture's SHA-256 was `0847e564cf8823c4c5d46ca36f3d411c38c6cdc248560bf88b4d7255aa3d1ea3`. Reports from the runs are [debug](../benchmarks/parity-report.json) and [release](../benchmarks/parity-report-release.json); the JSON records per-sentence errors, norms, tolerances, software and platform details.

| Measurement | Python reference vs Rust Candle | Gate |
|---|---:|---:|
| Token IDs / masks | Exact / exact | Exact |
| Maximum component error | 2.123415470e-7 | ≤ 1e-4 |
| Mean component error | 3.621838699e-8 | Reported |
| RMSE | 4.687724358e-8 | Reported |
| Maximum similarity-matrix error | 4.768371582e-7 | ≤ 1e-4 |
| Corresponding-vector cosine | 1.000000000 when printed to 9 decimals for each input | ≥ 0.99999 |

The debug and release runs printed the same summary on this machine. These are correctness observations, not performance measurements. Python uses optimized native PyTorch operations; an unoptimized Rust debug build is not a fair performance comparison. Formal performance work belongs to Chapter 9.

## Regression checks

```sh
HF_HUB_OFFLINE=1 OMP_NUM_THREADS=1 reference-python/.venv/bin/python -m unittest discover -s reference-python -v
HF_HUB_OFFLINE=1 cargo test --manifest-path backend/Cargo.toml --locked --offline
cargo fmt --manifest-path backend/Cargo.toml --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings
```

The existing Python and Rust tests check individual and batched inference, duplicates, related and unrelated examples, empty input, Unicode, padding, truncation and repeatability. [Parity regression tests](../backend/tests/parity.rs) exercise fixture compatibility and exact tokens, compare all vectors and similarities, and deliberately alter embeddings, similarity values, IDs and masks to show that the gates fail. Missing model files or fixtures are not skipped. The Python test deliberately tokenizes an overlong input without truncation and may emit a warning; it does not run the untruncated input through the model.

## Troubleshooting and limitations

- Missing cache files: run Chapter 3 online once with the same `HF_HOME`, then retry offline.
- Incompatible fixture: check revision, CPU/float32, input ordering, tokenizer settings and dimensions. Regenerate only from the documented pinned Python environment.
- Token mismatch: inspect special tokens, right padding, truncation and batch length before investigating floats.
- Numeric failure: verify the model revision, pooling, normalization, precision and software versions. Compare the per-sentence report and investigate before changing tolerances.

Agreement covers these inputs and this environment; it does not prove semantic retrieval quality or correctness for every input or platform. Chapter 5 will use sentence embeddings to rank a small corpus; no retrieval implementation is introduced here.

## Chapter navigation

**Previous:** [Chapter 3 — Rust and Candle inference](03-rust-candle-inference.md) · **Tutorial index:** [tutorial/README.md](README.md) · **Next:** [Chapter 5 — Local semantic search](05-semantic-document-search.md)
