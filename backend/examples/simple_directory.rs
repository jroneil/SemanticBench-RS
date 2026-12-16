//! Minimal illustrative directory-loading example.
//!
//! It uses the existing public source loader on the committed public chunking
//! fixture. It does not load the embedding model, build an index or read any
//! private document collection.
use semanticbench::source::{load_directory, SOURCE_NORMALIZATION, SUPPORTED_EXTENSIONS};
use std::path::Path;

fn main() -> semanticbench::Result<()> {
    let root = Path::new("datasets/chunking/docs");
    let dataset = Some("simple-directory-example");
    let excluded = ["operations/returns-and-credits.md".to_owned()];

    let all = load_directory(root, dataset, &[])?;
    let filtered = load_directory(root, dataset, &excluded)?;

    println!("public source root: {}", root.display());
    println!("dataset: {}", all.corpus.dataset_id);
    println!("supported extensions: {}", SUPPORTED_EXTENSIONS.join(", "));
    println!("normalization: {SOURCE_NORMALIZATION}");
    println!(
        "inclusion flags: hidden_paths_included={} follow_symlinks={}",
        all.inclusion.hidden_paths_included, all.inclusion.follow_symlinks
    );
    println!(
        "supported files declared by loader: {}",
        all.inclusion.supported_extensions.join(", ")
    );
    println!();
    println!(
        "without exclusions: {} documents",
        all.corpus.documents.len()
    );
    println!(
        "with exclusion {excluded:?}: {} documents",
        filtered.corpus.documents.len()
    );
    println!(
        "discovery stats (all): scanned={} candidates={} documents={} skipped_unsupported={} skipped_hidden={} skipped_excluded={} skipped_symlinks={}",
        all.stats.entries_scanned,
        all.stats.candidate_files,
        all.stats.documents,
        all.stats.skipped_unsupported,
        all.stats.skipped_hidden,
        all.stats.skipped_excluded,
        all.stats.skipped_symlinks,
    );
    println!(
        "excluded patterns: {:?}",
        filtered.inclusion.exclusion_patterns
    );
    println!();
    println!("deterministic document order (relative path, document id, title, size):");
    for document in &all.corpus.documents {
        let metadata = document.metadata.as_ref().expect("directory metadata");
        println!(
            "  {}  |  {}  |  {}  |  {} bytes  |  {}",
            metadata.relative_path,
            document.id,
            document.title,
            metadata.size_bytes,
            metadata.filename
        );
    }
    println!();
    println!("source fingerprints differ when inclusion rules change:");
    println!("  no exclusions: {}", all.fingerprint);
    println!("  excluded:      {}", filtered.fingerprint);
    println!();
    println!(
        "Excluded documents are absent from the filtered collection, not hidden after indexing."
    );
    println!("The loader reads .md and .txt only and never writes to the source tree.");
    println!("No model inference was executed; this example inspects source loading, identity and");
    println!(
        "provenance only. The integrated application adds chunking, embeddings and persistence."
    );

    Ok(())
}
