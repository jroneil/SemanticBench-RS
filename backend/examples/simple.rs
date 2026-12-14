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
