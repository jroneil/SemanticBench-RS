use semanticbench::{
    parity::{compare, run, Fixture},
    Embedder, Result,
};
use std::path::PathBuf;

fn fixture() -> Result<Fixture> {
    Fixture::read(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../reference-python/fixtures/minilm.json"),
    )
}

#[test]
fn rejects_incompatible_and_malformed_fixtures() -> Result<()> {
    let original = fixture()?;
    let mut changed = original.clone();
    changed.revision = "wrong".into();
    assert!(changed.validate().is_err());
    changed = original.clone();
    changed.embeddings[0].pop();
    assert!(changed.validate().is_err());
    changed = original;
    changed.sentences.swap(0, 1);
    assert!(changed.validate().is_err());
    assert!(serde_json::from_str::<Fixture>("{}").is_err());
    Ok(())
}

#[test]
fn python_rust_parity_and_negative_checks() -> Result<()> {
    let f = fixture()?;
    let model = Embedder::load()?;
    let report = run(&model, &f, "reference-python/fixtures/minilm.json")?;
    assert!(report.passed);
    let inputs: Vec<&str> = f.sentences.iter().map(String::as_str).collect();
    let tokens = model.tokenize(&inputs)?;
    let ids: Vec<Vec<u32>> = tokens.iter().map(|e| e.get_ids().to_vec()).collect();
    let masks: Vec<Vec<u32>> = tokens
        .iter()
        .map(|e| e.get_attention_mask().to_vec())
        .collect();
    assert_eq!(ids, f.input_ids);
    assert_eq!(masks, f.attention_masks);
    let vectors = model.embed_batch(&inputs)?;
    let mut altered = f.clone();
    altered.embeddings[0][0] += 0.1;
    assert!(!compare(&altered, &ids, &masks, &vectors, "altered")?.passed);
    altered = f.clone();
    altered.cosine_similarity[0][1] += 0.1;
    assert!(!compare(&altered, &ids, &masks, &vectors, "altered")?.passed);
    altered = f.clone();
    altered.input_ids[0][0] += 1;
    assert!(!compare(&altered, &ids, &masks, &vectors, "altered")?.passed);
    altered = f.clone();
    altered.attention_masks[0][0] = 0;
    assert!(!compare(&altered, &ids, &masks, &vectors, "altered")?.passed);
    let again = model.embed(inputs[0])?;
    assert!(again
        .iter()
        .zip(&vectors[0])
        .all(|(a, b)| (a - b).abs() < 1e-5));
    let repeated = model.embed(inputs[0])?;
    assert!(again
        .iter()
        .zip(repeated)
        .all(|(a, b)| (a - b).abs() < 1e-6));
    assert!((0..256).any(|i| masks[0][i] == 0));
    assert_eq!(masks[8].iter().sum::<u32>(), 256);
    Ok(())
}
