//! Document source configuration and the directory document loader.
use crate::{
    bm25,
    chunking::{
        ChunkingStrategy, DirectoryChunkConfig, DEFAULT_CHUNK_OVERLAP, DEFAULT_CHUNK_TOKENS,
    },
    search::{self, Corpus, Document, DocumentMetadata},
    Result,
};
use std::{
    collections::BTreeSet,
    env, fs, io,
    path::{Path, PathBuf},
};

pub const SUPPORTED_EXTENSIONS: [&str; 2] = ["md", "txt"];

const FNV_OFFSET: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceConfig {
    Synthetic {
        dataset_path: PathBuf,
        semantic_index_path: PathBuf,
        bm25_index_path: PathBuf,
    },
    Directory {
        document_root: PathBuf,
        dataset_name: Option<String>,
        exclude: Vec<String>,
        chunking: DirectoryChunkConfig,
    },
}

impl SourceConfig {
    pub fn from_env() -> Result<Self> {
        let current_dir = env::current_dir().map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("cannot resolve current directory: {error}"),
            )
        })?;
        Self::from_lookup(|key| env::var(key).ok(), &current_dir)
    }

    /// Parse a source configuration from a variable lookup.
    ///
    /// `synthetic` is the default. `DOCUMENT_ROOT` is only required when
    /// `DOCUMENT_SOURCE=directory`. Synthetic-only path variables are ignored
    /// in directory mode and directory-only variables are ignored in
    /// synthetic mode.
    pub fn from_lookup<F>(lookup: F, current_dir: &Path) -> Result<Self>
    where
        F: Fn(&str) -> Option<String>,
    {
        let source = match lookup("DOCUMENT_SOURCE") {
            None => "synthetic".to_owned(),
            Some(value) => {
                let value = value.trim().to_ascii_lowercase();
                if value.is_empty() {
                    return Err(config_error(
                        "DOCUMENT_SOURCE must be 'synthetic' or 'directory'",
                    ));
                }
                value
            }
        };
        match source.as_str() {
            "synthetic" => {
                let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
                Ok(Self::Synthetic {
                    dataset_path: path_setting(
                        &lookup,
                        "DATASET_PATH",
                        manifest.join("../datasets/manufacturing/documents.json"),
                    )?,
                    semantic_index_path: path_setting(
                        &lookup,
                        "SEMANTIC_INDEX_PATH",
                        manifest.join("indexes/manufacturing-v1.json"),
                    )?,
                    bm25_index_path: path_setting(
                        &lookup,
                        "BM25_INDEX_PATH",
                        manifest.join("indexes/manufacturing-bm25-v1.json"),
                    )?,
                })
            }
            "directory" => {
                let root = lookup("DOCUMENT_ROOT").ok_or_else(|| {
                    config_error("DOCUMENT_ROOT is required when DOCUMENT_SOURCE=directory")
                })?;
                if root.trim().is_empty() {
                    return Err(config_error("DOCUMENT_ROOT must not be empty"));
                }
                let root = PathBuf::from(root);
                let document_root = if root.is_absolute() {
                    root
                } else {
                    current_dir.join(root)
                };
                let dataset_name = match lookup("DATASET_NAME") {
                    None => None,
                    Some(value) => {
                        let value = value.trim();
                        if value.is_empty() {
                            return Err(config_error("DATASET_NAME must not be empty"));
                        }
                        Some(value.to_owned())
                    }
                };
                let exclude = lookup("DOCUMENT_EXCLUDE")
                    .map(|value| {
                        value
                            .split(',')
                            .map(str::trim)
                            .filter(|pattern| !pattern.is_empty())
                            .map(ToOwned::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                let strategy = match lookup("DOCUMENT_CHUNK_STRATEGY") {
                    None => ChunkingStrategy::default(),
                    Some(value) => value.parse::<ChunkingStrategy>().map_err(|error| {
                        config_error(format!("DOCUMENT_CHUNK_STRATEGY: {error}"))
                    })?,
                };
                let max_tokens =
                    usize_setting(&lookup, "DOCUMENT_CHUNK_TOKENS", DEFAULT_CHUNK_TOKENS)?;
                let overlap =
                    usize_setting(&lookup, "DOCUMENT_CHUNK_OVERLAP", DEFAULT_CHUNK_OVERLAP)?;
                let chunking = DirectoryChunkConfig {
                    strategy,
                    max_tokens,
                    overlap,
                };
                chunking.validate()?;
                Ok(Self::Directory {
                    document_root,
                    dataset_name,
                    exclude,
                    chunking,
                })
            }
            _ => Err(config_error(format!(
                "DOCUMENT_SOURCE must be 'synthetic' or 'directory' (got '{source}')"
            ))),
        }
    }
}

fn config_error(message: impl Into<String>) -> Box<dyn std::error::Error + Send + Sync> {
    io::Error::new(io::ErrorKind::InvalidInput, message.into()).into()
}

fn path_setting<F>(lookup: &F, key: &str, default: PathBuf) -> Result<PathBuf>
where
    F: Fn(&str) -> Option<String>,
{
    match lookup(key) {
        None => Ok(default),
        Some(value) if value.trim().is_empty() => {
            Err(config_error(format!("{key} must not be empty")))
        }
        Some(value) => Ok(PathBuf::from(value)),
    }
}

fn usize_setting<F>(lookup: &F, key: &str, default: usize) -> Result<usize>
where
    F: Fn(&str) -> Option<String>,
{
    match lookup(key) {
        None => Ok(default),
        Some(value) => {
            let value = value.trim();
            if value.is_empty() {
                return Err(config_error(format!("{key} must be a positive integer")));
            }
            value.parse::<usize>().map_err(|_| {
                config_error(format!("{key} must be a positive integer (got '{value}')"))
            })
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiscoveryStats {
    pub entries_scanned: usize,
    pub candidate_files: usize,
    pub documents: usize,
    pub skipped_empty: usize,
    pub skipped_unsupported: usize,
    pub skipped_hidden: usize,
    pub skipped_excluded: usize,
    pub skipped_symlinks: usize,
}

#[derive(Debug)]
pub struct DirectoryLoad {
    pub corpus: Corpus,
    pub fingerprint: String,
    pub stats: DiscoveryStats,
    pub warnings: Vec<String>,
}

/// Load Markdown and plain-text documents from a directory, read-only.
///
/// The loader rejects missing, unreadable and non-UTF-8 documents. Empty files
/// (including files with no searchable terms) are skipped with a warning.
/// Hidden components and configured exclusions are not traversed. Symbolic
/// links are never followed. Files are processed in normalized relative path
/// order.
pub fn load_directory(
    root: &Path,
    dataset_name: Option<&str>,
    exclude: &[String],
) -> Result<DirectoryLoad> {
    let root_label = root.display().to_string();
    let root = fs::canonicalize(root).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("DOCUMENT_ROOT is inaccessible ({root_label}): {error}"),
        )
    })?;
    let metadata = fs::metadata(&root).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("cannot inspect DOCUMENT_ROOT: {error}"),
        )
    })?;
    if !metadata.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("DOCUMENT_ROOT is not a directory: {root_label}"),
        )
        .into());
    }
    let dataset_id = match dataset_name {
        Some(name) => {
            let name = name.trim();
            if name.is_empty() {
                return Err(config_error("DATASET_NAME must not be empty"));
            }
            name.to_owned()
        }
        None => root
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .unwrap_or("documents")
            .to_owned(),
    };

    let mut stats = DiscoveryStats::default();
    let mut files = Vec::new();
    discover(&root, &root, "", exclude, &mut stats, &mut files)?;
    files.sort_by(|left, right| left.0.cmp(&right.0));

    let mut documents = Vec::new();
    let mut warnings = Vec::new();
    let mut identifiers = BTreeSet::new();
    for (relative_path, path) in files {
        let bytes = fs::read(&path).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("cannot read document '{relative_path}': {error}"),
            )
        })?;
        let text = std::str::from_utf8(&bytes).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("document '{relative_path}' is not valid UTF-8"),
            )
        })?;
        let text = text.to_owned();
        if text.trim().is_empty() || bm25::tokenize(&text).is_empty() {
            stats.skipped_empty += 1;
            warnings.push(format!(
                "skipped document with no searchable text: {relative_path}"
            ));
            continue;
        }
        let filename = Path::new(&relative_path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(&relative_path)
            .to_owned();
        let extension = extension_of(&filename);
        let id = document_id(&relative_path);
        if !identifiers.insert(id.clone()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("document identifier collision for '{relative_path}'"),
            )
            .into());
        }
        let metadata = DocumentMetadata {
            filename: filename.clone(),
            relative_path: relative_path.clone(),
            extension: extension.clone(),
            size_bytes: bytes.len(),
            content_hash: format!("fnv1a64:{:016x}", fnv1a64(&bytes)),
        };
        documents.push(Document {
            id,
            title: document_title(&filename, &extension, &text),
            text,
            metadata: Some(metadata),
        });
    }
    if documents.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "no indexable Markdown (.md) or text (.txt) documents found under DOCUMENT_ROOT ({root_label})"
            ),
        )
        .into());
    }
    stats.documents = documents.len();
    let corpus = Corpus {
        dataset_id,
        documents,
    };
    search::validate_corpus(&corpus)?;
    let fingerprint = corpus_fingerprint(&corpus);
    Ok(DirectoryLoad {
        corpus,
        fingerprint,
        stats,
        warnings,
    })
}

