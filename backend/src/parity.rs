//! Compare a pinned Python fixture with the actual Rust inference pipeline.
use crate::{Embedder, Result, MODEL, REVISION};
use serde::{Deserialize, Serialize};
use std::{fs, io, path::Path};

pub const COMPONENT_LIMIT: f64 = 1e-4;
pub const COSINE_MIN: f64 = 0.99999;
pub const MATRIX_LIMIT: f64 = 1e-4;
pub const NORM_LIMIT: f64 = 1e-5;

#[derive(Clone, Deserialize)]
pub struct Fixture {
    pub model: String,
    pub revision: String,
    pub python: String,
    pub dependencies: serde_json::Value,
    pub device: String,
    pub precision: String,
    pub tokenizer: serde_json::Value,
    pub pooling: String,
    pub normalization: String,
    pub sentences: Vec<String>,
    pub input_ids: Vec<Vec<u32>>,
    pub attention_masks: Vec<Vec<u32>>,
    pub embeddings: Vec<Vec<f64>>,
    pub cosine_similarity: Vec<Vec<f64>>,
}

fn invalid(message: &str) -> Box<dyn std::error::Error + Send + Sync> {
    io::Error::new(io::ErrorKind::InvalidData, message.to_owned()).into()
}

impl Fixture {
    pub fn read(path: &Path) -> Result<Self> {
        let fixture: Self = serde_json::from_reader(fs::File::open(path)?)?;
        fixture.validate()?;
        Ok(fixture)
    }
    pub fn validate(&self) -> Result<()> {
        let expected = vec![
            "The equipment requires maintenance.".to_owned(),
            "The machine needs servicing.".to_owned(),
            "The operator inspected the measuring instrument.".to_owned(),
            "The purchase order was approved.".to_owned(),
            "The dog is playing outside.".to_owned(),
            "The equipment requires maintenance.".to_owned(),
            "Café gauges read 20°C — проверка!".to_owned(),
            "".to_owned(),
            "calibration ".repeat(300),
        ];
        let tokenizer = serde_json::json!({"max_length":256,"padding":"longest in batch","padding_side":"right","truncation":true,"truncation_side":"right","add_special_tokens":true,"pad_token_id":0});
        if self.model != MODEL
            || self.revision != REVISION
            || self.device != "cpu"
            || self.precision != "float32"
            || self.pooling != "attention-mask mean"
            || self.normalization != "L2"
            || self.tokenizer != tokenizer
            || self.sentences != expected
        {
            return Err(invalid(
                "fixture model, inputs, or preprocessing incompatible",
            ));
        }
        let n = self.sentences.len();
        if self.input_ids.len() != n
            || self.attention_masks.len() != n
            || self.embeddings.len() != n
            || self.cosine_similarity.len() != n
            || self.input_ids.iter().any(|v| v.len() != 256)
            || self
                .attention_masks
                .iter()
                .any(|v| v.len() != 256 || v.iter().any(|x| *x > 1))
            || self
                .embeddings
                .iter()
                .any(|v| v.len() != 384 || v.iter().any(|x| !x.is_finite()))
            || self
                .cosine_similarity
                .iter()
                .any(|v| v.len() != n || v.iter().any(|x| !x.is_finite()))
        {
            return Err(invalid("malformed fixture dimensions or non-finite values"));
        }
        Ok(())
    }
}

#[derive(Serialize)]
pub struct SentenceResult {
    pub index: usize,
    pub max_absolute_difference: f64,
    pub cosine: f64,
    pub python_norm: f64,
    pub rust_norm: f64,
}
#[derive(Serialize)]
pub struct Report {
    pub model: String,
    pub revision: String,
    pub reference_fixture: String,
    pub python: String,
    pub python_dependencies: serde_json::Value,
    pub rust_dependencies: serde_json::Value,
    pub environment: serde_json::Value,
    pub tolerances: serde_json::Value,
    pub token_ids_match: bool,
    pub attention_masks_match: bool,
    pub max_absolute_difference: f64,
    pub mean_absolute_difference: f64,
    pub rmse: f64,
    pub max_similarity_matrix_difference: f64,
    pub per_sentence: Vec<SentenceResult>,
    pub passed: bool,
}
fn norm(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}
fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

