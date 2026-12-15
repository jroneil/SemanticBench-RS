use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use semanticbench::{
    api::{router, AppState},
    chunking::{
        ChunkingStrategy, DirectoryChunkConfig, DirectoryPassageConfig, TailBalancingConfig,
    },
    context::{ChannelContextConfig, ContextEnrichmentConfig, ContextPolicy},
    directory_index::{
        find_incremental_candidate, index_id, initialize_directory,
        initialize_directory_configured, load_planning_previous, plan_incremental_update,
        DirectoryIndexMode, DirectoryIndexSettings, IndexCompatibility, IndexCompatibilityStatus,
        IndexInitializationMode, IndexValidationStatus, DIRECTORY_INDEX_SCHEMA_VERSION,
    },
    hybrid,
    incremental::{
        catalog_from_simplified_corpus, plan_document_changes, DocumentChangeAction,
        DocumentChangeCounts, IndexOperationMode,
    },
    source::{load_directory, DirectoryLoad},
    Result,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};
use tower::ServiceExt;

const DATASET_NAME: &str = "incremental-tests-v1";
const CHUNKING: DirectoryChunkConfig = DirectoryChunkConfig {
    strategy: ChunkingStrategy::Heading,
    max_tokens: 128,
    overlap: 0,
};
const QUERIES: [&str; 5] = [
    "How do I reverse a posted receipt?",
    "inspection failure",
    "CAPA-301",
    "ZX-404",
    "NEW-1401",
];

struct TempWorkspace {
    root: PathBuf,
    docs: PathBuf,
    cache: PathBuf,
}

impl TempWorkspace {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "semanticbench-incremental-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let docs = root.join("docs");
        let cache = root.join("cache");
        let full_cache = root.join("full-cache");
        fs::create_dir_all(&docs).expect("create docs");
        fs::create_dir_all(&cache).expect("create cache");
        fs::create_dir_all(&full_cache).expect("create full cache");
        write(
            &docs,
            "receiving.md",
            "# Receiving\n\n## Reversing a posted receipt\n\nUse RCV-204 to reverse a posted receipt. Inspect the original receipt before approval.\n\n## Receiving inspection\n\nCheck quantity and condition before accepting material.\n",
        );
        write(
            &docs,
            "inspection.md",
            "# Inspection\n\n## Failure handling\n\nWhen an inspection fails, quarantine the affected lot and open CAPA-301. Notify the quality team.\n\n## Disposition options\n\nQuality approves rework or scrap after reviewing the inspection result.\n",
        );
        write(
            &docs,
            "calibration.md",
            "# Calibration\n\n## Instrument check\n\nVerify the reference weight before the shift. Record the calibration result.\n",
        );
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

    fn full_settings(&self) -> DirectoryIndexSettings {
        DirectoryIndexSettings {
            directory: self.root.join("full-cache"),
            mode: DirectoryIndexMode::Auto,
        }
    }

    fn current_generation(&self, loaded: &DirectoryLoad) -> String {
        let expected = IndexCompatibility::directory(loaded, CHUNKING);
        let current: Value = serde_json::from_slice(
            &fs::read(self.cache.join(expected.index_id()).join("current.json"))
                .expect("read current pointer"),
        )
        .expect("parse current pointer");
        current["generation"]
            .as_str()
            .expect("current generation")
            .to_owned()
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent");
    }
    fs::write(path, text).expect("write document");
}

fn mutate_workspace(workspace: &TempWorkspace) {
    let receiving = workspace.docs.join("receiving.md");
    let mut content = fs::read_to_string(&receiving).expect("read receiving");
    content.push_str("\nA source revision was appended for the incremental test.\n");
    fs::write(receiving, content).expect("write receiving");
    write(
        &workspace.docs,
        "added.md",
        "# Added Procedure\n\n## Added section\n\nThis procedure was added for incremental testing and uses identifier NEW-1401.\n",
    );
    fs::remove_file(workspace.docs.join("notes.md")).expect("delete notes");
    fs::rename(
        workspace.docs.join("calibration.md"),
        workspace.docs.join("calibration-procedure.md"),
    )
    .expect("rename calibration");
}

