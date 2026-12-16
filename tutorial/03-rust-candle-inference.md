# Chapter 3: Native Rust inference with Candle

> **Historical scope.** This chapter belongs to the Chapters 01–08 build sequence. The current checkout includes Phases 09–14. Existing Git checkpoint: `chapter-03`. For the current integrated application, see the [tutorial index](README.md) and the [Phase 14C reconciliation report](../docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md).

## Objectives and prerequisites

Run the same pretrained MiniLM model as Chapter 2 directly in Rust on a CPU. You will follow the path from text to normalized vectors, compare sentences using cosine similarity, and use a small reusable embedder. Complete Chapters 1 and 2 first. You need Rust and Cargo, a C/C++ build toolchain, an internet connection for the initial crate and model downloads, and the repository checkout. This chapter was run on Ubuntu 26.04.1 with Rust and Cargo 1.100.0. No GPU, Python subprocess, or hosted inference API is needed.

## Dependencies

[Cargo.toml](../backend/Cargo.toml) pins direct dependencies and [Cargo.lock](../backend/Cargo.lock) locks their transitive versions. `candle-core` supplies CPU tensors and operations; `candle-nn` loads weights into model layers; `candle-transformers` implements the BERT encoder. These take the roles played by PyTorch and Transformers in Python. `hf-hub` resolves and downloads model files; `tokenizers` turns text into token IDs and masks; `serde` and `serde_json` support structured configuration data. All three Candle crates are 0.11.1; hf-hub is 0.4.3, tokenizers 0.22.2, serde 1.0.228, and serde_json 1.0.149. The Hub client uses its synchronous Rust TLS feature, avoiding system OpenSSL development headers.

## Setup and run

From the repository root:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
cargo run --manifest-path backend/Cargo.toml --locked --example simple
```

`HF_HOME` points to the same cache used in Chapter 2. The example first checks the pinned snapshot in that cache, then downloads missing files from the public Hub. If you use the default location, omit `HF_HOME`; the cache is normally `~/.cache/huggingface/hub`. The immutable revision is `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`. It loads `config.json`, `tokenizer.json`, and `model.safetensors`; weights are read into memory rather than memory-mapped. The first build and download require internet access.

## Complete minimal example

This self-contained [example](../backend/examples/simple.rs) uses the same sentences as Chapter 2's `simple.py`:

```rust
use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::bert::{BertModel, Config};
use hf_hub::{api::sync::ApiBuilder, Cache, Repo, RepoType};
use std::{error::Error, io, path::PathBuf};
use tokenizers::{PaddingParams, Tokenizer, TruncationParams};

const MODEL: &str = "sentence-transformers/all-MiniLM-L6-v2";
const REVISION: &str = "1110a243fdf4706b3f48f1d95db1a4f5529b4d41";
type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

fn model_file(name: &str) -> Result<PathBuf> {
    let cache = Cache::from_env();
    let path = cache
        .path()
        .join("models--sentence-transformers--all-MiniLM-L6-v2")
        .join("snapshots")
        .join(REVISION)
        .join(name);
    if path.is_file() {
        return Ok(path);
    }
    if std::env::var("HF_HUB_OFFLINE").as_deref() == Ok("1") {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("missing cached model file: {name}"),
        )
        .into());
    }
    let repo = Repo::with_revision(MODEL.to_owned(), RepoType::Model, REVISION.to_owned());
    Ok(ApiBuilder::from_env().build()?.repo(repo).get(name)?)
}

