use semanticbench::{source::load_directory, Result};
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
            "semanticbench-directory-{}-{name}",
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

fn write_bytes(root: &Path, relative: &str, bytes: &[u8]) -> PathBuf {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent directory");
    }
    fs::write(&path, bytes).expect("write temporary file");
    path
}

fn write_text(root: &Path, relative: &str, text: &str) -> PathBuf {
    write_bytes(root, relative, text.as_bytes())
}

fn by_path<'a>(
    documents: &'a [semanticbench::search::Document],
    relative_path: &str,
) -> &'a semanticbench::search::Document {
    documents
        .iter()
        .find(|document| {
            document
                .metadata
                .as_ref()
                .is_some_and(|metadata| metadata.relative_path == relative_path)
        })
        .expect("document by relative path")
}

#[test]
fn discovers_supported_files_recursively_and_assigns_stable_metadata() -> Result<()> {
    let root = TempDir::new("discovery");
    write_text(root.path(), "README.md", "# Project README\n\nAlpha\n");
    write_text(root.path(), "a/README.md", "# Duplicate Name\n\nBeta\n");
    write_text(root.path(), "guide/setup.md", "# Setup Guide\n\nGamma\n");
    write_text(root.path(), "guide/notes.txt", "Plain notes\n");
    write_bytes(root.path(), "image.png", &[0x89, b'P', b'N', b'G']);
    write_text(root.path(), ".hidden/secret.md", "# Hidden\n\nNo\n");
    write_text(root.path(), ".hidden-file.md", "# Hidden\n\nNo\n");
    write_text(root.path(), "drafts/old.md", "# Draft\n\nNo\n");
    write_text(root.path(), "guide/skip.draft.md", "# Draft\n\nNo\n");

    let exclude = vec!["drafts".to_owned(), "*.draft.md".to_owned()];
    let loaded = load_directory(root.path(), Some("test-docs"), &exclude)?;
    let paths = loaded
        .corpus
        .documents
        .iter()
        .map(|document| document.metadata.as_ref().unwrap().relative_path.clone())
        .collect::<Vec<_>>();
    assert_eq!(
        paths,
        vec![
            "README.md".to_owned(),
            "a/README.md".to_owned(),
            "guide/notes.txt".to_owned(),
            "guide/setup.md".to_owned()
        ]
    );
    assert_eq!(loaded.corpus.dataset_id, "test-docs");
    assert_eq!(loaded.stats.documents, 4);
    assert_eq!(loaded.stats.candidate_files, 4);
    assert_eq!(loaded.stats.skipped_unsupported, 1);
    assert!(loaded.stats.skipped_hidden >= 2);
    assert!(loaded.stats.skipped_excluded >= 2);
    assert_eq!(loaded.stats.skipped_symlinks, 0);
    assert_eq!(loaded.stats.skipped_empty, 0);

    let ids = loaded
        .corpus
        .documents
        .iter()
        .map(|document| document.id.clone())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids.len(), 4);
    for id in &ids {
        assert!(id.starts_with("doc-"), "{id}");
    }
    assert_ne!(
        by_path(&loaded.corpus.documents, "README.md").id,
        by_path(&loaded.corpus.documents, "a/README.md").id
    );

    let readme = by_path(&loaded.corpus.documents, "README.md");
    assert_eq!(readme.title, "Project README");
    let metadata = readme.metadata.as_ref().expect("metadata");
    assert_eq!(metadata.filename, "README.md");
    assert_eq!(metadata.extension, "md");
    assert_eq!(metadata.size_bytes, readme.text.len());
    assert!(metadata.content_hash.starts_with("fnv1a64:"));
    assert!(!metadata.relative_path.starts_with('/'));
    assert!(!metadata
        .relative_path
        .contains(&root.path().to_string_lossy().to_string()));
    assert_eq!(
        by_path(&loaded.corpus.documents, "guide/setup.md").title,
        "Setup Guide"
    );
    assert_eq!(
        by_path(&loaded.corpus.documents, "guide/notes.txt").title,
        "notes"
    );

    let reloaded = load_directory(root.path(), Some("test-docs"), &exclude)?;
    assert_eq!(
        loaded
            .corpus
            .documents
            .iter()
            .map(|document| document.id.clone())
            .collect::<Vec<_>>(),
        reloaded
            .corpus
            .documents
            .iter()
            .map(|document| document.id.clone())
            .collect::<Vec<_>>()
    );
    let unnamed = load_directory(root.path(), None, &exclude)?;
    assert_eq!(
        unnamed.corpus.dataset_id,
        root.path()
            .file_name()
            .and_then(|name| name.to_str())
            .expect("temporary directory name")
    );
    Ok(())
}