fn compare_hits(
    method: &str,
    left: &[semanticbench::search::Hit<'_>],
    right: &[semanticbench::search::Hit<'_>],
    tolerance: f64,
) {
    assert_eq!(left.len(), right.len(), "{method} result count changed");
    for (left, right) in left.iter().zip(right) {
        assert_eq!(left.passage.document_id, right.passage.document_id);
        assert_eq!(left.passage.passage_id, right.passage.passage_id);
        assert_eq!(left.passage.title, right.passage.title);
        assert_eq!(left.passage.text, right.passage.text);
        assert!(
            (f64::from(left.score) - f64::from(right.score)).abs() <= tolerance,
            "{method} score changed: {} versus {}",
            left.score,
            right.score
        );
    }
}

fn compare_bm25_hits(
    left: &[semanticbench::bm25::Hit<'_>],
    right: &[semanticbench::bm25::Hit<'_>],
) {
    assert_eq!(left.len(), right.len(), "bm25 result count changed");
    for (left, right) in left.iter().zip(right) {
        assert_eq!(left.passage.document_id, right.passage.document_id);
        assert_eq!(left.passage.passage_id, right.passage.passage_id);
        assert_eq!(left.passage.title, right.passage.title);
        assert_eq!(left.passage.text, right.passage.text);
        assert!(
            (left.score - right.score).abs() <= 1e-9,
            "bm25 score changed: {} versus {}",
            left.score,
            right.score
        );
    }
}

fn compare_queries(
    left: &semanticbench::directory_index::DirectoryInitialization,
    right: &semanticbench::directory_index::DirectoryInitialization,
) -> Result<()> {
    for query in QUERIES {
        let left_semantic = left.semantic.search(&left.model, query, 5)?;
        let right_semantic = right.semantic.search(&right.model, query, 5)?;
        compare_hits("semantic", &left_semantic, &right_semantic, 1e-6);
        let left_bm25 = left.bm25.search(query, 5)?;
        let right_bm25 = right.bm25.search(query, 5)?;
        compare_bm25_hits(&left_bm25, &right_bm25);
        let left_hybrid = hybrid::search(
            &left.semantic,
            &left.bm25,
            &left.hybrid,
            &left.model,
            query,
            5,
        )
        .map_err(|error| io::Error::other(error.to_string()))?;
        let right_hybrid = hybrid::search(
            &right.semantic,
            &right.bm25,
            &right.hybrid,
            &right.model,
            query,
            5,
        )
        .map_err(|error| io::Error::other(error.to_string()))?;
        assert_eq!(left_hybrid.identifier.mode, right_hybrid.identifier.mode);
        assert_eq!(
            left_hybrid.identifier.identifiers,
            right_hybrid.identifier.identifiers
        );
        assert_eq!(left_hybrid.identifier.found, right_hybrid.identifier.found);
        assert_eq!(left_hybrid.results.len(), right_hybrid.results.len());
        for (left, right) in left_hybrid.results.iter().zip(&right_hybrid.results) {
            assert_eq!(left.rank, right.rank);
            assert_eq!(left.document_id, right.document_id);
            assert_eq!(left.passage_id, right.passage_id);
            assert!(
                (left.score - right.score).abs() <= 1e-9,
                "hybrid score changed"
            );
            assert_eq!(left.identifier_match, right.identifier_match);
            assert_eq!(left.semantic_rank, right.semantic_rank);
            assert_eq!(left.bm25_rank, right.bm25_rank);
        }
    }
    Ok(())
}

fn assert_logical_equivalence(
    left: &semanticbench::directory_index::DirectoryInitialization,
    right: &semanticbench::directory_index::DirectoryInitialization,
) -> Result<()> {
    assert_eq!(left.lifecycle.index_id, right.lifecycle.index_id);
    assert_eq!(left.semantic.document_count, right.semantic.document_count);
    assert_eq!(left.semantic.passages.len(), right.semantic.passages.len());
    let mut embeddings_equal = true;
    for (left, right) in left.semantic.passages.iter().zip(&right.semantic.passages) {
        assert_eq!(left.document_id, right.document_id);
        assert_eq!(left.title, right.title);
        assert_eq!(left.passage_id, right.passage_id);
        assert_eq!(left.ordinal, right.ordinal);
        assert_eq!(left.text, right.text);
        assert_eq!(left.metadata, right.metadata);
        assert_eq!(left.embedding.len(), right.embedding.len());
        for (a, b) in left.embedding.iter().zip(&right.embedding) {
            if (a - b).abs() > 1e-5 {
                embeddings_equal = false;
            }
        }
    }
    assert!(
        embeddings_equal,
        "incremental and rebuilt embeddings differ"
    );
    assert_eq!(left.bm25.passages.len(), right.bm25.passages.len());
    for (left, right) in left.bm25.passages.iter().zip(&right.bm25.passages) {
        assert_eq!(left.document_id, right.document_id);
        assert_eq!(left.passage_id, right.passage_id);
        assert_eq!(left.text, right.text);
    }
    compare_queries(left, right)?;
    Ok(())
}

#[test]
fn incremental_update_matches_complete_rebuild_and_reuses_embeddings() -> Result<()> {
    let workspace = TempWorkspace::new("equivalence");
    let base = workspace.load()?;
    let initial = initialize_directory(
        &base,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    assert_eq!(
        initial
            .last_operation
            .as_ref()
            .map(|operation| operation.mode),
        Some(IndexOperationMode::Full)
    );
    mutate_workspace(&workspace);
    let mutated = workspace.load()?;
    let incremental = initialize_directory(
        &mutated,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Incremental),
    )?;
    let operation = incremental
        .last_operation
        .as_ref()
        .expect("incremental operation metadata");
    assert_eq!(operation.mode, IndexOperationMode::Incremental);
    assert_eq!(
        operation.document_changes,
        Some(DocumentChangeCounts {
            previous_documents: 4,
            current_documents: 4,
            unchanged: 1,
            added: 1,
            modified: 1,
            deleted: 1,
            renamed: 1,
            incompatible: 0,
        })
    );
    assert!(operation.embeddings.reused > 0);
    assert!(operation.embeddings.generated > 0);
    assert!(operation.embeddings.reuse_percentage > 0.0);
    assert_eq!(
        incremental.lifecycle.compatibility,
        IndexCompatibilityStatus::Stale
    );
    assert_eq!(
        incremental.lifecycle.schema_version,
        Some(DIRECTORY_INDEX_SCHEMA_VERSION)
    );
    let complete = initialize_directory(&mutated, CHUNKING, &workspace.full_settings())?;
    assert_eq!(
        complete
            .last_operation
            .as_ref()
            .map(|operation| operation.mode),
        Some(IndexOperationMode::Full)
    );
    assert_eq!(incremental.lifecycle.index_id, complete.lifecycle.index_id);
    assert_logical_equivalence(&incremental, &complete)?;
    assert_eq!(
        incremental.semantic.passages.len(),
        complete.semantic.passages.len()
    );
    Ok(())
}

#[test]
fn no_change_incremental_request_loads_the_exact_index_and_plans_no_work() -> Result<()> {
    let workspace = TempWorkspace::new("no-change");
    let loaded = workspace.load()?;
    let initial = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    let before = initial.lifecycle.index_id.clone();
    let loaded_again = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Incremental),
    )?;
    assert_eq!(
        loaded_again.lifecycle.initialization_mode,
        IndexInitializationMode::Loaded
    );
    assert_eq!(loaded_again.lifecycle.index_id, before);
    assert_eq!(
        loaded_again
            .last_operation
            .as_ref()
            .map(|operation| operation.mode),
        Some(IndexOperationMode::Full)
    );
    let previous = load_planning_previous(
        &workspace.settings(DirectoryIndexMode::Incremental),
        &IndexCompatibility::directory(&loaded, CHUNKING),
        &loaded.corpus,
    )
    .expect("previous index for planning");
    let plan = plan_incremental_update(
        &loaded.corpus,
        &previous,
        &IndexCompatibility::directory(&loaded, CHUNKING),
    )?;
    assert!(plan.source_unchanged);
    assert_eq!(plan.document_changes.unchanged, 4);
    assert_eq!(plan.document_changes.added, 0);
    assert_eq!(plan.reusable_embeddings, plan.previous_embeddings);
    assert_eq!(plan.embeddings_to_remove, 0);
    Ok(())
}

#[test]
fn document_plan_is_deterministic_and_conservative_about_duplicate_content() -> Result<()> {
    let workspace = TempWorkspace::new("plan");
    let base = workspace.load()?;
    let base_catalog = catalog_from_simplified_corpus(&base.corpus)?;
    mutate_workspace(&workspace);
    let mutated = workspace.load()?;
    let plan = plan_document_changes(&mutated.corpus, &base_catalog)?;
    assert_eq!(plan.counts.renamed, 1);
    assert_eq!(plan.counts.added, 1);
    assert_eq!(plan.counts.modified, 1);
    assert_eq!(plan.counts.deleted, 1);
    assert_eq!(plan.counts.unchanged, 1);
    let first = plan.actions.iter().find_map(|action| match action {
        DocumentChangeAction::Renamed {
            old_document_id,
            new_document_id,
            ..
        } => Some((old_document_id, new_document_id)),
        _ => None,
    });
    assert!(first.is_some(), "expected a unique rename");
    let again = plan_document_changes(&mutated.corpus, &base_catalog)?;
    assert_eq!(
        serde_json::to_value(&plan)?,
        serde_json::to_value(&again)?,
        "plan must be deterministic"
    );

    let duplicate_workspace = TempWorkspace::new("duplicate");
    write(
        &duplicate_workspace.docs,
        "duplicate-a.md",
        "# Duplicate\n\nSame content.\n",
    );
    write(
        &duplicate_workspace.docs,
        "duplicate-b.md",
        "# Duplicate\n\nSame content.\n",
    );
    let duplicate_base = duplicate_workspace.load()?;
    let duplicate_catalog = catalog_from_simplified_corpus(&duplicate_base.corpus)?;
    fs::rename(
        duplicate_workspace.docs.join("duplicate-a.md"),
        duplicate_workspace.docs.join("duplicate-renamed.md"),
    )?;
    let duplicate_mutated = duplicate_workspace.load()?;
    let duplicate_plan = plan_document_changes(&duplicate_mutated.corpus, &duplicate_catalog)?;
    assert_eq!(
        duplicate_plan.counts.renamed, 0,
        "identical content under two identities is an ambiguous rename"
    );
    assert_eq!(duplicate_plan.counts.added, 1);
    assert_eq!(duplicate_plan.counts.deleted, 1);
    Ok(())
}

#[test]
fn same_size_content_change_is_detected_without_timestamps() -> Result<()> {
    let workspace = TempWorkspace::new("same-size");
    let base = workspace.load()?;
    let catalog = catalog_from_simplified_corpus(&base.corpus)?;
    let path = workspace.docs.join("notes.md");
    let before = fs::read(&path)?;
    let original_modified = fs::metadata(&path)?.modified()?;
    let mut changed = base
        .corpus
        .documents
        .iter()
        .find(|document| {
            document
                .metadata
                .as_ref()
                .is_some_and(|metadata| metadata.relative_path == "notes.md")
        })
        .expect("notes document")
        .text
        .clone();
    assert!(changed.ends_with('\n'));
    changed.replace_range(0..1, "N");
    assert_eq!(changed.len(), before.len());
    fs::write(&path, changed)?;
    let file = fs::OpenOptions::new().write(true).open(&path)?;
    file.set_times(fs::FileTimes::new().set_modified(original_modified))?;
    let mutated = workspace.load()?;
    let plan = plan_document_changes(&mutated.corpus, &catalog)?;
    assert_eq!(plan.counts.modified, 1);
    assert_eq!(plan.counts.unchanged, 3);
    Ok(())
}

#[test]
fn incompatible_configuration_and_corrupt_cache_fall_back_to_complete_builds() -> Result<()> {
    let workspace = TempWorkspace::new("fallbacks");
    let loaded = workspace.load()?;
    initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    let different = DirectoryChunkConfig {
        strategy: ChunkingStrategy::Heading,
        max_tokens: 64,
        overlap: 0,
    };
    let incompatible = initialize_directory(
        &loaded,
        different,
        &workspace.settings(DirectoryIndexMode::Incremental),
    )?;
    let operation = incompatible
        .last_operation
        .as_ref()
        .expect("fallback operation metadata");
    assert_eq!(operation.mode, IndexOperationMode::Full);
    assert!(operation.fallback_reason.is_some());
    assert_eq!(operation.embeddings.reused, 0);
    assert_eq!(
        incompatible.lifecycle.compatibility,
        IndexCompatibilityStatus::Incompatible
    );

    let corrupt_workspace = TempWorkspace::new("corrupt-fallback");
    let corrupt_loaded = corrupt_workspace.load()?;
    let built = initialize_directory(
        &corrupt_loaded,
        CHUNKING,
        &corrupt_workspace.settings(DirectoryIndexMode::Auto),
    )?;
    let expected = IndexCompatibility::directory(&corrupt_loaded, CHUNKING);
    let entry = corrupt_workspace.cache.join(expected.index_id());
    let generation = corrupt_workspace.current_generation(&corrupt_loaded);
    fs::write(entry.join(&generation).join("embeddings.bin"), b"")?;
    let rebuilt = initialize_directory(
        &corrupt_loaded,
        CHUNKING,
        &corrupt_workspace.settings(DirectoryIndexMode::Incremental),
    )?;
    let operation = rebuilt
        .last_operation
        .as_ref()
        .expect("rebuild operation metadata");
    assert_eq!(operation.mode, IndexOperationMode::Full);
    assert!(operation.fallback_reason.is_some());
    assert_eq!(rebuilt.lifecycle.validation, IndexValidationStatus::Valid);
    assert_eq!(built.lifecycle.index_id, rebuilt.lifecycle.index_id);
    Ok(())
}

#[test]
fn source_mutation_during_processing_rejects_publication_and_preserves_current() -> Result<()> {
    let workspace = TempWorkspace::new("source-mutation");
    let loaded = workspace.load()?;
    let initial = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    let expected = IndexCompatibility::directory(&loaded, CHUNKING);
    let entry = workspace.cache.join(expected.index_id());
    let current_before = fs::read(entry.join("current.json"))?;
    let original_receiving = fs::read_to_string(workspace.docs.join("receiving.md"))?;
    let docs = workspace.docs.clone();
    let writer = thread::spawn(move || {
        thread::sleep(Duration::from_millis(250));
        let path = docs.join("receiving.md");
        let mut content = fs::read_to_string(&path).expect("read document for mutation");
        content.push_str("\nMutation during indexing.\n");
        fs::write(path, content).expect("write mutated document");
    });
    let result = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Rebuild),
    );
    writer.join().expect("mutation thread");
    let error = match result {
        Ok(_) => panic!("source mutation must reject publication"),
        Err(error) => error.to_string(),
    };
    assert!(error.contains("source changed"), "{error}");
    assert_eq!(fs::read(entry.join("current.json"))?, current_before);
    assert_eq!(
        initial.lifecycle.index_id.as_deref(),
        Some(expected.index_id().as_str())
    );
    fs::write(workspace.docs.join("receiving.md"), original_receiving)?;
    let loaded_after = initialize_directory(
        &workspace.load()?,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    assert_eq!(
        loaded_after.lifecycle.initialization_mode,
        IndexInitializationMode::Loaded
    );
    Ok(())
}

#[test]
fn legacy_schema_2_index_loads_but_incremental_reuse_requires_schema_3() -> Result<()> {
    let workspace = TempWorkspace::new("legacy");
    let loaded = workspace.load()?;
    initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    let expected = IndexCompatibility::directory(&loaded, CHUNKING);
    let new_entry = workspace.cache.join(expected.index_id());
    let generation = workspace.current_generation(&loaded);
    let generation_path = new_entry.join(&generation);
    let mut manifest: Value =
        serde_json::from_slice(&fs::read(generation_path.join("manifest.json"))?)?;
    manifest["schema_version"] = 2.into();
    manifest["compatibility"]["schema_version"] = 2.into();
    manifest
        .as_object_mut()
        .expect("manifest object")
        .remove("build_operation");
    manifest["files"]
        .as_object_mut()
        .expect("files object")
        .remove("document_catalog");
    let compatibility: IndexCompatibility =
        serde_json::from_value(manifest["compatibility"].clone())?;
    let old_id = index_id(&compatibility);
    manifest["index_id"] = old_id.clone().into();
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)?;
    fs::write(generation_path.join("manifest.json"), &manifest_bytes)?;
    let old_entry = workspace.cache.join(&old_id);
    fs::create_dir_all(&old_entry)?;
    fs::rename(&generation_path, old_entry.join(&generation))?;
    fs::remove_file(old_entry.join(&generation).join("document_catalog.json"))?;
    fs::remove_dir_all(&new_entry)?;
    let pointer = serde_json::json!({
        "index_id": old_id,
        "generation": generation,
        "manifest_sha256": format!("{:x}", Sha256::digest(&manifest_bytes)),
    });
    fs::write(
        old_entry.join("current.json"),
        serde_json::to_vec_pretty(&pointer)?,
    )?;

    let legacy = initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::CacheOnly),
    )?;
    assert_eq!(
        legacy.lifecycle.initialization_mode,
        IndexInitializationMode::Loaded
    );
    assert_eq!(legacy.lifecycle.schema_version, Some(2));
    assert!(legacy.last_operation.is_none());
    let settings = workspace.settings(DirectoryIndexMode::Incremental);
    assert!(find_incremental_candidate(&settings, &expected).is_none());
    let previous = load_planning_previous(&settings, &expected, &loaded.corpus)
        .expect("legacy planning source");
    let plan = plan_incremental_update(&loaded.corpus, &previous, &expected)?;
    assert!(!plan.compatible);
    assert!(plan
        .fallback_reason
        .as_deref()
        .is_some_and(|reason| reason.contains("schema")));
    Ok(())
}

