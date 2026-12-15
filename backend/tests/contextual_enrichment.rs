use semanticbench::{
    bm25,
    chunking::{
        ChunkingStrategy, DirectoryChunkConfig, DirectoryPassageConfig, TailBalancingConfig,
    },
    context::{ChannelContextConfig, ContextEnrichmentConfig, ContextPolicy},
    directory_index::{
        find_near_matches, initialize_directory_configured, DirectoryIndexMode,
        DirectoryIndexSettings, IndexCompatibility, IndexInitializationMode,
    },
    hybrid,
    search::Index as SemanticIndex,
    source::load_directory,
    Embedder, Result,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

const DATASET_NAME: &str = "contextual-tests-v1";

struct TempWorkspace {
    root: PathBuf,
    docs: PathBuf,
    cache: PathBuf,
}

impl TempWorkspace {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "semanticbench-contextual-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        let docs = root.join("docs");
        let cache = root.join("cache");
        fs::create_dir_all(&docs).expect("create docs");
        fs::create_dir_all(&cache).expect("create cache");
        write(
            &docs,
            "manual.md",
            "# Larkspur Service Manual\n\n## Pump A seal replacement — PMP-101\n\n### Installation\n\nFit the new O-ring and tighten the housing bolts. Keep the work area dry. Record the completion code PMP-101 on the work order.\n\nVerify the installation with the shift lead.\n\n## Valve A isolation — VLV-310\n\n### Isolation procedure\n\nClose the upstream valve and confirm that the pressure gauge reads zero. Apply the lockout tag before opening the actuator cover.\n\n## Naturally short\n\nCall the shift lead.\n",
        );
        write(
            &docs,
            "runbook.md",
            "# Larkspur Runbook\n\n## Real restore\n\nStop the target service and replace the data directory. Start the replacement server with the restored files and open the login page. Run the smoke query and compare the row count with the backup manifest. The service owner must approve the restore before the port is reopened to users. Keep the previous data directory in a protected location until the replacement has passed the smoke check. Record the restore window, the backup timestamp, and the row count in the incident record. If the restore fails, keep the logs and escalate to the database owner. The real restore is complete only after the service owner signs the incident record.\n\nVerify the login page.\n\n## Backup verification\n\nCompare the backup size and the checksum with the backup manifest.\n",
        );
        Self { root, docs, cache }
    }

    fn load(&self) -> Result<semanticbench::source::DirectoryLoad> {
        load_directory(&self.docs, Some(DATASET_NAME), &[])
    }

    fn settings(&self, mode: DirectoryIndexMode) -> DirectoryIndexSettings {
        DirectoryIndexSettings {
            directory: self.cache.clone(),
            mode,
        }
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

fn base_config() -> DirectoryPassageConfig {
    DirectoryPassageConfig {
        chunking: DirectoryChunkConfig {
            strategy: ChunkingStrategy::Heading,
            max_tokens: 128,
            overlap: 0,
        },
        ..DirectoryPassageConfig::default()
    }
}

fn tail_config() -> DirectoryPassageConfig {
    DirectoryPassageConfig {
        tail_balancing: TailBalancingConfig {
            enabled: true,
            minimum_tail_tokens: 32,
        },
        ..base_config()
    }
}

fn semantic_config(policy: ContextPolicy, budget: usize) -> DirectoryPassageConfig {
    DirectoryPassageConfig {
        context_enrichment: ContextEnrichmentConfig {
            semantic: ChannelContextConfig {
                policy,
                max_tokens: budget,
            },
            bm25: ChannelContextConfig::default(),
        },
        ..base_config()
    }
}

fn combined_config(tail: bool) -> DirectoryPassageConfig {
    DirectoryPassageConfig {
        tail_balancing: TailBalancingConfig {
            enabled: tail,
            minimum_tail_tokens: 32,
        },
        context_enrichment: ContextEnrichmentConfig {
            semantic: ChannelContextConfig {
                policy: ContextPolicy::HeadingHierarchy,
                max_tokens: 48,
            },
            bm25: ChannelContextConfig {
                policy: ContextPolicy::HeadingHierarchy,
                max_tokens: 48,
            },
        },
        ..base_config()
    }
}

#[test]
fn semantic_only_bm25_only_combined_and_baseline_metadata_are_distinct() -> Result<()> {
    let workspace = TempWorkspace::new("metadata");
    let loaded = workspace.load()?;
    let model = Embedder::load()?;
    let baseline = SemanticIndex::build_directory_configured(
        &model,
        &loaded.corpus,
        loaded.fingerprint.clone(),
        base_config(),
    )?;
    let semantic_only = SemanticIndex::build_directory_configured(
        &model,
        &loaded.corpus,
        loaded.fingerprint.clone(),
        semantic_config(ContextPolicy::HeadingHierarchy, 48),
    )?;
    let bm25_only = SemanticIndex::build_directory_configured(
        &model,
        &loaded.corpus,
        loaded.fingerprint.clone(),
        DirectoryPassageConfig {
            context_enrichment: ContextEnrichmentConfig {
                semantic: ChannelContextConfig::default(),
                bm25: ChannelContextConfig {
                    policy: ContextPolicy::HeadingHierarchy,
                    max_tokens: 48,
                },
            },
            ..base_config()
        },
    )?;
    let combined = SemanticIndex::build_directory_configured(
        &model,
        &loaded.corpus,
        loaded.fingerprint.clone(),
        combined_config(false),
    )?;
    let find = |index: &SemanticIndex, path: &str| {
        index
            .passages
            .iter()
            .find(|passage| {
                passage
                    .metadata
                    .as_ref()
                    .is_some_and(|metadata| metadata.heading_path.join(" > ").ends_with(path))
            })
            .expect("expected passage")
            .clone()
    };
    let base = find(
        &baseline,
        "Pump A seal replacement — PMP-101 > Installation",
    );
    let base_metadata = base.metadata.as_ref().expect("metadata");
    assert!(base_metadata.semantic_input.is_none());
    assert!(base_metadata.bm25_input.is_none());
    assert!(base_metadata.context.is_none());
    assert!(!base_metadata.tail_balanced);

    let sem = find(
        &semantic_only,
        "Pump A seal replacement — PMP-101 > Installation",
    );
    let sem_metadata = sem.metadata.as_ref().expect("metadata");
    assert_eq!(sem.text, base.text);
    let sem_context = sem_metadata.context.as_ref().expect("context");
    assert!(sem_metadata.semantic_input.is_some());
    assert!(sem_metadata.bm25_input.is_none());
    assert!(sem_context.semantic_prefix.is_some());
    assert!(sem_context.bm25_prefix.is_none());
    assert!(!sem_context.bm25_omitted);
    assert!(sem_metadata
        .semantic_input
        .as_deref()
        .expect("semantic input")
        .ends_with(&sem.text));

    let lex = find(
        &bm25_only,
        "Pump A seal replacement — PMP-101 > Installation",
    );
    let lex_metadata = lex.metadata.as_ref().expect("metadata");
    assert!(lex_metadata.semantic_input.is_none());
    assert!(lex_metadata.bm25_input.is_some());
    let lex_context = lex_metadata.context.as_ref().expect("context");
    assert!(lex_context.semantic_prefix.is_none());
    assert!(!lex_context.semantic_omitted);
    assert!(lex_context.bm25_prefix.is_some());
    assert!(lex_metadata
        .bm25_input
        .as_deref()
        .expect("BM25 input")
        .ends_with(&lex.text));

    let both = find(
        &combined,
        "Pump A seal replacement — PMP-101 > Installation",
    );
    let both_metadata = both.metadata.as_ref().expect("metadata");
    assert!(both_metadata.semantic_input.is_some());
    assert!(both_metadata.bm25_input.is_some());
    assert!(both_metadata
        .semantic_input
        .as_deref()
        .expect("semantic input")
        .find("Pump A seal replacement — PMP-101")
        .is_some());

    let combined_again = SemanticIndex::build_directory_configured(
        &model,
        &loaded.corpus,
        loaded.fingerprint.clone(),
        combined_config(false),
    )?;
    assert_eq!(combined.passages.len(), combined_again.passages.len());
    for (left, right) in combined.passages.iter().zip(&combined_again.passages) {
        assert_eq!(left.text, right.text);
        assert_eq!(
            left.metadata.as_ref().expect("metadata").semantic_input,
            right.metadata.as_ref().expect("metadata").semantic_input
        );
        assert_eq!(
            left.metadata.as_ref().expect("metadata").bm25_input,
            right.metadata.as_ref().expect("metadata").bm25_input
        );
    }
    Ok(())
}

#[test]
fn context_prefixes_do_not_change_exact_identifier_evidence() -> Result<()> {
    let workspace = TempWorkspace::new("identifier");
    let loaded = workspace.load()?;
    let model = Embedder::load()?;
    let semantic = SemanticIndex::build_directory_configured(
        &model,
        &loaded.corpus,
        loaded.fingerprint.clone(),
        combined_config(false),
    )?;
    let passage = semantic
        .passages
        .iter()
        .find(|passage| {
            passage.metadata.as_ref().is_some_and(|metadata| {
                metadata
                    .heading_path
                    .join(" > ")
                    .ends_with("Valve A isolation — VLV-310 > Isolation procedure")
            })
        })
        .expect("valve passage");
    let metadata = passage.metadata.as_ref().expect("metadata");
    assert!(!passage.text.contains("VLV-310"));
    assert!(metadata
        .heading_path
        .iter()
        .any(|heading| heading.contains("VLV-310")));
    assert!(metadata
        .semantic_input
        .as_deref()
        .expect("semantic input")
        .contains("VLV-310"));
    assert!(metadata
        .bm25_input
        .as_deref()
        .expect("BM25 input")
        .contains("VLV-310"));

    let bm25_index = bm25::Index::build_from_passages(
        &loaded.corpus.dataset_id,
        &loaded.fingerprint,
        loaded.corpus.documents.len(),
        &semantic.passages,
        bm25::Parameters::default(),
    )?;
    assert!(bm25_index
        .passages
        .iter()
        .all(|stored| !stored.text.contains("VLV-310")));
    let hybrid_index = hybrid::HybridIndex::build(&semantic);
    let outcome = hybrid::search(&semantic, &bm25_index, &hybrid_index, &model, "VLV-310", 5)?;
    assert_eq!(outcome.identifier.mode, "identifier_only");
    assert_eq!(outcome.identifier.found, Some(false));
    assert!(outcome.results.is_empty());

    let source_heading = semantic
        .passages
        .iter()
        .find(|passage| {
            passage.metadata.as_ref().is_some_and(|metadata| {
                metadata
                    .heading_path
                    .join(" > ")
                    .ends_with("Pump A seal replacement — PMP-101 > Installation")
            })
        })
        .expect("installation passage");
    assert!(source_heading.text.contains("PMP-101"));
    Ok(())
}

#[test]
fn persisted_contextual_index_roundtrips_and_matches_a_fresh_build() -> Result<()> {
    let workspace = TempWorkspace::new("parity");
    let loaded = workspace.load()?;
    let config = combined_config(true);
    let built = initialize_directory_configured(
        &loaded,
        config,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    assert_eq!(
        built.lifecycle.initialization_mode,
        IndexInitializationMode::Built
    );
    let cached = initialize_directory_configured(
        &loaded,
        config,
        &workspace.settings(DirectoryIndexMode::CacheOnly),
    )?;
    assert_eq!(
        cached.lifecycle.initialization_mode,
        IndexInitializationMode::Loaded
    );
    assert_eq!(built.lifecycle.index_id, cached.lifecycle.index_id);
    assert_eq!(
        built.semantic.passages.len(),
        cached.semantic.passages.len()
    );
    assert!(built.semantic.passages.iter().any(|passage| passage
        .metadata
        .as_ref()
        .is_some_and(|metadata| metadata.tail_balanced)));
    for (left, right) in built
        .semantic
        .passages
        .iter()
        .zip(&cached.semantic.passages)
    {
        assert_eq!(left.text, right.text);
        assert_eq!(left.metadata, right.metadata);
    }
    for (left, right) in built.bm25.passages.iter().zip(&cached.bm25.passages) {
        assert_eq!(left.text, right.text);
        assert_eq!(left.document_id, right.document_id);
        assert_eq!(left.passage_id, right.passage_id);
    }
    for query in [
        "How do I verify a real restore?",
        "PMP-101",
        "VLV-310",
        "How do I isolate Valve A?",
    ] {
        let first = hybrid::search(
            &built.semantic,
            &built.bm25,
            &built.hybrid,
            &built.model,
            query,
            5,
        )?;
        let second = hybrid::search(
            &cached.semantic,
            &cached.bm25,
            &cached.hybrid,
            &cached.model,
            query,
            5,
        )?;
        assert_eq!(first.identifier, second.identifier);
        assert_eq!(first.results.len(), second.results.len());
        for (left, right) in first.results.iter().zip(&second.results) {
            assert_eq!(left.rank, right.rank);
            assert_eq!(left.passage_id, right.passage_id);
            assert_eq!(left.score.to_bits(), right.score.to_bits());
            assert_eq!(left.identifier_match, right.identifier_match);
        }
    }
    Ok(())
}

#[test]
fn changed_tail_and_context_settings_reject_the_baseline_cache() -> Result<()> {
    let workspace = TempWorkspace::new("compatibility");
    let loaded = workspace.load()?;
    let base = base_config();
    let base_id = IndexCompatibility::directory_configured(&loaded, &base).index_id();
    let built = initialize_directory_configured(
        &loaded,
        base,
        &workspace.settings(DirectoryIndexMode::Auto),
    )?;
    assert_eq!(built.lifecycle.index_id.as_deref(), Some(base_id.as_str()));
    let cached = initialize_directory_configured(
        &loaded,
        base,
        &workspace.settings(DirectoryIndexMode::CacheOnly),
    )?;
    assert_eq!(cached.lifecycle.compatibility.to_string(), "compatible");

    for (variant, expected_difference) in [
        (tail_config(), "tail balancing configuration"),
        (
            DirectoryPassageConfig {
                tail_balancing: TailBalancingConfig {
                    enabled: true,
                    minimum_tail_tokens: 16,
                },
                ..base_config()
            },
            "tail balancing configuration",
        ),
        (
            semantic_config(ContextPolicy::HeadingHierarchy, 48),
            "context enrichment configuration",
        ),
        (
            DirectoryPassageConfig {
                context_enrichment: ContextEnrichmentConfig {
                    semantic: ChannelContextConfig::default(),
                    bm25: ChannelContextConfig {
                        policy: ContextPolicy::HeadingHierarchy,
                        max_tokens: 48,
                    },
                },
                ..base_config()
            },
            "context enrichment configuration",
        ),
        (
            semantic_config(ContextPolicy::HeadingHierarchy, 32),
            "context enrichment configuration",
        ),
        (combined_config(true), "context enrichment configuration"),
    ] {
        let variant_id = IndexCompatibility::directory_configured(&loaded, &variant).index_id();
        assert_ne!(base_id, variant_id);
        let error = match initialize_directory_configured(
            &loaded,
            variant,
            &workspace.settings(DirectoryIndexMode::CacheOnly),
        ) {
            Ok(_) => panic!("changed settings must not reuse the baseline cache"),
            Err(error) => error.to_string(),
        };
        assert!(error.contains("no compatible persisted"), "{error}");
        assert!(error.contains(expected_difference), "{error}");
        let matches = find_near_matches(
            &workspace.settings(DirectoryIndexMode::Auto),
            &IndexCompatibility::directory_configured(&loaded, &variant),
        );
        assert!(matches.iter().any(|candidate| {
            candidate.index_id == base_id
                && candidate
                    .differences
                    .iter()
                    .any(|difference| difference == expected_difference)
        }));
    }
    Ok(())
}
