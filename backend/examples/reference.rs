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