#[test]
fn phase13_tail_and_context_configuration_matches_a_complete_rebuild() -> Result<()> {
    let workspace = TempWorkspace::new("context-tail");
    let loaded = workspace.load()?;
    let config = DirectoryPassageConfig {
        chunking: CHUNKING,
        tail_balancing: TailBalancingConfig {
            enabled: true,
            minimum_tail_tokens: 32,
        },
        context_enrichment: ContextEnrichmentConfig {
            semantic: ChannelContextConfig {
                policy: ContextPolicy::TitleAndHeadingHierarchy,
                max_tokens: 48,
            },
            bm25: ChannelContextConfig {
                policy: ContextPolicy::HeadingHierarchy,
                max_tokens: 48,
            },
        },
    };
    let initial = initialize_directory_configured(
        &loaded,
        config,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    assert_eq!(
        initial.lifecycle.schema_version,
        Some(DIRECTORY_INDEX_SCHEMA_VERSION)
    );
    mutate_workspace(&workspace);
    let mutated = workspace.load()?;
    let incremental = initialize_directory_configured(
        &mutated,
        config,
        &workspace.settings(DirectoryIndexMode::Incremental),
    )?;
    let complete = initialize_directory_configured(&mutated, config, &workspace.full_settings())?;
    assert_eq!(incremental.lifecycle.index_id, complete.lifecycle.index_id);
    assert_eq!(
        incremental
            .last_operation
            .as_ref()
            .map(|operation| operation.mode),
        Some(IndexOperationMode::Incremental)
    );
    assert_logical_equivalence(&incremental, &complete)?;
    Ok(())
}

#[test]
fn tail_context_model_and_tokenizer_changes_prevent_incremental_reuse() -> Result<()> {
    let workspace = TempWorkspace::new("compatibility");
    let loaded = workspace.load()?;
    initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    let settings = workspace.settings(DirectoryIndexMode::Incremental);
    let base = IndexCompatibility::directory(&loaded, CHUNKING);
    let previous =
        load_planning_previous(&settings, &base, &loaded.corpus).expect("base index for planning");
    let mut tail = base.clone();
    tail.tail_balancing = TailBalancingConfig {
        enabled: true,
        minimum_tail_tokens: 32,
    };
    let plan = plan_incremental_update(&loaded.corpus, &previous, &tail)?;
    assert!(!plan.compatible);
    assert!(plan
        .fallback_reason
        .as_deref()
        .is_some_and(|reason| reason.contains("tail balancing")));

    let mut context = base.clone();
    context.context_enrichment.semantic = ChannelContextConfig {
        policy: ContextPolicy::HeadingHierarchy,
        max_tokens: 32,
    };
    let plan = plan_incremental_update(&loaded.corpus, &previous, &context)?;
    assert!(!plan.compatible);
    assert!(plan
        .fallback_reason
        .as_deref()
        .is_some_and(|reason| reason.contains("context enrichment")));

    let mut bm25_context = base.clone();
    bm25_context.context_enrichment.bm25 = ChannelContextConfig {
        policy: ContextPolicy::CurrentHeading,
        max_tokens: 32,
    };
    let plan = plan_incremental_update(&loaded.corpus, &previous, &bm25_context)?;
    assert!(!plan.compatible);

    let mut model = base.clone();
    model.model.revision.push_str("-metadata-test");
    let plan = plan_incremental_update(&loaded.corpus, &previous, &model)?;
    assert!(!plan.compatible);
    assert!(plan
        .fallback_reason
        .as_deref()
        .is_some_and(|reason| reason.contains("model revision")));

    let mut tokenizer = base.clone();
    tokenizer.model.tokenizer.push_str("/metadata-test");
    let plan = plan_incremental_update(&loaded.corpus, &previous, &tokenizer)?;
    assert!(!plan.compatible);

    let mut chunking = base;
    chunking.chunking.max_tokens = 64;
    let plan = plan_incremental_update(&loaded.corpus, &previous, &chunking)?;
    assert!(!plan.compatible);
    Ok(())
}

#[test]
fn renamed_document_with_changed_context_title_does_not_reuse_embeddings() -> Result<()> {
    let workspace = TempWorkspace::new("rename-title-context");
    write(
        &workspace.docs,
        "plain.md",
        "Plain procedure text for RCV-204 without a Markdown heading.\n",
    );
    let config = DirectoryPassageConfig {
        chunking: CHUNKING,
        tail_balancing: TailBalancingConfig::default(),
        context_enrichment: ContextEnrichmentConfig {
            semantic: ChannelContextConfig {
                policy: ContextPolicy::TitleAndHeadingHierarchy,
                max_tokens: 48,
            },
            bm25: ChannelContextConfig::default(),
        },
    };
    let base = workspace.load()?;
    let initial = initialize_directory_configured(
        &base,
        config,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    let base_previous_embeddings = initial.last_operation.as_ref().unwrap().embeddings.total;
    fs::rename(
        workspace.docs.join("plain.md"),
        workspace.docs.join("plain-renamed.md"),
    )?;
    let mutated = workspace.load()?;
    let incremental = initialize_directory_configured(
        &mutated,
        config,
        &workspace.settings(DirectoryIndexMode::Incremental),
    )?;
    let operation = incremental
        .last_operation
        .as_ref()
        .expect("operation metadata");
    assert_eq!(operation.mode, IndexOperationMode::Incremental);
    assert_eq!(operation.document_changes.as_ref().unwrap().renamed, 1);
    assert_eq!(operation.document_changes.as_ref().unwrap().unchanged, 4);
    assert!(
        operation.embeddings.reused < base_previous_embeddings,
        "renaming a title-context document must regenerate its embeddings"
    );
    assert_eq!(operation.embeddings.reused, operation.passages.reused);
    let complete = initialize_directory_configured(&mutated, config, &workspace.full_settings())?;
    assert_logical_equivalence(&incremental, &complete)?;
    Ok(())
}

async fn api_info(state: AppState) -> (StatusCode, Value) {
    let response = router(state)
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/info")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let status = response.status();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    (status, serde_json::from_slice(&bytes).expect("JSON"))
}

#[tokio::test]
async fn api_separates_current_state_from_the_last_operation() -> Result<()> {
    let workspace = TempWorkspace::new("api");
    let loaded = workspace.load()?;
    initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    mutate_workspace(&workspace);
    let mutated = workspace.load()?;
    let incremental = initialize_directory(
        &mutated,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Incremental),
    )?;
    let state = AppState::load_persistent_directory(mutated.corpus.clone(), incremental, 1)?;
    let (status, info) = api_info(state).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(info["index_lifecycle"]["initialization_mode"], "built");
    assert_eq!(info["index_lifecycle"]["schema_version"], 3);
    assert_eq!(info["last_index_operation"]["mode"], "incremental");
    assert_eq!(
        info["last_index_operation"]["document_changes"]["unchanged"],
        1
    );
    assert_eq!(
        info["last_index_operation"]["document_changes"]["renamed"],
        1
    );
    assert!(info["last_index_operation"]["embeddings"]["reused"]
        .as_u64()
        .is_some_and(|reused| reused > 0));
    assert_eq!(info["last_index_operation"]["source_revalidated"], true);

    let loaded_index = initialize_directory(
        &mutated,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::CacheOnly),
    )?;
    let state = AppState::load_persistent_directory(mutated.corpus.clone(), loaded_index, 1)?;
    let (status, info) = api_info(state).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(info["index_lifecycle"]["initialization_mode"], "loaded");
    assert_eq!(info["index_lifecycle"]["schema_version"], 3);
    assert_eq!(info["last_index_operation"]["mode"], "incremental");
    assert_eq!(info["document_count"], 4);
    Ok(())
}

