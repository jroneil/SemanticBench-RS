use semanticbench::{Embedder, Result};

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

#[test]
fn cpu_embeddings_and_input_handling() -> Result<()> {
    let model = Embedder::load()?;
    let long = "calibration ".repeat(300);
    let inputs = [
        "The machine needs maintenance.",
        "The equipment requires servicing.",
        "The dog is playing outside.",
        "The machine needs maintenance.",
        "",
        "Café gauges read 20°C — проверка!",
        long.as_str(),
    ];
    let vectors = model.embed_batch(&inputs)?;
    assert_eq!(vectors.len(), inputs.len());
    for vector in &vectors {
        assert_eq!(vector.len(), 384);
        assert!(vector.iter().all(|v| v.is_finite()));
        assert!((dot(vector, vector) - 1.0).abs() < 1e-5);
    }
    assert!((dot(&vectors[0], &vectors[3]) - 1.0).abs() < 1e-5);
    assert!(dot(&vectors[0], &vectors[1]) > dot(&vectors[0], &vectors[2]));
    assert!(model.embed_batch(&[])?.is_empty());
    let single = model.embed(inputs[0])?;
    let max_diff = single
        .iter()
        .zip(&vectors[0])
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f32, f32::max);
    assert!(max_diff < 1e-5, "padding changed the embedding: {max_diff}");
    // More text beyond the limit must not affect the embedding.
    let longer = format!("{long} extra words after the token limit");
    let truncated = model.embed(&longer)?;
    let max_diff = truncated
        .iter()
        .zip(&vectors[6])
        .map(|(a, b)| (a - b).abs())
        .fold(0.0_f32, f32::max);
    assert!(
        max_diff < 1e-5,
        "truncation changed the embedding: {max_diff}"
    );
    Ok(())
}
