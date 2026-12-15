use semanticbench::{
    chunking::{ChunkingStrategy, DirectoryChunkConfig},
    directory_index::{
        cache_lookup, find_near_matches, initialize_directory, inspect_cache, remove_cache_entry,
        CacheLookup, DirectoryIndexMode, DirectoryIndexSettings, IndexCompatibility,
        IndexCompatibilityStatus, IndexInitializationMode, DIRECTORY_INDEX_SCHEMA_VERSION,
    },
    hybrid,
    search::PassageMetadata,
    source::{load_directory, DirectoryLoad},
    Result,
};
use serde_json::Value;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

const DATASET_NAME: &str = "persistence-tests-v1";
const CHUNKING: DirectoryChunkConfig = DirectoryChunkConfig {
    strategy: ChunkingStrategy::Heading,
    max_tokens: 128,
    overlap: 0,
};
const QUERIES: [&str; 3] = ["How do I reverse a posted receipt?", "CAPA-301", "ZX-404"];

struct TempWorkspace {
    root: PathBuf,
    docs: PathBuf,
    cache: PathBuf,
}

impl TempWorkspace {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "semanticbench-persistence-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let docs = root.join("docs");
        let cache = root.join("cache");
        fs::create_dir_all(&docs).expect("create docs");
        fs::create_dir_all(&cache).expect("create cache");
        write(&docs, "receiving.md", "# Receiving\n\n## Reversing a posted receipt\n\nUse RCV-204 to reverse a posted receipt. Inspect the original receipt before approval.\n\n## Receiving inspection\n\nCheck quantity and condition before accepting material.\n");
        write(&docs, "inspection.md", "# Inspection\n\n## Failure handling\n\nWhen an inspection fails, quarantine the affected lot and open CAPA-301. Notify the quality team.\n\n## Disposition options\n\nQuality approves rework or scrap after reviewing the inspection result.\n");
        write(
            &docs,
            "notes.md",
            "# Notes\n\nThis document is not used by the demonstration queries.\n",
        );
        Self { root, docs, cache }
    }

    fn load(&self) -> Result<DirectoryLoad> {
        load_directory(&self.docs, Some(DATASET_NAME), &[])
    }

    fn settings(&self, mode: DirectoryIndexMode) -> DirectoryIndexSettings {
        DirectoryIndexSettings {
            directory: self.cache.clone(),
            mode,
        }
    }

    fn entry_root(&self, loaded: &DirectoryLoad) -> PathBuf {
        self.cache
            .join(IndexCompatibility::directory(loaded, CHUNKING).index_id())
    }

    fn current_path(&self, loaded: &DirectoryLoad) -> PathBuf {
        self.entry_root(loaded).join("current.json")
    }

    fn current_generation(&self, loaded: &DirectoryLoad) -> String {
        let current: Value = serde_json::from_slice(
            &fs::read(self.current_path(loaded)).expect("read current pointer"),
        )
        .expect("parse current pointer");
        current["generation"]
            .as_str()
            .expect("current generation")
            .to_owned()
    }

    fn generation_dir(&self, loaded: &DirectoryLoad) -> PathBuf {
        self.entry_root(loaded)
            .join(self.current_generation(loaded))
    }

    fn generation_dirs(&self, loaded: &DirectoryLoad) -> Vec<PathBuf> {
        fs::read_dir(self.entry_root(loaded))
            .expect("read cache entry")
            .filter_map(|entry| entry.ok())
            .filter(|entry| {
                entry.file_type().is_ok_and(|kind| kind.is_dir())
                    && entry.file_name().to_string_lossy().starts_with("gen-")
            })
            .map(|entry| entry.path())
            .collect()
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn expect_error<T>(result: Result<T>) -> String {
    match result {
        Ok(_) => panic!("expected an error"),
        Err(error) => error.to_string(),
    }
}

fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(path, text).expect("write document");
}

