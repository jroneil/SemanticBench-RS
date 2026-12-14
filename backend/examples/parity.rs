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
