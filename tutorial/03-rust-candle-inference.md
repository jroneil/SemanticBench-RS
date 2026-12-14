# Chapter 3: Native Rust inference with Candle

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

## Troubleshooting and lessons learned

- If a cached file is missing in offline mode, run online once with the same `HF_HOME` or restore the complete pinned snapshot. A different cached revision is not sufficient.
- If Cargo cannot download crates, check network access; after downloading them use `--locked --offline`.
- If native dependency compilation fails, install the standard C/C++ toolchain for your platform. No system package was installed for this chapter.
- CPU debug builds can be slow for a padded batch containing a 256-token input. The model is loaded from local weights and inference stays on your machine.

You have seen each step that turns text into comparable embeddings and built a small reusable CPU component. Chapter 4 will compare tokenization and numerical output against the pinned Python fixtures; no formal parity result is claimed here.