#[test]
fn fresh_build_is_reused_and_preserves_retrieval_and_provenance() -> Result<()> {
    let workspace = TempWorkspace::new("reuse");
    let loaded = workspace.load()?;
    let fresh = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    assert_eq!(
        fresh.lifecycle.initialization_mode,
        IndexInitializationMode::Built
    );
    assert_eq!(
        fresh.lifecycle.compatibility,
        IndexCompatibilityStatus::Missing
    );
    let loaded_index = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::CacheOnly),
    )?;
    assert_eq!(
        loaded_index.lifecycle.initialization_mode,
        IndexInitializationMode::Loaded
    );
    assert_eq!(
        loaded_index.lifecycle.compatibility,
        IndexCompatibilityStatus::Compatible
    );
    assert_eq!(fresh.lifecycle.index_id, loaded_index.lifecycle.index_id);
    assert_eq!(
        fresh.semantic.passages.len(),
        loaded_index.semantic.passages.len()
    );
    assert_eq!(fresh.bm25.passages.len(), loaded_index.bm25.passages.len());
    for query in QUERIES {
        compare_query(&fresh, &loaded_index, query)?;
    }
    Ok(())
}

#[test]
fn cache_only_reports_missing_and_refuses_to_build() -> Result<()> {
    let workspace = TempWorkspace::new("cache-only");
    let loaded = workspace.load()?;
    let error = expect_error(initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::CacheOnly),
    ));
    assert!(error.contains("cache-only"), "{error}");
    assert!(error.contains("no compatible persisted"), "{error}");
    let built = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    assert_eq!(
        built.lifecycle.initialization_mode,
        IndexInitializationMode::Built
    );
    let reused = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::CacheOnly),
    )?;
    assert_eq!(
        reused.lifecycle.initialization_mode,
        IndexInitializationMode::Loaded
    );
    Ok(())
}

#[test]
fn truncated_and_corrupt_index_files_are_rejected() -> Result<()> {
    let workspace = TempWorkspace::new("corrupt");
    let loaded = workspace.load()?;
    initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    let expected = IndexCompatibility::directory(&loaded, CHUNKING);
    fs::write(
        workspace.generation_dir(&loaded).join("embeddings.bin"),
        b"",
    )?;
    assert!(matches!(
        cache_lookup(&workspace.entry_root(&loaded), &expected, &loaded.corpus),
        CacheLookup::Invalid(_)
    ));
    let error = expect_error(initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::CacheOnly),
    ));
    assert!(error.contains("cache-only"), "{error}");
    let rebuilt = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    assert_eq!(
        rebuilt.lifecycle.compatibility,
        IndexCompatibilityStatus::InvalidCache
    );
    let passages_path = workspace.generation_dir(&loaded).join("passages.json");
    let mut bytes = fs::read(&passages_path)?;
    if let Some(first) = bytes.first_mut() {
        *first = b'!';
    }
    fs::write(&passages_path, bytes)?;
    assert!(matches!(
        cache_lookup(&workspace.entry_root(&loaded), &expected, &loaded.corpus),
        CacheLookup::Invalid(_)
    ));
    Ok(())
}

#[test]
fn missing_pointer_and_abandoned_temp_are_recovered() -> Result<()> {
    let workspace = TempWorkspace::new("recovery");
    let loaded = workspace.load()?;
    initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    let entry = workspace.entry_root(&loaded);
    let abandoned = entry.join(".build-abandoned");
    fs::create_dir_all(&abandoned)?;
    fs::write(abandoned.join("partial.json"), b"{}")?;
    fs::remove_file(entry.join("current.json"))?;
    assert!(matches!(
        cache_lookup(
            &entry,
            &IndexCompatibility::directory(&loaded, CHUNKING),
            &loaded.corpus
        ),
        CacheLookup::Invalid(_)
    ));
    let rebuilt = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    assert_eq!(
        rebuilt.lifecycle.compatibility,
        IndexCompatibilityStatus::InvalidCache
    );
    assert!(!abandoned.exists());
    assert_eq!(workspace.generation_dirs(&loaded).len(), 1);
    Ok(())
}

#[cfg(unix)]
#[test]
fn explicit_rebuild_and_failed_replacement_preserve_last_valid() -> Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let workspace = TempWorkspace::new("rebuild");
    let loaded = workspace.load()?;
    initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    let entry = workspace.entry_root(&loaded);
    let current_before = fs::read(entry.join("current.json"))?;
    let rebuilt = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Rebuild),
    )?;
    assert_eq!(
        rebuilt.lifecycle.compatibility,
        IndexCompatibilityStatus::ForcedRebuild
    );
    let current_after = fs::read(entry.join("current.json"))?;
    assert_ne!(current_before, current_after);
    assert_eq!(workspace.generation_dirs(&loaded).len(), 1);

    fs::set_permissions(&entry, fs::Permissions::from_mode(0o555))?;
    let failed = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Rebuild),
    );
    fs::set_permissions(&entry, fs::Permissions::from_mode(0o755))?;
    assert!(
        failed.is_err(),
        "read-only cache should reject the replacement"
    );
    assert_eq!(fs::read(entry.join("current.json"))?, current_after);
    assert!(matches!(
        cache_lookup(
            &entry,
            &IndexCompatibility::directory(&loaded, CHUNKING),
            &loaded.corpus
        ),
        CacheLookup::Loaded(_)
    ));
    Ok(())
}