#[test]
fn skips_empty_and_unsearchable_files_with_warnings() -> Result<()> {
    let root = TempDir::new("empty");
    write_text(root.path(), "empty.md", "");
    write_text(root.path(), "spaces.txt", " \n\t");
    write_text(root.path(), "punctuation.md", "!!! --- ...");
    write_text(root.path(), "good.md", "# Good\n\nSearchable text.\n");
    let loaded = load_directory(root.path(), None, &[])?;
    assert_eq!(loaded.corpus.documents.len(), 1);
    assert_eq!(loaded.stats.skipped_empty, 3);
    assert_eq!(loaded.warnings.len(), 3);
    assert_eq!(loaded.corpus.documents[0].title, "Good");

    let empty_root = TempDir::new("only-empty");
    write_text(empty_root.path(), "empty.md", "");
    let error = load_directory(empty_root.path(), None, &[])
        .unwrap_err()
        .to_string();
    assert!(error.contains("no indexable"), "{error}");
    Ok(())
}

#[test]
fn reports_missing_file_root_and_invalid_utf8() -> Result<()> {
    let temp = TempDir::new("errors");
    let missing = temp.path().join("does-not-exist");
    let error = load_directory(&missing, None, &[]).unwrap_err().to_string();
    assert!(error.contains("DOCUMENT_ROOT"), "{error}");

    let file = write_text(temp.path(), "not-a-directory.md", "content");
    let error = load_directory(&file, None, &[]).unwrap_err().to_string();
    assert!(error.contains("not a directory"), "{error}");

    let invalid = temp.path().join("invalid");
    fs::create_dir_all(&invalid)?;
    write_bytes(&invalid, "bad.md", &[0xff, 0xfe, 0xfd]);
    let error = load_directory(&invalid, None, &[]).unwrap_err().to_string();
    assert!(error.contains("bad.md"), "{error}");
    assert!(error.contains("UTF-8"), "{error}");
    Ok(())
}

#[cfg(unix)]
#[test]
fn reports_unreadable_files() -> Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let root = TempDir::new("unreadable");
    let path = write_text(root.path(), "secret.md", "# Secret\n\ncontent\n");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000))?;
    if fs::read(&path).is_ok() {
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644))?;
        return Ok(());
    }
    let error = load_directory(root.path(), None, &[])
        .unwrap_err()
        .to_string();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644))?;
    assert!(error.contains("cannot read document"), "{error}");
    assert!(error.contains("secret.md"), "{error}");
    Ok(())
}

#[cfg(unix)]
#[test]
fn does_not_follow_symbolic_links() -> Result<()> {
    use std::os::unix::fs::symlink;

    let root = TempDir::new("symlink-root");
    let outside = TempDir::new("symlink-outside");
    let outside_file = write_text(outside.path(), "outside.md", "# Outside\n\nNever index.\n");
    symlink(&outside_file, root.path().join("linked.md"))?;
    symlink(outside.path(), root.path().join("linked-directory"))?;
    write_text(root.path(), "inside.md", "# Inside\n\nIndex this.\n");

    let loaded = load_directory(root.path(), None, &[])?;
    assert_eq!(loaded.corpus.documents.len(), 1);
    assert_eq!(
        loaded.corpus.documents[0]
            .metadata
            .as_ref()
            .unwrap()
            .relative_path,
        "inside.md"
    );
    assert!(loaded.stats.skipped_symlinks >= 2);
    Ok(())
}