fn main() -> Result<()> {
    let device = Device::Cpu;
    let config: Config = serde_json::from_reader(std::fs::File::open(model_file("config.json")?)?)?;
    let mut tokenizer = Tokenizer::from_file(model_file("tokenizer.json")?)?;
    tokenizer.with_truncation(Some(TruncationParams {
        max_length: 256,
        ..Default::default()
    }))?;
    tokenizer.with_padding(Some(PaddingParams::default()));
    let weights = std::fs::read(model_file("model.safetensors")?)?;
    let builder = VarBuilder::from_buffered_safetensors(weights, DType::F32, &device)?;
    let model = BertModel::load(builder, &config)?;

    let sentences = [
        "The machine needs maintenance.",
        "The equipment requires servicing.",
        "The dog is playing outside.",
    ];
    let encodings = tokenizer.encode_batch(sentences.to_vec(), true)?;
    let (batch, length) = (encodings.len(), encodings[0].len());
    let ids: Vec<u32> = encodings
        .iter()
        .flat_map(|e| e.get_ids().iter().copied())
        .collect();
    let masks: Vec<u32> = encodings
        .iter()
        .flat_map(|e| e.get_attention_mask().iter().copied())
        .collect();
    let ids = Tensor::from_vec(ids, (batch, length), &device)?;
    let mask = Tensor::from_vec(masks, (batch, length), &device)?;
    let token_types = ids.zeros_like()?;
    let hidden = model.forward(&ids, &token_types, Some(&mask))?;
    let mask = mask.to_dtype(DType::F32)?.unsqueeze(2)?;
    let pooled = hidden
        .broadcast_mul(&mask)?
        .sum(1)?
        .broadcast_div(&mask.sum(1)?)?;
    let normalized = pooled.broadcast_div(&pooled.sqr()?.sum_keepdim(1)?.sqrt()?)?;
    let vectors = normalized.to_vec2::<f32>()?;
    println!(
        "Embedding dimensions: ({}, {})",
        vectors.len(),
        vectors[0].len()
    );
    println!("First five values: {:?}", &vectors[0][..5]);
    println!("Cosine similarity:");
    for a in &vectors {
        let row: Vec<f32> = vectors
            .iter()
            .map(|b| a.iter().zip(b).map(|(x, y)| x * y).sum())
            .collect();
        println!("{row:?}");
    }
    Ok(())
}
```

## From text to similarity

1. **Input text:** the three sentences are ordinary strings.
2. **Tokenization:** the tokenizer uses the model's vocabulary and adds special tokens. It truncates on the right to 256 tokens, including special tokens, and pads the batch on the right to its longest sequence.
3. **IDs and attention masks:** token IDs identify vocabulary entries; the mask marks real tokens with 1 and padding with 0.
4. **Input tensors:** IDs and masks become two-dimensional batch-by-sequence tensors. BERT also receives zero-valued token-type IDs.
5. **Transformer forward pass:** Candle's BERT model runs on `Device::Cpu` using the pretrained weights, with the mask supplied to attention.
6. **Token-level hidden states:** the result contains a 384-number contextual representation for each token, not yet one vector per sentence.
7. **Mean pooling:** multiply by the expanded attention mask, sum over tokens, and divide by the number of unmasked tokens. Padding therefore does not affect the average; special tokens are included.
8. **L2 normalization:** divide each pooled vector by its length to make it a unit vector.
9. **Sentence embedding:** each input now has 384 numbers. These learned coordinates collectively represent the sentence; they are not individually named concepts.
10. **Cosine similarity:** for unit vectors, the dot product gives cosine similarity. Values closer to one indicate more aligned directions, not probabilities.

Python's `model.encode()` performs tokenization, batching, transformer inference, pooling, and this model's normalization automatically. Rust makes those operations visible. The pretrained weights are learned numbers, while PyTorch and Candle are inference engines that execute compatible model operations. Both can load the same model without retraining; matching results still requires explicit verification.

## Observed result

The following output was observed on the development machine using cached files and CPU float32 inference:

```text
Embedding dimensions: (3, 384)
First five values: [-0.052897964, 0.0214386, 0.06014177, 0.018711353, -0.017630378]
Cosine similarity:
[1.0000001, 0.6569411, 0.09155611]
[0.6569411, 1.0000002, 0.020725321]
[0.09155611, 0.020725321, 0.9999998]
```

The first two maintenance sentences score higher together than the first and the dog sentence. Diagonal scores are approximately one; rounding can move them slightly. Chapter 2's Python output has similar values, but this observation is not a formal parity test.

## Offline inference and checks

After the pinned snapshot and Cargo dependencies have been cached, run:

```sh
HF_HUB_OFFLINE=1 cargo run --manifest-path backend/Cargo.toml --locked --offline --example simple
HF_HUB_OFFLINE=1 cargo test --manifest-path backend/Cargo.toml --locked --offline
cargo fmt --manifest-path backend/Cargo.toml --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings
```

`HF_HUB_OFFLINE=1` makes this program reject missing model files instead of requesting them; Cargo's `--offline` independently disables dependency network access. Offline execution was verified using Chapter 2's cache and produced the output above. Keep the `HF_HOME` value from setup when running these commands.

## Reusable embedding component

[backend/src/lib.rs](../backend/src/lib.rs) contains `Embedder::load`, `embed` for one string, and `embed_batch` for a slice. It loads the model once, returns explicit errors, and uses the same CPU, tokenizer, mask, pooling and normalization as the example. An empty batch returns an empty vector; an empty string is processed normally with special tokens. The focused [test](../backend/tests/embeddings.rs) exercises dimensions, finite values, unit norms, duplicate and related inputs, Unicode, padding, truncation and empty input. It compares single and padded batch output within `1e-5`; that is a behavioral check, not Python–Rust parity.

## From the Simple Example to a Reusable Rust Embedder

The standalone example exposes every inference step. A reusable library lets several programs use the same steps without copying the model-loading and inference code. In [the library](../backend/src/lib.rs), `Embedder::load()` resolves the pinned model, tokenizer and configuration once and keeps them in memory. `embed()` takes one sentence; `embed_batch()` takes several. Both return vectors or an error. An empty batch returns no vectors, while an empty sentence is still tokenized with special tokens.

For a batch, shorter token sequences are padded on the right to match the longest. Attention masks tell the transformer and pooling step which positions are padding. The library averages only unmasked token representations and L2-normalizes each result. This produces one 384-dimensional sentence embedding per input, just as described in the simple example.

The following complete [reference example](../backend/examples/reference.rs) calls the existing `Embedder`, rather than implementing inference again. Like [Python's reference.py](../reference-python/reference.py), it encodes nine inputs including a duplicate, Unicode, an empty string and a long truncated sentence. It computes a similarity matrix and writes the model ID and revision, inputs, dimensions, full embeddings, similarities, pooling and normalization, device, precision and platform to JSON. It does not expose token IDs or masks, so the Rust fixture does not claim to contain them. The Python fixture has additional tokenizer and dependency metadata. This Rust output prepares data for Chapter 4; it is not a Python–Rust parity test.

```rust
use semanticbench::{Embedder, Result, MODEL, REVISION};
use serde::Serialize;
use std::{env, fs, io, path::PathBuf};