#[test]
fn source_change_detects_stale_index_and_rebuilds() -> Result<()> {
    let workspace = TempWorkspace::new("stale");
    let loaded = workspace.load()?;
    let first = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    let old_id = first
        .lifecycle
        .index_id
        .clone()
        .expect("built index identity");
    let notes = workspace.docs.join("notes.md");
    let mut content = fs::read_to_string(&notes)?;
    content.push_str("\nA source revision was appended.\n");
    fs::write(&notes, content)?;

    let changed = workspace.load()?;
    let expected = IndexCompatibility::directory(&changed, CHUNKING);
    let matches = find_near_matches(&workspace.settings(DirectoryIndexMode::Auto), &expected);
    assert!(
        matches.iter().any(|candidate| candidate.index_id == old_id
            && candidate
                .differences
                .iter()
                .any(|difference| difference == "source fingerprint")),
        "expected stale source fingerprint near-match"
    );
    assert!(matches!(
        cache_lookup(
            &workspace.cache.join(expected.index_id()),
            &expected,
            &changed.corpus
        ),
        CacheLookup::Missing
    ));
    let error = expect_error(initialize_directory(
        &changed,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::CacheOnly),
    ));
    assert!(error.contains("cache-only"), "{error}");
    let rebuilt = initialize_directory(
        &changed,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    assert_eq!(
        rebuilt.lifecycle.compatibility,
        IndexCompatibilityStatus::Stale
    );
    assert_ne!(rebuilt.lifecycle.index_id.as_deref(), Some(old_id.as_str()));
    Ok(())
}

#[test]
fn active_build_lock_blocks_concurrent_build() -> Result<()> {
    let workspace = TempWorkspace::new("lock");
    let loaded = workspace.load()?;
    let expected = IndexCompatibility::directory(&loaded, CHUNKING);
    let entry = workspace.cache.join(expected.index_id());
    fs::create_dir_all(&entry)?;
    fs::write(
        entry.join(".build.lock"),
        format!("{}\n{}\n", std::process::id(), 0),
    )?;
    let error = expect_error(initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    ));
    assert!(
        error.contains("another directory index build is in progress"),
        "{error}"
    );
    assert!(!entry.join("current.json").exists());
    Ok(())
}

#[cfg(target_os = "linux")]
#[test]
fn stale_lock_and_abandoned_temp_are_recovered() -> Result<()> {
    let workspace = TempWorkspace::new("stale-lock");
    let loaded = workspace.load()?;
    let expected = IndexCompatibility::directory(&loaded, CHUNKING);
    let entry = workspace.cache.join(expected.index_id());
    fs::create_dir_all(entry.join(".build-previous"))?;
    fs::write(entry.join(".build-previous/partial.json"), b"{}")?;
    fs::write(entry.join(".build.lock"), "4294967295\n0\n")?;
    let built = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    assert_eq!(
        built.lifecycle.initialization_mode,
        IndexInitializationMode::Built
    );
    assert!(!entry.join(".build-previous").exists());
    assert!(!entry.join(".build.lock").exists());
    assert!(entry.join("current.json").is_file());
    Ok(())
}