fn discover(
    root: &Path,
    directory: &Path,
    relative_prefix: &str,
    exclude: &[String],
    stats: &mut DiscoveryStats,
    files: &mut Vec<(String, PathBuf)>,
) -> Result<()> {
    let mut entries = fs::read_dir(directory)
        .map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("cannot read directory {}: {error}", directory.display()),
            )
        })?
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|error| {
            io::Error::new(
                error.kind(),
                format!(
                    "cannot enumerate directory {}: {error}",
                    directory.display()
                ),
            )
        })?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        stats.entries_scanned += 1;
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "file name is not valid UTF-8 in directory {}",
                    directory.display()
                ),
            )
            .into());
        };
        if name.starts_with('.') {
            stats.skipped_hidden += 1;
            continue;
        }
        let file_type = entry.file_type().map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("cannot inspect '{}': {error}", entry.path().display()),
            )
        })?;
        let relative_path = if relative_prefix.is_empty() {
            name.to_owned()
        } else {
            format!("{relative_prefix}/{name}")
        };
        if file_type.is_symlink() {
            stats.skipped_symlinks += 1;
            continue;
        }
        if file_type.is_dir() {
            if is_excluded(&relative_path, exclude) {
                stats.skipped_excluded += 1;
                continue;
            }
            discover(root, &entry.path(), &relative_path, exclude, stats, files)?;
        } else if file_type.is_file() {
            if is_excluded(&relative_path, exclude) {
                stats.skipped_excluded += 1;
                continue;
            }
            let extension = extension_of(name);
            if !SUPPORTED_EXTENSIONS.contains(&extension.as_str()) {
                stats.skipped_unsupported += 1;
                continue;
            }
            let resolved = fs::canonicalize(entry.path()).map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!("cannot resolve document '{relative_path}': {error}"),
                )
            })?;
            if !resolved.starts_with(root) {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!("resolved path for '{relative_path}' escapes DOCUMENT_ROOT"),
                )
                .into());
            }
            stats.candidate_files += 1;
            files.push((relative_path, resolved));
        } else {
            stats.skipped_unsupported += 1;
        }
    }
    Ok(())
}