#[derive(Serialize)]
struct Fixture {
    model: &'static str,
    revision: &'static str,
    device: &'static str,
    precision: &'static str,
    os: &'static str,
    architecture: &'static str,
    pooling: &'static str,
    normalization: &'static str,
    sentences: Vec<String>,
    dimensions: [usize; 2],
    embeddings: Vec<Vec<f32>>,
    cosine_similarity: Vec<Vec<f32>>,
}

fn main() -> Result<()> {
    let output = env::args_os().nth(1).map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fixtures/minilm-rust.json")
    });
    let sentences = vec![
        "The equipment requires maintenance.".to_string(),
        "The machine needs servicing.".to_string(),
        "The operator inspected the measuring instrument.".to_string(),
        "The purchase order was approved.".to_string(),
        "The dog is playing outside.".to_string(),
        "The equipment requires maintenance.".to_string(),
        "Café gauges read 20°C — проверка!".to_string(),
        "".to_string(),
        "calibration ".repeat(300),
    ];
    let model = Embedder::load()?;
    let inputs: Vec<&str> = sentences.iter().map(String::as_str).collect();
    let embeddings = model.embed_batch(&inputs)?;
    if embeddings.len() != sentences.len()
        || embeddings
            .iter()
            .any(|v| v.len() != 384 || v.iter().any(|x| !x.is_finite()))
    {
        return Err(io::Error::other("invalid embedding dimensions or non-finite values").into());
    }
    let cosine_similarity: Vec<Vec<f32>> = embeddings
        .iter()
        .map(|a| {
            embeddings
                .iter()
                .map(|b| a.iter().zip(b).map(|(x, y)| x * y).sum())
                .collect()
        })
        .collect();
    let magnitude = embeddings[0].iter().map(|v| v * v).sum::<f32>().sqrt();
    let fixture = Fixture {
        model: MODEL,
        revision: REVISION,
        device: "cpu",
        precision: "float32",
        os: env::consts::OS,
        architecture: env::consts::ARCH,
        pooling: "attention-mask mean",
        normalization: "L2",
        dimensions: [embeddings.len(), embeddings[0].len()],
        sentences,
        embeddings,
        cosine_similarity,
    };
    if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        &output,
        format!("{}\n", serde_json::to_string_pretty(&fixture)?),
    )?;
    println!(
        "shape: {} x {}",
        fixture.dimensions[0], fixture.dimensions[1]
    );
    println!("first five: {:?}", &fixture.embeddings[0][..5]);
    println!("first magnitude: {magnitude:.8}");
    println!("cosine similarity:");
    for row in &fixture.cosine_similarity {
        for value in row {
            print!(" {value:8.4}");
        }
        println!();
    }
    println!("fixture: {}", output.display());
    Ok(())
}
```

From the repository root, with `HF_HOME` set as in the setup above, run:

```sh
cargo run --manifest-path backend/Cargo.toml --locked --example reference
```

By default the program writes [backend/fixtures/minilm-rust.json](../backend/fixtures/minilm-rust.json), replacing that file if it exists. To keep the committed fixture untouched, pass another output path after `--`. Once the model and dependencies are cached, this command runs fully offline:

```sh
HF_HUB_OFFLINE=1 cargo run --manifest-path backend/Cargo.toml --locked --offline --example reference -- /tmp/minilm-rust.json
```

The following output was observed on the development machine with the cached model, CPU and float32. The final path is abbreviated here; the program prints the selected path. Small numerical differences can occur on other machines.

```text
shape: 9 x 384
first five: [-0.04496204, 0.040000137, 0.06322201, -0.012934706, -0.016992863]
first magnitude: 1.00000012
cosine similarity:
   1.0000   0.6639   0.3156   0.0699   0.0621   1.0000   0.0685   0.0866   0.1203
   0.6639   1.0000   0.3460   0.1479   0.0783   0.6639   0.0677   0.1366   0.0354
   0.3156   0.3460   1.0000   0.1177  -0.0158   0.3156   0.2156   0.0415   0.0489
   0.0699   0.1479   0.1177   1.0000  -0.0081   0.0699   0.0268   0.1777   0.0361
   0.0621   0.0783  -0.0158  -0.0081   1.0000   0.0621  -0.0359  -0.0068  -0.0572
   1.0000   0.6639   0.3156   0.0699   0.0621   1.0000   0.0685   0.0866   0.1203
   0.0685   0.0677   0.2156   0.0268  -0.0359   0.0685   1.0000  -0.0141   0.1665
   0.0866   0.1366   0.0415   0.1777  -0.0068   0.0866  -0.0141   1.0000  -0.0029
   0.1203   0.0354   0.0489   0.0361  -0.0572   0.1203   0.1665  -0.0029   1.0000
fixture: .../backend/fixtures/minilm-rust.json
```

The first and sixth inputs are identical, so their similarity is approximately one. The [library tests](../backend/tests/embeddings.rs) also check normalization, padding, truncation and other input behavior. Run the checks in the preceding section after changing the example or library.

## Troubleshooting and lessons learned

- If a cached file is missing in offline mode, run online once with the same `HF_HOME` or restore the complete pinned snapshot. A different cached revision is not sufficient.
- If Cargo cannot download crates, check network access; after downloading them use `--locked --offline`.
- If native dependency compilation fails, install the standard C/C++ toolchain for your platform. No system package was installed for this chapter.
- CPU debug builds can be slow for a padded batch containing a 256-token input. The model is loaded from local weights and inference stays on your machine.

You have seen each step that turns text into comparable embeddings and built a small reusable CPU component. Chapter 4 will compare tokenization and numerical output against the pinned Python fixtures; no formal parity result is claimed here.

## Chapter navigation

**Previous:** [Chapter 2 — Python reference embeddings](02-python-reference.md) · **Tutorial index:** [tutorial/README.md](README.md) · **Next:** [Chapter 4 — Embedding correctness and parity](04-embedding-correctness-and-parity.md)