#[test]
fn different_chunking_identity_does_not_reuse_cache() -> Result<()> {
    let workspace = TempWorkspace::new("chunking-identity");
    let loaded = workspace.load()?;
    initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    let different = IndexCompatibility::directory(
        &loaded,
        DirectoryChunkConfig {
            strategy: ChunkingStrategy::Heading,
            max_tokens: 64,
            overlap: 0,
        },
    );
    assert!(matches!(
        cache_lookup(
            &workspace.cache.join(different.index_id()),
            &different,
            &loaded.corpus
        ),
        CacheLookup::Missing
    ));
    let base = IndexCompatibility::directory(&loaded, CHUNKING);
    let mut changed_model = base.clone();
    changed_model.model.revision.push_str("-changed");
    assert!(matches!(
        cache_lookup(
            &workspace.cache.join(changed_model.index_id()),
            &changed_model,
            &loaded.corpus
        ),
        CacheLookup::Missing
    ));
    let mut changed_tokenizer = base.clone();
    changed_tokenizer.model.tokenizer.push_str("/changed");
    assert!(matches!(
        cache_lookup(
            &workspace.cache.join(changed_tokenizer.index_id()),
            &changed_tokenizer,
            &loaded.corpus
        ),
        CacheLookup::Missing
    ));
    let mut changed_schema = base.clone();
    changed_schema.schema_version += 1;
    assert!(matches!(
        cache_lookup(
            &workspace.cache.join(changed_schema.index_id()),
            &changed_schema,
            &loaded.corpus
        ),
        CacheLookup::Missing
    ));
    let mut changed_semantic_format = base.clone();
    changed_semantic_format.semantic_format_version += 1;
    assert!(matches!(
        cache_lookup(
            &workspace.cache.join(changed_semantic_format.index_id()),
            &changed_semantic_format,
            &loaded.corpus
        ),
        CacheLookup::Missing
    ));
    let mut changed_bm25 = base.clone();
    changed_bm25.bm25.parameters.k1 = 1.3;
    assert!(matches!(
        cache_lookup(
            &workspace.cache.join(changed_bm25.index_id()),
            &changed_bm25,
            &loaded.corpus
        ),
        CacheLookup::Missing
    ));
    assert_eq!(
        IndexCompatibility::directory(&loaded, CHUNKING).schema_version,
        DIRECTORY_INDEX_SCHEMA_VERSION
    );
    Ok(())
}

#[test]
fn inspection_and_removal_operate_on_selected_indexes_only() -> Result<()> {
    let workspace = TempWorkspace::new("inspection");
    let loaded = workspace.load()?;
    let built = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    let expected = IndexCompatibility::directory(&loaded, CHUNKING);
    let reports = inspect_cache(
        &workspace.settings(DirectoryIndexMode::Auto),
        Some(&expected),
        None,
    )?;
    assert_eq!(reports.len(), 1);
    assert_eq!(reports[0].validation, "valid");
    assert_eq!(reports[0].compatibility, "compatible");
    assert_eq!(reports[0].document_count, Some(3));
    assert!(reports[0].passage_count.unwrap_or(0) > 3);
    let id = built.lifecycle.index_id.expect("index identity");
    assert_eq!(reports[0].index_id, id);
    remove_cache_entry(&workspace.settings(DirectoryIndexMode::Auto), &id)?;
    assert!(inspect_cache(
        &workspace.settings(DirectoryIndexMode::Auto),
        Some(&expected),
        None
    )?
    .is_empty());
    assert!(workspace.docs.join("receiving.md").is_file());
    Ok(())
}

#[test]
fn fresh_and_loaded_indexes_preserve_semantic_bm25_hybrid_and_identifier_results() -> Result<()> {
    let workspace = TempWorkspace::new("retrieval-parity");
    let loaded = workspace.load()?;
    let fresh = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    let cached = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::CacheOnly),
    )?;
    assert_eq!(
        fresh.semantic.passages.len(),
        cached.semantic.passages.len()
    );
    assert_eq!(fresh.bm25.passages.len(), cached.bm25.passages.len());
    for query in QUERIES {
        compare_query(&fresh, &cached, query)?;
    }
    Ok(())
}

#[derive(Debug)]
struct HitSignature {
    rank: usize,
    document_id: String,
    passage_id: String,
    title: String,
    score: f64,
    metadata: Option<PassageMetadata>,
    identifier_match: bool,
    semantic_rank: Option<usize>,
    bm25_rank: Option<usize>,
}

#[derive(Debug)]
struct IdentifierSignature {
    mode: String,
    identifiers: Vec<String>,
    found: Option<bool>,
    message: Option<String>,
}

struct QuerySignature {
    semantic: Vec<HitSignature>,
    bm25: Vec<HitSignature>,
    hybrid: Vec<HitSignature>,
    identifier: IdentifierSignature,
}