pub fn compare(
    f: &Fixture,
    ids: &[Vec<u32>],
    masks: &[Vec<u32>],
    rust: &[Vec<f32>],
    fixture_identity: &str,
) -> Result<Report> {
    f.validate()?;
    let n = f.sentences.len();
    if rust.len() != n
        || rust
            .iter()
            .any(|v| v.len() != 384 || v.iter().any(|x| !x.is_finite()))
    {
        return Err(invalid("malformed Rust embeddings"));
    }
    let token_ids_match = ids == f.input_ids;
    let attention_masks_match = masks == f.attention_masks;
    let mut max_diff = 0_f64;
    let mut total = 0_f64;
    let mut squares = 0_f64;
    let mut per = Vec::new();
    let vectors: Vec<Vec<f64>> = rust
        .iter()
        .map(|v| v.iter().map(|x| *x as f64).collect())
        .collect();
    for (i, (p, r)) in f.embeddings.iter().zip(&vectors).enumerate() {
        let mut local = 0_f64;
        for (a, b) in p.iter().zip(r) {
            let d = (a - b).abs();
            local = local.max(d);
            max_diff = max_diff.max(d);
            total += d;
            squares += d * d;
        }
        let pn = norm(p);
        let rn = norm(r);
        let cosine = if pn > 0. && rn > 0. {
            dot(p, r) / (pn * rn)
        } else {
            0.
        };
        per.push(SentenceResult {
            index: i,
            max_absolute_difference: local,
            cosine,
            python_norm: pn,
            rust_norm: rn,
        });
    }
    let mut matrix_diff = 0_f64;
    for (i, a) in vectors.iter().enumerate() {
        for (j, b) in vectors.iter().enumerate() {
            let denom = norm(a) * norm(b);
            let sim = if denom > 0. { dot(a, b) / denom } else { 0. };
            matrix_diff = matrix_diff.max((sim - f.cosine_similarity[i][j]).abs());
        }
    }
    let count = (n * 384) as f64;
    let passed = token_ids_match
        && attention_masks_match
        && max_diff <= COMPONENT_LIMIT
        && matrix_diff <= MATRIX_LIMIT
        && per.iter().all(|p| {
            p.cosine >= COSINE_MIN
                && (p.python_norm - 1.).abs() <= NORM_LIMIT
                && (p.rust_norm - 1.).abs() <= NORM_LIMIT
        });
    Ok(Report {
        model: MODEL.into(),
        revision: REVISION.into(),
        reference_fixture: fixture_identity.into(),
        python: f.python.clone(),
        python_dependencies: f.dependencies.clone(),
        rust_dependencies: serde_json::json!({"candle":"0.11.1","hf-hub":"0.4.3","tokenizers":"0.22.2","serde":"1.0.228","serde_json":"1.0.149"}),
        environment: serde_json::json!({"os":std::env::consts::OS,"architecture":std::env::consts::ARCH,"device":"cpu","precision":"float32","profile": if cfg!(debug_assertions) {"debug"} else {"release"}}),
        tolerances: serde_json::json!({"max_component_absolute_difference":COMPONENT_LIMIT,"min_corresponding_cosine":COSINE_MIN,"max_matrix_absolute_difference":MATRIX_LIMIT,"max_norm_deviation":NORM_LIMIT,"token_ids_and_masks":"exact"}),
        token_ids_match,
        attention_masks_match,
        max_absolute_difference: max_diff,
        mean_absolute_difference: total / count,
        rmse: (squares / count).sqrt(),
        max_similarity_matrix_difference: matrix_diff,
        per_sentence: per,
        passed,
    })
}

pub fn run(model: &Embedder, fixture: &Fixture, identity: &str) -> Result<Report> {
    let inputs: Vec<&str> = fixture.sentences.iter().map(String::as_str).collect();
    let encodings = model.tokenize(&inputs)?;
    let ids: Vec<Vec<u32>> = encodings.iter().map(|e| e.get_ids().to_vec()).collect();
    let masks: Vec<Vec<u32>> = encodings
        .iter()
        .map(|e| e.get_attention_mask().to_vec())
        .collect();
    let vectors = model.embed_batch(&inputs)?;
    compare(fixture, &ids, &masks, &vectors, identity)
}