fn extension_of(name: &str) -> String {
    Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn document_title(filename: &str, extension: &str, text: &str) -> String {
    if extension.eq_ignore_ascii_case("md") {
        for line in text.trim_start_matches('\u{feff}').lines() {
            if let Some(heading) = line.strip_prefix("# ") {
                let title = heading.trim().trim_end_matches('#').trim();
                if !title.is_empty() {
                    return title.to_owned();
                }
            }
        }
    }
    Path::new(filename)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or(filename)
        .to_owned()
}

fn slugify(relative_path: &str) -> String {
    let mut slug = String::new();
    for character in relative_path.chars() {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    let mut slug = slug.trim_matches('-').chars().take(64).collect::<String>();
    while slug.ends_with('-') {
        slug.pop();
    }
    slug
}

fn document_id(relative_path: &str) -> String {
    let hash = fnv1a64(relative_path.as_bytes());
    let slug = slugify(relative_path);
    if slug.is_empty() {
        format!("doc-{hash:016x}")
    } else {
        format!("doc-{slug}-{hash:016x}")
    }
}

fn is_excluded(relative_path: &str, patterns: &[String]) -> bool {
    patterns.iter().any(|pattern| {
        let pattern = pattern.trim();
        if pattern.is_empty() {
            return false;
        }
        if pattern.contains('/') {
            glob_match(pattern, relative_path)
        } else {
            relative_path
                .split('/')
                .any(|component| glob_match(pattern, component))
        }
    })
}

fn glob_match(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();
    let mut table = vec![vec![false; text.len() + 1]; pattern.len() + 1];
    table[0][0] = true;
    for row in 1..=pattern.len() {
        if pattern[row - 1] == '*' {
            table[row][0] = table[row - 1][0];
        }
    }
    for row in 1..=pattern.len() {
        for column in 1..=text.len() {
            table[row][column] = match pattern[row - 1] {
                '*' => {
                    table[row - 1][column] || (text[column - 1] != '/' && table[row][column - 1])
                }
                '?' => text[column - 1] != '/' && table[row - 1][column - 1],
                character => character == text[column - 1] && table[row - 1][column - 1],
            };
        }
    }
    table[pattern.len()][text.len()]
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = FNV_OFFSET;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

fn corpus_fingerprint(corpus: &Corpus) -> String {
    let mut hash = FNV_OFFSET;
    let mut feed = |bytes: &[u8]| {
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(FNV_PRIME);
        }
    };
    feed(corpus.dataset_id.as_bytes());
    feed(&[0]);
    for document in &corpus.documents {
        feed(document.id.as_bytes());
        feed(&[0]);
        if let Some(metadata) = &document.metadata {
            feed(metadata.relative_path.as_bytes());
            feed(&[0]);
            feed(metadata.content_hash.as_bytes());
            feed(&[0]);
        }
        feed(document.text.as_bytes());
        feed(&[0]);
    }
    format!("fnv1a64:{hash:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_the_synthetic_demonstration() {
        let config =
            SourceConfig::from_lookup(|_| None, Path::new("/tmp/example")).expect("default source");
        let SourceConfig::Synthetic {
            dataset_path,
            semantic_index_path,
            bm25_index_path,
        } = config
        else {
            panic!("expected synthetic source");
        };
        assert!(dataset_path.ends_with("datasets/manufacturing/documents.json"));
        assert!(semantic_index_path.ends_with("indexes/manufacturing-v1.json"));
        assert!(bm25_index_path.ends_with("indexes/manufacturing-bm25-v1.json"));
    }

    #[test]
    fn directory_configuration_resolves_relative_paths_and_exclusions() {
        let vars = |key: &str| match key {
            "DOCUMENT_SOURCE" => Some("directory".to_owned()),
            "DOCUMENT_ROOT" => Some("project-docs".to_owned()),
            "DATASET_NAME" => Some("forgelogicworks-docs".to_owned()),
            "DOCUMENT_EXCLUDE" => Some("drafts, generated,*.draft.md".to_owned()),
            _ => None,
        };
        let config =
            SourceConfig::from_lookup(vars, Path::new("/tmp/work")).expect("directory source");
        let SourceConfig::Directory {
            document_root,
            dataset_name,
            exclude,
            chunking,
        } = config
        else {
            panic!("expected directory source");
        };
        assert_eq!(document_root, PathBuf::from("/tmp/work/project-docs"));
        assert_eq!(dataset_name, Some("forgelogicworks-docs".to_owned()));
        assert_eq!(
            exclude,
            vec![
                "drafts".to_owned(),
                "generated".to_owned(),
                "*.draft.md".to_owned()
            ]
        );
        assert_eq!(
            chunking,
            DirectoryChunkConfig {
                strategy: ChunkingStrategy::Heading,
                max_tokens: DEFAULT_CHUNK_TOKENS,
                overlap: DEFAULT_CHUNK_OVERLAP,
            }
        );
    }

    #[test]
    fn directory_mode_requires_a_root_and_ignores_synthetic_paths() {
        let missing = SourceConfig::from_lookup(
            |key| (key == "DOCUMENT_SOURCE").then(|| "directory".to_owned()),
            Path::new("/tmp/work"),
        );
        assert!(missing.is_err());

        let config = SourceConfig::from_lookup(
            |key| match key {
                "DOCUMENT_SOURCE" => Some("directory".to_owned()),
                "DOCUMENT_ROOT" => Some("/tmp/work/project-docs".to_owned()),
                "DATASET_PATH" => Some("/tmp/work/documents.json".to_owned()),
                "SEMANTIC_INDEX_PATH" => Some("/tmp/work/semantic.json".to_owned()),
                "BM25_INDEX_PATH" => Some("/tmp/work/bm25.json".to_owned()),
                _ => None,
            },
            Path::new("/tmp/work"),
        )
        .expect("directory source");
        assert!(matches!(config, SourceConfig::Directory { .. }));
    }

    #[test]
    fn invalid_source_is_rejected() {
        let error = SourceConfig::from_lookup(
            |key| (key == "DOCUMENT_SOURCE").then(|| "files".to_owned()),
            Path::new("/tmp/work"),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("DOCUMENT_SOURCE"));
    }

    #[test]
    fn synthetic_mode_ignores_directory_only_variables() {
        let config = SourceConfig::from_lookup(
            |key| match key {
                "DOCUMENT_ROOT" => Some("/tmp/ignored".to_owned()),
                "DATASET_NAME" => Some("ignored-name".to_owned()),
                "DOCUMENT_CHUNK_STRATEGY" => Some("heading".to_owned()),
                "DOCUMENT_CHUNK_TOKENS" => Some("256".to_owned()),
                "DOCUMENT_CHUNK_OVERLAP" => Some("32".to_owned()),
                "DATASET_PATH" => Some("/tmp/documents.json".to_owned()),
                _ => None,
            },
            Path::new("/tmp/work"),
        )
        .expect("synthetic source");
        let SourceConfig::Synthetic { dataset_path, .. } = config else {
            panic!("expected synthetic source");
        };
        assert_eq!(dataset_path, PathBuf::from("/tmp/documents.json"));
    }

    #[test]
    fn directory_chunk_configuration_parses_and_validates() {
        let config = SourceConfig::from_lookup(
            |key| match key {
                "DOCUMENT_SOURCE" => Some("directory".to_owned()),
                "DOCUMENT_ROOT" => Some("/tmp/work/project-docs".to_owned()),
                "DOCUMENT_CHUNK_STRATEGY" => Some("heading".to_owned()),
                "DOCUMENT_CHUNK_TOKENS" => Some("254".to_owned()),
                "DOCUMENT_CHUNK_OVERLAP" => Some("32".to_owned()),
                _ => None,
            },
            Path::new("/tmp/work"),
        )
        .expect("directory source");
        let SourceConfig::Directory { chunking, .. } = config else {
            panic!("expected directory source");
        };
        assert_eq!(chunking.strategy, ChunkingStrategy::Heading);
        assert_eq!(chunking.max_tokens, 254);
        assert_eq!(chunking.overlap, 32);

        for (key, value) in [
            ("DOCUMENT_CHUNK_STRATEGY", "semantic"),
            ("DOCUMENT_CHUNK_TOKENS", "0"),
            ("DOCUMENT_CHUNK_TOKENS", "255"),
            ("DOCUMENT_CHUNK_TOKENS", "256"),
            ("DOCUMENT_CHUNK_TOKENS", "abc"),
            ("DOCUMENT_CHUNK_OVERLAP", "128"),
        ] {
            let result = SourceConfig::from_lookup(
                |lookup_key| match lookup_key {
                    "DOCUMENT_SOURCE" => Some("directory".to_owned()),
                    "DOCUMENT_ROOT" => Some("/tmp/work/project-docs".to_owned()),
                    _ if lookup_key == key => Some(value.to_owned()),
                    _ => None,
                },
                Path::new("/tmp/work"),
            );
            assert!(result.is_err(), "{key}={value} should be rejected");
        }
    }

    #[test]
    fn exclusion_patterns_match_components_and_paths() {
        let patterns = vec!["drafts".to_owned(), "*.draft.md".to_owned()];
        assert!(is_excluded("drafts/ignored.md", &patterns));
        assert!(is_excluded("guide/notes.draft.md", &patterns));
        assert!(!is_excluded("guide/notes.md", &patterns));
        assert!(glob_match("guide/*.md", "guide/setup.md"));
        assert!(!glob_match("guide/*.md", "guide/sub/setup.md"));
    }
}