fn compare_query(
    fresh: &semanticbench::directory_index::DirectoryInitialization,
    cached: &semanticbench::directory_index::DirectoryInitialization,
    query: &str,
) -> Result<()> {
    let fresh = query_signature(fresh, query)?;
    let cached = query_signature(cached, query)?;
    compare_hits("semantic", &fresh.semantic, &cached.semantic, 1e-6)?;
    compare_hits("bm25", &fresh.bm25, &cached.bm25, 1e-9)?;
    compare_hits("hybrid", &fresh.hybrid, &cached.hybrid, 1e-9)?;
    assert_eq!(fresh.identifier.mode, cached.identifier.mode);
    assert_eq!(fresh.identifier.identifiers, cached.identifier.identifiers);
    assert_eq!(fresh.identifier.found, cached.identifier.found);
    assert_eq!(fresh.identifier.message, cached.identifier.message);
    Ok(())
}

fn query_signature(
    initialization: &semanticbench::directory_index::DirectoryInitialization,
    query: &str,
) -> Result<QuerySignature> {
    let semantic = initialization
        .semantic
        .search(&initialization.model, query, 5)?
        .into_iter()
        .enumerate()
        .map(|(index, hit)| HitSignature {
            rank: index + 1,
            document_id: hit.passage.document_id.clone(),
            passage_id: hit.passage.passage_id.clone(),
            title: hit.passage.title.clone(),
            score: f64::from(hit.score),
            metadata: hit.passage.metadata.clone(),
            identifier_match: false,
            semantic_rank: None,
            bm25_rank: None,
        })
        .collect::<Vec<_>>();
    let bm25 = initialization
        .bm25
        .search(query, 5)?
        .into_iter()
        .enumerate()
        .map(|(index, hit)| {
            let metadata = initialization
                .hybrid
                .passage_index(&hit.passage.passage_id)
                .and_then(|passage| initialization.semantic.passages.get(passage))
                .and_then(|passage| passage.metadata.clone());
            HitSignature {
                rank: index + 1,
                document_id: hit.passage.document_id.clone(),
                passage_id: hit.passage.passage_id.clone(),
                title: hit.passage.title.clone(),
                score: hit.score,
                metadata,
                identifier_match: false,
                semantic_rank: None,
                bm25_rank: None,
            }
        })
        .collect::<Vec<_>>();
    let outcome = hybrid::search(
        &initialization.semantic,
        &initialization.bm25,
        &initialization.hybrid,
        &initialization.model,
        query,
        5,
    )
    .map_err(|error| io::Error::other(error.to_string()))?;
    let identifier = IdentifierSignature {
        mode: outcome.identifier.mode.to_owned(),
        identifiers: outcome.identifier.identifiers.clone(),
        found: outcome.identifier.found,
        message: outcome.identifier.message.clone(),
    };
    let hybrid_hits = outcome
        .results
        .into_iter()
        .map(|hit| HitSignature {
            rank: hit.rank,
            document_id: hit.document_id,
            passage_id: hit.passage_id,
            title: hit.title,
            score: hit.score,
            metadata: hit.passage_metadata,
            identifier_match: hit.identifier_match,
            semantic_rank: hit.semantic_rank,
            bm25_rank: hit.bm25_rank,
        })
        .collect::<Vec<_>>();
    Ok(QuerySignature {
        semantic,
        bm25,
        hybrid: hybrid_hits,
        identifier,
    })
}

fn compare_hits(
    method: &str,
    fresh: &[HitSignature],
    cached: &[HitSignature],
    tolerance: f64,
) -> Result<()> {
    assert_eq!(
        fresh.len(),
        cached.len(),
        "{method} result count changed after cache load"
    );
    for (fresh, cached) in fresh.iter().zip(cached) {
        assert_eq!(fresh.rank, cached.rank, "{method} rank changed");
        assert_eq!(
            fresh.document_id, cached.document_id,
            "{method} document changed"
        );
        assert_eq!(
            fresh.passage_id, cached.passage_id,
            "{method} passage changed"
        );
        assert_eq!(fresh.title, cached.title, "{method} title changed");
        assert_eq!(
            fresh.metadata, cached.metadata,
            "{method} provenance changed"
        );
        assert_eq!(
            fresh.identifier_match, cached.identifier_match,
            "{method} identifier flag changed"
        );
        assert_eq!(
            fresh.semantic_rank, cached.semantic_rank,
            "{method} semantic rank changed"
        );
        assert_eq!(
            fresh.bm25_rank, cached.bm25_rank,
            "{method} BM25 rank changed"
        );
        assert!(
            (fresh.score - cached.score).abs() <= tolerance,
            "{method} score changed from {} to {}",
            fresh.score,
            cached.score
        );
    }
    Ok(())
}
