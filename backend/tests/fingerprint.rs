use semanticbench::{
    chunking::{ChunkingStrategy, DirectoryChunkConfig},
    directory_index::IndexCompatibility,
    source::{load_directory, SourceInclusion},
    Result,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "semanticbench-fingerprint-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temporary directory");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(path, text).expect("write file");
}

fn fingerprint(root: &Path, dataset: &str, exclude: &[String]) -> Result<String> {
    Ok(load_directory(root, Some(dataset), exclude)?.fingerprint)
}

#[test]
fn fingerprint_is_content_based_and_traversal_independent() -> Result<()> {
    let first = TempDir::new("order-a");
    let second = TempDir::new("order-b");
    for root in [first.path(), second.path()] {
        write(root, "zeta.md", "# Zeta\n\nSame words.\n");
        write(root, "alpha.md", "# Alpha\n\nOther words.\n");
        write(root, "nested/beta.txt", "Plain text.\n");
    }
    let first_fingerprint = fingerprint(first.path(), "same-dataset", &[])?;
    let second_fingerprint = fingerprint(second.path(), "same-dataset", &[])?;
    assert!(first_fingerprint.starts_with("sha256:"));
    assert_eq!(first_fingerprint, second_fingerprint);
    assert_ne!(
        first_fingerprint,
        fingerprint(first.path(), "different-dataset", &[])?
    );
    Ok(())
}

#[test]
fn fingerprint_detects_document_identity_content_and_rule_changes() -> Result<()> {
    let root = TempDir::new("changes");
    write(root.path(), "a.md", "# A\n\nAlpha.\n");
    write(root.path(), "b.md", "# B\n\nBeta.\n");
    write(root.path(), "drafts/draft.md", "# Draft\n\nExcluded.\n");
    fs::create_dir_all(root.path().join("assets"))?;
    fs::write(root.path().join("assets/image.png"), b"first").expect("write unsupported");
    let exclude = vec!["drafts".to_owned()];
    let base = fingerprint(root.path(), "documents", &exclude)?;

    write(root.path(), "c.md", "# C\n\nGamma.\n");
    let added = fingerprint(root.path(), "documents", &exclude)?;
    assert_ne!(base, added);
    fs::remove_file(root.path().join("c.md"))?;
    assert_eq!(base, fingerprint(root.path(), "documents", &exclude)?);

    fs::rename(root.path().join("b.md"), root.path().join("renamed.md"))?;
    let renamed = fingerprint(root.path(), "documents", &exclude)?;
    assert_ne!(base, renamed);
    fs::rename(root.path().join("renamed.md"), root.path().join("b.md"))?;
    assert_eq!(base, fingerprint(root.path(), "documents", &exclude)?);

    write(root.path(), "b.md", "# B\n\nBeta changed.\n");
    let modified = fingerprint(root.path(), "documents", &exclude)?;
    assert_ne!(base, modified);
    write(root.path(), "b.md", "# B\n\nBeta.\n");
    assert_eq!(base, fingerprint(root.path(), "documents", &exclude)?);

    write(
        root.path(),
        "drafts/draft.md",
        "# Draft\n\nChanged excluded content.\n",
    );
    fs::write(root.path().join("assets/image.png"), b"changed unsupported")
        .expect("modify unsupported");
    assert_eq!(base, fingerprint(root.path(), "documents", &exclude)?);

    assert_ne!(
        base,
        fingerprint(root.path(), "documents", &["generated".to_owned()])?
    );
    assert_ne!(
        base,
        fingerprint(
            root.path(),
            "documents",
            &["drafts".to_owned(), "*.tmp".to_owned()]
        )?
    );
    Ok(())
}

#[test]
fn inclusion_rules_are_normalized_and_stable() -> Result<()> {
    let root = TempDir::new("inclusion");
    write(root.path(), "a.md", "# A\n\nAlpha.\n");
    let first = SourceInclusion::new(&[
        " drafts ".to_owned(),
        "*.tmp".to_owned(),
        "drafts".to_owned(),
        String::new(),
    ]);
    let second = SourceInclusion::new(&["*.tmp".to_owned(), "drafts".to_owned()]);
    assert_eq!(first, second);
    assert_eq!(first.exclusion_patterns, vec!["*.tmp", "drafts"]);
    assert_eq!(first.supported_extensions, vec!["md", "txt"]);
    assert_eq!(
        load_directory(root.path(), Some("documents"), &[])?.inclusion,
        SourceInclusion::new(&[])
    );
    Ok(())
}

#[test]
fn compatibility_identity_covers_model_chunking_bm25_and_format() -> Result<()> {
    let root = TempDir::new("compatibility");
    write(root.path(), "a.md", "# A\n\nAlpha.\n");
    let loaded = load_directory(root.path(), Some("documents"), &[])?;
    let config = DirectoryChunkConfig {
        strategy: ChunkingStrategy::Heading,
        max_tokens: 128,
        overlap: 0,
    };
    let base = IndexCompatibility::directory(&loaded, config);
    let base_id = base.index_id();

    let mut model_revision = base.clone();
    model_revision.model.revision.push_str("-changed");
    assert_ne!(model_revision.index_id(), base_id);

    let mut tokenizer = base.clone();
    tokenizer.model.tokenizer.push_str("/changed");
    assert_ne!(tokenizer.index_id(), base_id);

    let mut chunking = base.clone();
    chunking.chunking.max_tokens = 254;
    assert_ne!(chunking.index_id(), base_id);

    let mut overlap = base.clone();
    overlap.chunking.overlap = 16;
    assert_ne!(overlap.index_id(), base_id);

    let mut bm25 = base.clone();
    bm25.bm25.parameters.k1 = 1.3;
    assert_ne!(bm25.index_id(), base_id);

    let mut schema = base.clone();
    schema.schema_version += 1;
    assert_ne!(schema.index_id(), base_id);

    let mut semantic_format = base.clone();
    semantic_format.semantic_format_version += 1;
    assert_ne!(semantic_format.index_id(), base_id);

    let mut algorithm = base.clone();
    algorithm.chunking_algorithm.push_str("-changed");
    assert_ne!(algorithm.index_id(), base_id);

    assert_eq!(base.index_id(), base_id);
    Ok(())
}