#[test]
fn corrupt_source_changed_candidate_falls_back_with_an_invalid_previous_reason() -> Result<()> {
    let workspace = TempWorkspace::new("corrupt-candidate");
    let loaded = workspace.load()?;
    initialize_directory(
        &loaded,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    let expected = IndexCompatibility::directory(&loaded, CHUNKING);
    let entry = workspace.cache.join(expected.index_id());
    let generation = workspace.current_generation(&loaded);
    fs::write(entry.join(&generation).join("embeddings.bin"), b"")?;
    mutate_workspace(&workspace);
    let mutated = workspace.load()?;
    let rebuilt = initialize_directory(
        &mutated,
        CHUNKING,
        &workspace.settings(DirectoryIndexMode::Incremental),
    )?;
    let operation = rebuilt.last_operation.as_ref().expect("operation metadata");
    assert_eq!(operation.mode, IndexOperationMode::Full);
    assert!(
        operation
            .fallback_reason
            .as_deref()
            .is_some_and(
                |reason| reason.contains("could not be used") || reason.contains("invalid")
            ),
        "{:?}",
        operation.fallback_reason
    );
    assert_eq!(
        rebuilt.lifecycle.compatibility,
        IndexCompatibilityStatus::InvalidCache
    );
    let complete = initialize_directory(&mutated, CHUNKING, &workspace.full_settings())?;
    assert_logical_equivalence(&rebuilt, &complete)?;
    Ok(())
}
