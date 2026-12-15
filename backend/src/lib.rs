//! CPU sentence embeddings using the pinned MiniLM model.
use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::bert::{BertModel, Config};
use hf_hub::{api::sync::ApiBuilder, Cache, Repo, RepoType};
use std::{error::Error, io, path::PathBuf};
use tokenizers::{PaddingParams, Tokenizer, TruncationParams};

pub type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;
pub const MODEL: &str = "sentence-transformers/all-MiniLM-L6-v2";
pub const REVISION: &str = "1110a243fdf4706b3f48f1d95db1a4f5529b4d41";

/// Resolve a pinned snapshot from the shared Hub cache or download it.
/// Set HF_HUB_OFFLINE=1 to prohibit network access.
fn model_file(name: &str) -> Result<PathBuf> {
    let cache = Cache::from_env();
    // Python's Hub cache stores commit snapshots without necessarily creating
    // a refs/<commit> file. Check that layout directly for cache sharing.
    let snapshot = cache
        .path()
        .join("models--sentence-transformers--all-MiniLM-L6-v2")
        .join("snapshots")
        .join(REVISION)
        .join(name);
    if snapshot.is_file() {
        return Ok(snapshot);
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

pub struct Embedder {
    model: BertModel,
    tokenizer: Tokenizer,
}

impl Embedder {
    pub fn load() -> Result<Self> {
        let device = Device::Cpu;
        let config: Config =
            serde_json::from_reader(std::fs::File::open(model_file("config.json")?)?)?;
        let mut tokenizer = Tokenizer::from_file(model_file("tokenizer.json")?)?;
        tokenizer.with_truncation(Some(TruncationParams {
            max_length: 256,
            ..Default::default()
        }))?;
        tokenizer.with_padding(Some(PaddingParams::default()));
        // Read the safetensors into owned bytes rather than using unsafe mmap.
        let weights = std::fs::read(model_file("model.safetensors")?)?;
        let builder = VarBuilder::from_buffered_safetensors(weights, DType::F32, &device)?;
        Ok(Self {
            model: BertModel::load(builder, &config)?,
            tokenizer,
        })
    }

    pub fn embed(&self, text: &str) -> Result<Vec<f32>> {
        Ok(self.embed_batch(&[text])?.remove(0))
    }

    /// Copy the inference tokenizer for inspecting untruncated passage boundaries.
    pub fn tokenizer(&self) -> Tokenizer {
        self.tokenizer.clone()
    }

    /// Inspect the exact tokenizer output used by inference.
    pub fn tokenize(&self, texts: &[&str]) -> Result<Vec<tokenizers::Encoding>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        self.tokenizer.encode_batch(texts.to_vec(), true)
    }

    /// An empty batch returns no embeddings; an empty string is tokenized normally.
    pub fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Ok(Vec::new());
        }
        let encodings = self.tokenize(texts)?;
        let batch = encodings.len();
        let length = encodings[0].len();
        let ids: Vec<u32> = encodings
            .iter()
            .flat_map(|e| e.get_ids().iter().copied())
            .collect();
        let masks: Vec<u32> = encodings
            .iter()
            .flat_map(|e| e.get_attention_mask().iter().copied())
            .collect();
        let device = &Device::Cpu;
        let ids = Tensor::from_vec(ids, (batch, length), device)?;
        let mask = Tensor::from_vec(masks, (batch, length), device)?;
        let token_types = ids.zeros_like()?;
        let hidden = self.model.forward(&ids, &token_types, Some(&mask))?;
        let mask = mask.to_dtype(DType::F32)?.unsqueeze(2)?;
        let sum = hidden.broadcast_mul(&mask)?.sum(1)?;
        let count = mask.sum(1)?;
        let pooled = sum.broadcast_div(&count)?;
        let norm = pooled.sqr()?.sum_keepdim(1)?.sqrt()?;
        let normalized = pooled.broadcast_div(&norm)?;
        Ok(normalized.to_vec2::<f32>()?)
    }
}

pub mod parity;

pub mod chunking;

pub mod context;

pub mod search;

pub mod bm25;

pub mod hybrid;

pub mod directory_index;

pub mod progress;

pub mod source;

pub mod api;

pub mod incremental;
