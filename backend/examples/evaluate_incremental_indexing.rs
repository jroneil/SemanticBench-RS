//! Phase 14 controlled incremental-indexing benchmark.
//!
//! Build the server/example artifacts, then run:
//!   cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
//!     --example evaluate_incremental_indexing -- --output /tmp/phase14.json
//!
//! The harness measures library operations: source preparation, model loading,
//! incremental planning, passage generation, embedding reuse/generation,
//! complete BM25 reconstruction, candidate validation, serialization and
//! publication. It does not claim process-startup timings; those are recorded
//! separately by the Phase 12 process harness.

use semanticbench::{
    chunking::{
        ChunkingStrategy, DirectoryChunkConfig, DirectoryPassageConfig, TailBalancingConfig,
    },
    context::{ChannelContextConfig, ContextEnrichmentConfig, ContextPolicy},
    directory_index::{
        initialize_directory_configured, load_cache_entry, plan_incremental_update,
        DirectoryIndexMode, DirectoryIndexSettings, IndexCompatibility,
    },
    hybrid,
    incremental::IndexOperationMode,
    search::Hit,
    source::{load_directory, DirectoryLoad},
    Result,
};
use serde_json::{json, Value};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    thread,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const DATASET_20: &str = "incremental-indexing-v1";
const DATASET_100: &str = "incremental-indexing-generated-v1";
const CHUNKING: DirectoryChunkConfig = DirectoryChunkConfig {
    strategy: ChunkingStrategy::Heading,
    max_tokens: 128,
    overlap: 0,
};
const QUERIES_20: [&str; 8] = [
    "How do I reverse a posted receipt?",
    "stock count variance approval",
    "inspection failure CAPA-301",
    "calibration reference weight",
    "rejected supplier material SPEC-482",
    "LOT-204 recall scope",
    "thermal sensor drift TC-515",
    "barcode failure LBL-108",
];
const QUERIES_100: [&str; 6] = [
    "generated procedure 000",
    "GEN-000",
    "generated procedure 049",
    "GEN-099",
    "lot review process",
    "record the inspection result",
];

#[derive(Clone)]
enum Mutation {
    Add { path: String, content: String },
    Modify { path: String, content: String },
    Delete { path: String },
    Rename { from: String, to: String },
    ModifyGenerated { count: usize },
}

struct Base {
    label: &'static str,
    docs: PathBuf,
    cache: PathBuf,
    config: DirectoryPassageConfig,
    dataset_id: String,
    fingerprint: String,
    index_id: String,
    passages: usize,
}

struct Scenario {
    id: &'static str,
    description: &'static str,
    base: &'static str,
    config_label: &'static str,
    mutations: Vec<Mutation>,
    expected: Value,
    corrupt: bool,
    repetitions: usize,
    queries: &'static [&'static str],
}

fn main() -> Result<()> {
    let mut output: Option<PathBuf> = None;
    let mut args = env::args().skip(1);
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--output" => output = Some(PathBuf::from(args.next().ok_or("--output needs a path")?)),
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repository root")
        .to_owned();
    let dataset_root = repo_root.join("datasets/incremental-indexing");
    let root = env::temp_dir().join(format!(
        "semanticbench-phase14-benchmark-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root)?;

    let baseline = DirectoryPassageConfig {
        chunking: CHUNKING,
        ..DirectoryPassageConfig::default()
    };
    let context = DirectoryPassageConfig {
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
    let base_20 = build_base(
        &root,
        "baseline-20",
        "baseline-20",
        &dataset_root.join("source"),
        DATASET_20,
        baseline,
        false,
    )?;
    let base_20_context = build_base(
        &root,
        "context-20",
        "context-20",
        &dataset_root.join("source"),
        DATASET_20,
        context,
        false,
    )?;
    let generated_100 = root.join("generated-100-source");
    generate_100(&generated_100)?;
    let base_100 = build_base(
        &root,
        "baseline-100",
        "baseline-100",
        &generated_100,
        DATASET_100,
        baseline,
        false,
    )?;
    let bases = [base_20, base_20_context, base_100];

    let mutations = read_json(&dataset_root.join("mutations.json"))?;
    let scenarios = build_scenarios(&mutations);
    let mut results = Vec::new();
    for scenario in &scenarios {
        let base = bases
            .iter()
            .find(|base| base.label == scenario.base)
            .ok_or("scenario base is missing")?;
        let mut runs = Vec::new();
        for repetition in 0..scenario.repetitions {
            runs.push(run_scenario(
                base,
                scenario,
                &root,
                &dataset_root,
                repetition,
            )?);
        }
        results.push(if runs.len() == 1 {
            runs.remove(0)
        } else {
            combine_repetitions(scenario, &runs)
        });
    }

    let crossover = crossover(&results);
    let (git_revision, git_dirty) = git_state(&repo_root);
    let report = json!({
        "tool": "evaluate_incremental_indexing",
        "generated_at_unix_ms": unix_ms(),
        "tested_git_revision": git_revision,
        "git_worktree_dirty": git_dirty,
        "package_version": env!("CARGO_PKG_VERSION"),
        "environment": environment(&repo_root),
        "model": {
            "id": semanticbench::MODEL,
            "revision": semanticbench::REVISION,
            "dimensions": 384,
            "pooling": "mean",
            "normalization": "l2",
            "total_tokens": 256
        },
        "dataset": {
            "base_20": {
                "id": DATASET_20,
                "source_fingerprint": bases[0].fingerprint,
                "index_id": bases[0].index_id,
                "documents": 20,
                "passages": bases[0].passages,
                "expected_catalog": read_json(&dataset_root.join("expected-catalog.json"))?
            },
            "generated_100": {
                "id": DATASET_100,
                "source_fingerprint": bases[2].fingerprint,
                "index_id": bases[2].index_id,
                "documents": 100,
                "passages": bases[2].passages,
                "generator": "datasets/incremental-indexing/generate_100.py"
            },
            "queries": {
                "base_20": read_json(&dataset_root.join("queries.json"))?,
                "generated_100": QUERIES_100
            }
        },
        "configuration": {
            "baseline": {
                "chunking": "heading/128/0",
                "tail_balancing": "disabled",
                "context": "none"
            },
            "phase13_context": {
                "chunking": "heading/128/0",
                "tail_balancing": "enabled/minimum 32",
                "semantic_context": "title-and-heading-hierarchy/48",
                "bm25_context": "heading-hierarchy/48"
            },
            "matrix": "S0-S13 use the baseline except S12 (incompatible context change) and C1 (S2 under Phase 13 context); S6-S11 use the generated 100-document baseline collection."
        },
        "scenarios": results,
        "configuration_matrix": results
            .iter()
            .filter(|result| result["configuration"].as_str() == Some("phase13-context"))
            .cloned()
            .collect::<Vec<_>>(),
        "crossover": crossover,
        "process_level": {
            "measured": false,
            "note": "This harness measures in-process library operations. Process startup was measured separately by the Phase 12 persistence harness; the Phase 14 prompt's process-startup separation is not claimed here. The same source root and model are used for complete and incremental runs."
        },
        "notes": [
            "S0 and S2 use three repeated library runs; all other scenarios use one run. The artifact records the samples and medians.",
            "The operating-system page cache was not dropped; cold and warm filesystem effects are not controlled.",
            "Complete rebuilds use an empty cache; incremental runs use a copy of the base schema-3 cache and the current source.",
            "The application default synthetic demonstration and directory retrieval algorithms are unchanged.",
            "Historical benchmark artifacts were not overwritten."
        ]
    });
    let text = serde_json::to_string_pretty(&report)?;
    if let Some(path) = output {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, text)?;
    } else {
        println!("{text}");
    }
    let _ = fs::remove_dir_all(&root);
    Ok(())
}

fn build_base(
    root: &Path,
    label: &'static str,
    cache_name: &str,
    source: &Path,
    dataset_id: &str,
    config: DirectoryPassageConfig,
    generated: bool,
) -> Result<Base> {
    let docs = root.join(format!("{label}-source"));
    if generated {
        generate_100(&docs)?;
    } else {
        copy_directory(source, &docs)?;
    }
    let cache = root.join(format!("{cache_name}-cache"));
    let loaded = load_directory(&docs, Some(dataset_id), &[])?;
    let initialization = initialize_directory_configured(
        &loaded,
        config,
        &DirectoryIndexSettings {
            directory: cache.clone(),
            mode: DirectoryIndexMode::Auto,
        },
    )?;
    let index_id = initialization
        .lifecycle
        .index_id
        .clone()
        .ok_or("base index has no identity")?;
    Ok(Base {
        label,
        docs,
        cache,
        config,
        dataset_id: dataset_id.to_owned(),
        fingerprint: loaded.fingerprint,
        index_id,
        passages: initialization.semantic.passages.len(),
    })
}

fn generate_100(root: &Path) -> Result<()> {
    fs::create_dir_all(root.join("generated"))?;
    for index in 0..100 {
        let path = root.join("generated").join(format!("doc-{index:03}.md"));
        fs::write(
            path,
            format!(
                "# Generated Procedure {index:03}\n\n## Procedure\n\nThis generated manufacturing procedure {index:03} uses identifier GEN-{index:03} and the shared lot review process. Record the inspection result, the approved disposition and the container location.\n"
            ),
        )?;
    }
    Ok(())
}

fn build_scenarios(mutations: &Value) -> Vec<Scenario> {
    let expected = |id: &str| -> Value {
        mutations["scenarios"]
            .as_array()
            .and_then(|items| items.iter().find(|item| item["id"] == id))
            .and_then(|item| item.get("expected_classification"))
            .cloned()
            .unwrap_or(Value::Null)
    };
    let expected_percentage = |id: &str| -> Value {
        mutations["percentage_scenarios"]
            .as_array()
            .and_then(|items| items.iter().find(|item| item["id"] == id))
            .cloned()
            .unwrap_or(Value::Null)
    };
    let s2 = Mutation::Modify {
        path: "operations/receiving.md".into(),
        content: format!(
            "{}\n\n## Incremental revision\n\nThis paragraph was appended for the S2 modification. Use RCV-204 when checking the receipt.\n",
            fs::read_to_string(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../datasets/incremental-indexing/source/operations/receiving.md")
            )
            .unwrap_or_default()
        ),
    };
    let added = Mutation::Add {
        path: "operations/incremental-added.md".into(),
        content: "# Incremental Added Procedure\n\n## Added section\n\nThis document was added for the incremental fixture and uses identifier NEW-1401.\n".into(),
    };
    let delete = Mutation::Delete {
        path: "quality/calibration-copy.md".into(),
    };
    let rename = Mutation::Rename {
        from: "maintenance/pump-inspection.md".into(),
        to: "maintenance/pump-inspection-procedure.md".into(),
    };
    let mut scenarios = vec![
        Scenario {
            id: "S0",
            description: "No source changes",
            base: "baseline-20",
            config_label: "baseline",
            mutations: vec![],
            expected: expected("S0"),
            corrupt: false,
            repetitions: 3,
            queries: &QUERIES_20,
        },
        Scenario {
            id: "S1",
            description: "One document added",
            base: "baseline-20",
            config_label: "baseline",
            mutations: vec![added.clone()],
            expected: expected("S1"),
            corrupt: false,
            repetitions: 1,
            queries: &QUERIES_20,
        },
        Scenario {
            id: "S2",
            description: "One document modified",
            base: "baseline-20",
            config_label: "baseline",
            mutations: vec![s2.clone()],
            expected: expected("S2"),
            corrupt: false,
            repetitions: 3,
            queries: &QUERIES_20,
        },
        Scenario {
            id: "S3",
            description: "One document deleted",
            base: "baseline-20",
            config_label: "baseline",
            mutations: vec![delete.clone()],
            expected: expected("S3"),
            corrupt: false,
            repetitions: 1,
            queries: &QUERIES_20,
        },
        Scenario {
            id: "S4",
            description: "One document renamed",
            base: "baseline-20",
            config_label: "baseline",
            mutations: vec![rename.clone()],
            expected: expected("S4"),
            corrupt: false,
            repetitions: 1,
            queries: &QUERIES_20,
        },
        Scenario {
            id: "S5",
            description: "Mixed additions, modification, deletion and rename",
            base: "baseline-20",
            config_label: "baseline",
            mutations: vec![s2.clone(), added.clone(), delete.clone(), rename.clone()],
            expected: expected("S5"),
            corrupt: false,
            repetitions: 1,
            queries: &QUERIES_20,
        },
    ];
    for (index, id) in ["S6", "S7", "S8", "S9", "S10", "S11"].iter().enumerate() {
        let count = [1usize, 5, 10, 25, 50, 100][index];
        scenarios.push(Scenario {
            id,
            description: match *id {
                "S6" => "Approximately 1% modified",
                "S7" => "Approximately 5% modified",
                "S8" => "Approximately 10% modified",
                "S9" => "Approximately 25% modified",
                "S10" => "Approximately 50% modified",
                _ => "All documents modified",
            },
            base: "baseline-100",
            config_label: "baseline",
            mutations: vec![Mutation::ModifyGenerated { count }],
            expected: expected_percentage(id),
            corrupt: false,
            repetitions: 1,
            queries: &QUERIES_100,
        });
    }
    scenarios.push(Scenario {
        id: "S12",
        description: "Incompatible processing configuration",
        base: "baseline-20",
        config_label: "phase13-context",
        mutations: vec![s2.clone()],
        expected: json!({"fallback": "complete rebuild", "embedding_reuse": 0}),
        corrupt: false,
        repetitions: 1,
        queries: &QUERIES_20,
    });
    scenarios.push(Scenario {
        id: "S13",
        description: "Corrupt previous schema-3 index",
        base: "baseline-20",
        config_label: "baseline",
        mutations: vec![s2.clone()],
        expected: json!({"fallback": "complete rebuild", "embedding_reuse": 0}),
        corrupt: true,
        repetitions: 1,
        queries: &QUERIES_20,
    });
    scenarios.push(Scenario {
        id: "C1",
        description: "S2 under the Phase 13 contextual/tail configuration",
        base: "context-20",
        config_label: "phase13-context",
        mutations: vec![s2],
        expected: expected("S2"),
        corrupt: false,
        repetitions: 1,
        queries: &QUERIES_20,
    });
    scenarios
}

fn run_scenario(
    base: &Base,
    scenario: &Scenario,
    root: &Path,
    dataset_root: &Path,
    repetition: usize,
) -> Result<Value> {
    let scenario_root = root.join(format!("scenario-{}-{repetition}", scenario.id));
    let docs = scenario_root.join("source");
    copy_directory(&base.docs, &docs)?;
    apply_mutations(&docs, &scenario.mutations)?;
    let loaded = load_directory(&docs, Some(&base.dataset_id), &[])?;
    let cache = scenario_root.join("cache");
    copy_directory(&base.cache, &cache)?;
    if scenario.corrupt {
        corrupt_embeddings(&cache, &base.index_id)?;
    }
    let full_cache = scenario_root.join("full-cache");
    fs::create_dir_all(&full_cache)?;
    let config = if scenario.config_label == "phase13-context" {
        phase13_context()
    } else {
        base.config
    };
    let expected_current = IndexCompatibility::directory_configured(&loaded, &config);
    let previous = load_cache_entry(&base.cache.join(&base.index_id), None, None)?;
    let plan = plan_incremental_update(&loaded.corpus, &previous, &expected_current)?;
    let (incremental, incremental_report) = measure(
        &loaded,
        config,
        &cache,
        DirectoryIndexMode::Incremental,
        scenario.id,
    )?;
    let (complete, complete_report) = measure(
        &loaded,
        config,
        &full_cache,
        DirectoryIndexMode::Auto,
        &format!("{}-full", scenario.id),
    )?;
    let correctness = compare(&incremental, &complete, scenario.queries);
    let operation_mode = if incremental.lifecycle.initialization_mode
        == semanticbench::directory_index::IndexInitializationMode::Loaded
    {
        "loaded".to_owned()
    } else {
        match incremental
            .last_operation
            .as_ref()
            .map(|operation| operation.mode)
        {
            Some(IndexOperationMode::Incremental) => "incremental".to_owned(),
            _ => "full".to_owned(),
        }
    };
    let operation = incremental.last_operation.as_ref();
    let (passages, embeddings) = if operation_mode == "loaded" {
        (
            json!({"total": incremental.semantic.passages.len(), "reused": incremental.semantic.passages.len(), "generated": 0, "removed": 0}),
            json!({"total": incremental.semantic.passages.len(), "reused": incremental.semantic.passages.len(), "generated": 0, "removed": 0, "reuse_percentage": 100.0}),
        )
    } else {
        let passages = operation
            .and_then(|operation| operation.document_changes.as_ref())
            .map(|_| ())
            .and_then(|_| operation.map(|operation| operation.passages.clone()))
            .unwrap_or(semanticbench::incremental::OperationPassageCounts {
                total: incremental.semantic.passages.len(),
                reused: 0,
                generated: incremental.semantic.passages.len(),
                removed: 0,
            });
        let embeddings = operation
            .map(|operation| operation.embeddings.clone())
            .unwrap_or(semanticbench::incremental::OperationEmbeddingCounts {
                total: incremental.semantic.passages.len(),
                reused: 0,
                generated: incremental.semantic.passages.len(),
                removed: 0,
                reuse_percentage: 0.0,
            });
        (json!(passages), json!(embeddings))
    };
    let full_total = complete_report["total_ms"].as_f64().unwrap_or(0.0);
    let incremental_total = incremental_report["total_ms"].as_f64().unwrap_or(0.0);
    let speedup = if incremental_total > 0.0 {
        full_total / incremental_total
    } else {
        0.0
    };
    let changed = plan.document_changes.added
        + plan.document_changes.modified
        + plan.document_changes.deleted
        + plan.document_changes.renamed;
    let previous_documents = plan.document_changes.previous_documents;
    let change_percentage = if previous_documents == 0 {
        0.0
    } else {
        changed as f64 / previous_documents as f64 * 100.0
    };
    let queries = read_json(&dataset_root.join("queries.json"))?;
    let queries = if base.dataset_id == DATASET_20 {
        queries["queries"].clone()
    } else {
        json!(QUERIES_100)
    };
    Ok(json!({
        "id": scenario.id,
        "description": scenario.description,
        "repetitions": 1,
        "dataset": base.dataset_id,
        "configuration": scenario.config_label,
        "mutations": mutations_json(&scenario.mutations),
        "expected": scenario.expected,
        "actual": plan.document_changes,
        "document_changes": plan.document_changes,
        "previous_documents": previous_documents,
        "current_documents": loaded.corpus.documents.len(),
        "changed_documents": changed,
        "actual_change_percentage": change_percentage,
        "queries": queries,
        "plan": {
            "previous_index_id": plan.previous_index_id,
            "previous_source_fingerprint": plan.previous_source_fingerprint,
            "current_source_fingerprint": plan.current_source_fingerprint,
            "fallback_reason": plan.fallback_reason,
            "source_unchanged": plan.source_unchanged,
            "compatible": plan.compatible,
            "reusable_embeddings": plan.reusable_embeddings,
            "previous_embeddings": plan.previous_embeddings,
            "embeddings_to_remove": plan.embeddings_to_remove,
            "reusable_passages": plan.reusable_passages,
            "document_catalog_version": plan.document_catalog_version
        },
        "operation_mode": operation_mode,
        "operation": operation,
        "fallback": operation.and_then(|operation| operation.fallback_reason.clone()),
        "passages": passages,
        "embeddings": embeddings,
        "incremental": incremental_report,
        "complete_rebuild": complete_report,
        "speedup": speedup,
        "absolute_time_saved_ms": full_total - incremental_total,
        "relative_time_reduction_percent": if full_total > 0.0 { (full_total - incremental_total) / full_total * 100.0 } else { 0.0 },
        "correctness": correctness,
        "index_id_equal": incremental.lifecycle.index_id == complete.lifecycle.index_id,
        "cache_bytes": directory_bytes(&cache)?,
        "full_cache_bytes": directory_bytes(&full_cache)?,
        "base_cache_bytes": directory_bytes(&base.cache)?,
        "notes": [
            "Complete rebuild uses an empty cache; incremental uses a copy of the base schema-3 cache.",
            "The source is read and fingerprinted by both paths; both paths revalidate the live source before publication.",
            "The operating-system page cache was not controlled."
        ]
    }))
}

fn combine_repetitions(scenario: &Scenario, runs: &[Value]) -> Value {
    let mut result = runs[0].clone();
    let complete: Vec<f64> = runs
        .iter()
        .filter_map(|run| run["complete_rebuild"]["total_ms"].as_f64())
        .collect();
    let incremental: Vec<f64> = runs
        .iter()
        .filter_map(|run| run["incremental"]["total_ms"].as_f64())
        .collect();
    let complete_median = median(&complete);
    let incremental_median = median(&incremental);
    let speedup = if incremental_median > 0.0 {
        complete_median / incremental_median
    } else {
        0.0
    };
    result["repetitions"] = json!(scenario.repetitions);
    result["samples"] = json!({
        "complete_total_ms": complete,
        "incremental_total_ms": incremental
    });
    result["median_complete_total_ms"] = json!(complete_median);
    result["median_incremental_total_ms"] = json!(incremental_median);
    result["complete_rebuild"]["total_ms"] = json!(complete_median);
    result["incremental"]["total_ms"] = json!(incremental_median);
    result["speedup"] = json!(speedup);
    result["absolute_time_saved_ms"] = json!(complete_median - incremental_median);
    result["relative_time_reduction_percent"] = json!(if complete_median > 0.0 {
        (complete_median - incremental_median) / complete_median * 100.0
    } else {
        0.0
    });
    result
}

fn median(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let middle = sorted.len() / 2;
    if sorted.len().is_multiple_of(2) {
        (sorted[middle - 1] + sorted[middle]) / 2.0
    } else {
        sorted[middle]
    }
}

fn measure(
    loaded: &DirectoryLoad,
    config: DirectoryPassageConfig,
    cache: &Path,
    mode: DirectoryIndexMode,
    label: &str,
) -> Result<(
    semanticbench::directory_index::DirectoryInitialization,
    Value,
)> {
    let start = Instant::now();
    let initialization = initialize_directory_configured(
        loaded,
        config,
        &DirectoryIndexSettings {
            directory: cache.to_path_buf(),
            mode,
        },
    )?;
    let total_ms = start.elapsed().as_secs_f64() * 1000.0;
    let storage = index_storage(cache, initialization.lifecycle.index_id.as_deref())?;
    let report = json!({
        "label": label,
        "initialization_mode": initialization.lifecycle.initialization_mode,
        "compatibility": initialization.lifecycle.compatibility,
        "validation": initialization.lifecycle.validation,
        "schema_version": initialization.lifecycle.schema_version,
        "index_id": initialization.lifecycle.index_id,
        "build_timestamp_unix_ms": initialization.lifecycle.build_timestamp_unix_ms,
        "initialization_ms": initialization.lifecycle.initialization_ms,
        "disk_footprint_bytes": initialization.lifecycle.disk_footprint_bytes,
        "document_count": loaded.corpus.documents.len(),
        "passage_count": initialization.semantic.passages.len(),
        "source_fingerprint": loaded.fingerprint,
        "source_load": loaded.timings,
        "timings": initialization.timings,
        "total_ms": loaded.timings.total_ms + initialization.timings.total_ms,
        "measured_library_ms": total_ms,
        "operation": initialization.last_operation,
        "storage": storage,
        "diagnostics": initialization.diagnostics,
    });
    Ok((initialization, report))
}

fn compare(
    left: &semanticbench::directory_index::DirectoryInitialization,
    right: &semanticbench::directory_index::DirectoryInitialization,
    queries: &[&str],
) -> Value {
    let mut passages_equal = left.semantic.passages.len() == right.semantic.passages.len();
    let mut text_equal = passages_equal;
    let mut metadata_equal = passages_equal;
    let mut embedding_dimensions_equal = passages_equal;
    let mut max_embedding_difference = 0.0f32;
    if left.semantic.passages.len() == right.semantic.passages.len() {
        for (left, right) in left.semantic.passages.iter().zip(&right.semantic.passages) {
            passages_equal &= left.document_id == right.document_id
                && left.passage_id == right.passage_id
                && left.ordinal == right.ordinal
                && left.title == right.title;
            text_equal &= left.text == right.text;
            metadata_equal &= left.metadata == right.metadata;
            embedding_dimensions_equal &= left.embedding.len() == right.embedding.len();
            if left.embedding.len() == right.embedding.len() {
                for (a, b) in left.embedding.iter().zip(&right.embedding) {
                    max_embedding_difference = max_embedding_difference.max((a - b).abs());
                }
            }
        }
    }
    let bm25_passages_equal = left.bm25.passages.len() == right.bm25.passages.len()
        && left
            .bm25
            .passages
            .iter()
            .zip(&right.bm25.passages)
            .all(|(a, b)| {
                a.document_id == b.document_id && a.passage_id == b.passage_id && a.text == b.text
            });
    let mut semantic_equal = true;
    let mut bm25_equal = true;
    let mut hybrid_equal = true;
    let mut identifier_equal = true;
    let mut query_cases = Vec::new();
    for query in queries {
        let left_semantic = left.semantic.search(&left.model, query, 5);
        let right_semantic = right.semantic.search(&right.model, query, 5);
        let semantic_ok = match (left_semantic, right_semantic) {
            (Ok(left_hits), Ok(right_hits)) => compare_semantic_hits(&left_hits, &right_hits),
            _ => false,
        };
        let left_bm25 = left.bm25.search(query, 5);
        let right_bm25 = right.bm25.search(query, 5);
        let bm25_ok = match (left_bm25, right_bm25) {
            (Ok(left_hits), Ok(right_hits)) => compare_bm25_hits(&left_hits, &right_hits),
            _ => false,
        };
        let left_hybrid = hybrid::search(
            &left.semantic,
            &left.bm25,
            &left.hybrid,
            &left.model,
            query,
            5,
        );
        let right_hybrid = hybrid::search(
            &right.semantic,
            &right.bm25,
            &right.hybrid,
            &right.model,
            query,
            5,
        );
        let (hybrid_ok, identifier_ok, hybrid_timings) = match (left_hybrid, right_hybrid) {
            (Ok(left_outcome), Ok(right_outcome)) => {
                let identifier_ok = left_outcome.identifier.mode == right_outcome.identifier.mode
                    && left_outcome.identifier.identifiers == right_outcome.identifier.identifiers
                    && left_outcome.identifier.found == right_outcome.identifier.found
                    && left_outcome.identifier.message == right_outcome.identifier.message;
                let hybrid_ok = left_outcome.results.len() == right_outcome.results.len()
                    && left_outcome
                        .results
                        .iter()
                        .zip(&right_outcome.results)
                        .all(|(a, b)| {
                            a.rank == b.rank
                                && a.document_id == b.document_id
                                && a.passage_id == b.passage_id
                                && (a.score - b.score).abs() <= 1e-9
                                && a.identifier_match == b.identifier_match
                                && a.semantic_rank == b.semantic_rank
                                && a.bm25_rank == b.bm25_rank
                        });
                (hybrid_ok, identifier_ok, Some(left_outcome.timings))
            }
            _ => (false, false, None),
        };
        semantic_equal &= semantic_ok;
        bm25_equal &= bm25_ok;
        hybrid_equal &= hybrid_ok;
        identifier_equal &= identifier_ok;
        query_cases.push(json!({
            "query": query,
            "semantic_equal": semantic_ok,
            "bm25_equal": bm25_ok,
            "hybrid_equal": hybrid_ok,
            "identifier_equal": identifier_ok,
            "hybrid_timings": hybrid_timings
        }));
    }
    let all_equal = passages_equal
        && text_equal
        && metadata_equal
        && embedding_dimensions_equal
        && max_embedding_difference <= 1e-5
        && bm25_passages_equal
        && semantic_equal
        && bm25_equal
        && hybrid_equal
        && identifier_equal;
    json!({
        "index_id_equal": left.lifecycle.index_id == right.lifecycle.index_id,
        "document_count_equal": left.semantic.document_count == right.semantic.document_count,
        "passage_membership_equal": passages_equal,
        "passage_text_equal": text_equal,
        "provenance_metadata_equal": metadata_equal,
        "embedding_dimensions_equal": embedding_dimensions_equal,
        "embedding_max_abs_difference": max_embedding_difference,
        "embedding_tolerance": 1e-5,
        "bm25_passage_membership_equal": bm25_passages_equal,
        "semantic_ranking_equal": semantic_equal,
        "bm25_ranking_equal": bm25_equal,
        "hybrid_ranking_equal": hybrid_equal,
        "identifier_equal": identifier_equal,
        "semantic_score_tolerance": 1e-6,
        "bm25_score_tolerance": 1e-9,
        "hybrid_score_tolerance": 1e-9,
        "queries_checked": queries.len(),
        "query_cases": query_cases,
        "all_equal": all_equal
    })
}

fn compare_semantic_hits(left: &[Hit<'_>], right: &[Hit<'_>]) -> bool {
    left.len() == right.len()
        && left.iter().zip(right).all(|(a, b)| {
            a.passage.document_id == b.passage.document_id
                && a.passage.passage_id == b.passage.passage_id
                && a.passage.text == b.passage.text
                && (f64::from(a.score) - f64::from(b.score)).abs() <= 1e-6
        })
}

fn compare_bm25_hits(
    left: &[semanticbench::bm25::Hit<'_>],
    right: &[semanticbench::bm25::Hit<'_>],
) -> bool {
    left.len() == right.len()
        && left.iter().zip(right).all(|(a, b)| {
            a.passage.document_id == b.passage.document_id
                && a.passage.passage_id == b.passage.passage_id
                && a.passage.text == b.passage.text
                && (a.score - b.score).abs() <= 1e-9
        })
}

fn phase13_context() -> DirectoryPassageConfig {
    DirectoryPassageConfig {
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
    }
}

fn apply_mutations(docs: &Path, mutations: &[Mutation]) -> Result<()> {
    for mutation in mutations {
        match mutation {
            Mutation::Add { path, content } => {
                let target = docs.join(path);
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(target, content)?;
            }
            Mutation::Modify { path, content } => fs::write(docs.join(path), content)?,
            Mutation::Delete { path } => {
                let target = docs.join(path);
                if target.exists() {
                    fs::remove_file(target)?;
                }
            }
            Mutation::Rename { from, to } => {
                let target = docs.join(to);
                if let Some(parent) = target.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::rename(docs.join(from), target)?;
            }
            Mutation::ModifyGenerated { count } => {
                for index in 0..*count {
                    let path = docs.join("generated").join(format!("doc-{index:03}.md"));
                    let mut content = fs::read_to_string(&path)?;
                    content.push_str(&format!(
                        "\n\n## Incremental revision\n\nGenerated document {index:03} was modified for the percentage scenario.\n"
                    ));
                    fs::write(path, content)?;
                }
            }
        }
    }
    Ok(())
}

fn mutations_json(mutations: &[Mutation]) -> Value {
    mutations
        .iter()
        .map(|mutation| match mutation {
            Mutation::Add { path, .. } => json!({"op": "add", "path": path}),
            Mutation::Modify { path, .. } => json!({"op": "modify", "path": path}),
            Mutation::Delete { path } => json!({"op": "delete", "path": path}),
            Mutation::Rename { from, to } => json!({"op": "rename", "from": from, "to": to}),
            Mutation::ModifyGenerated { count } => {
                json!({"op": "modify_generated", "count": count})
            }
        })
        .collect()
}

fn index_storage(cache: &Path, index_id: Option<&str>) -> Result<Value> {
    let Some(index_id) = index_id else {
        return Ok(Value::Null);
    };
    let entry = cache.join(index_id);
    let current_bytes = fs::read(entry.join("current.json"))?;
    let pointer: Value = serde_json::from_slice(&current_bytes)?;
    let generation = pointer["generation"].as_str().ok_or("generation missing")?;
    let generation_dir = entry.join(generation);
    let manifest_bytes = fs::read(generation_dir.join("manifest.json"))?;
    let manifest: Value = serde_json::from_slice(&manifest_bytes)?;
    let file = |name: &str| -> u64 { manifest["files"][name]["bytes"].as_u64().unwrap_or(0) };
    let documents = file("documents");
    let passages = file("passages");
    let bm25 = file("bm25");
    let embeddings = file("embeddings");
    let catalog = file("document_catalog");
    let index_bytes = manifest_bytes.len() as u64
        + current_bytes.len() as u64
        + documents
        + passages
        + bm25
        + embeddings
        + catalog;
    Ok(json!({
        "entry": index_id,
        "generation": generation,
        "manifest_bytes": manifest_bytes.len(),
        "current_bytes": current_bytes.len(),
        "document_catalog_bytes": catalog,
        "documents_bytes": documents,
        "passages_bytes": passages,
        "bm25_bytes": bm25,
        "embeddings_bytes": embeddings,
        "index_bytes": index_bytes,
        "document_catalog_bytes_per_document": if manifest["counts"]["documents"].as_u64().unwrap_or(0) > 0 {
            catalog as f64 / manifest["counts"]["documents"].as_u64().unwrap_or(1) as f64
        } else {
            0.0
        }
    }))
}

fn corrupt_embeddings(cache: &Path, index_id: &str) -> Result<()> {
    let entry = cache.join(index_id);
    let pointer: Value = serde_json::from_slice(&fs::read(entry.join("current.json"))?)?;
    let generation = pointer["generation"].as_str().ok_or("generation missing")?;
    fs::write(entry.join(generation).join("embeddings.bin"), b"")?;
    Ok(())
}

fn crossover(results: &[Value]) -> Value {
    let mut first = None;
    for result in results {
        let id = result["id"].as_str().unwrap_or("");
        if !matches!(id, "S6" | "S7" | "S8" | "S9" | "S10" | "S11") {
            continue;
        }
        let full = result["complete_rebuild"]["total_ms"]
            .as_f64()
            .unwrap_or(0.0);
        let incremental = result["incremental"]["total_ms"].as_f64().unwrap_or(0.0);
        if full <= incremental {
            first = Some(json!({
                "scenario": id,
                "changed_fraction": result["actual_change_percentage"],
                "changed_documents": result["changed_documents"],
                "full_total_ms": full,
                "incremental_total_ms": incremental
            }));
            break;
        }
    }
    json!({
        "measured_in_range": first.is_some(),
        "first_complete_rebuild_faster_or_equal": first,
        "note": "No adaptive threshold is implemented. The observed point is specific to this small generated collection, the CPU/model, the cache state and the measured runs."
    })
}

fn copy_directory(source: &Path, target: &Path) -> Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let destination = target.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_directory(&entry.path(), &destination)?;
        } else if entry.file_type()?.is_file() {
            fs::copy(entry.path(), destination)?;
        }
    }
    Ok(())
}

fn directory_bytes(path: &Path) -> Result<u64> {
    if !path.exists() {
        return Ok(0);
    }
    let mut total = 0u64;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let metadata = entry.metadata()?;
        if metadata.is_dir() {
            total += directory_bytes(&entry.path())?;
        } else if metadata.is_file() {
            total += metadata.len();
        }
    }
    Ok(total)
}

fn read_json(path: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn environment(repo_root: &Path) -> Value {
    json!({
        "os": env::consts::OS,
        "architecture": env::consts::ARCH,
        "available_parallelism": thread::available_parallelism().map(|value| value.get()).ok(),
        "cpu_model": cpu_model(),
        "memory_total_kb": memory_total_kb(),
        "rustc_version": command_output("rustc", &["--version"], repo_root),
        "cargo_version": command_output("cargo", &["--version"], repo_root),
        "git_revision": git_state(repo_root).0
    })
}

fn cpu_model() -> Option<String> {
    fs::read_to_string("/proc/cpuinfo")
        .ok()?
        .lines()
        .find_map(|line| {
            line.strip_prefix("model name")
                .and_then(|rest| rest.split_once(':'))
                .map(|(_, value)| value.trim().to_owned())
        })
}

fn memory_total_kb() -> Option<u64> {
    fs::read_to_string("/proc/meminfo")
        .ok()?
        .lines()
        .find_map(|line| {
            line.strip_prefix("MemTotal:")
                .and_then(|rest| rest.split_whitespace().next())
                .and_then(|value| value.parse::<u64>().ok())
        })
}

fn git_state(repo_root: &Path) -> (Option<String>, Option<bool>) {
    let revision = command_output("git", &["rev-parse", "HEAD"], repo_root);
    let dirty = command_output("git", &["status", "--porcelain"], repo_root)
        .map(|output| !output.trim().is_empty());
    (revision, dirty)
}

fn command_output(program: &str, arguments: &[&str], directory: &Path) -> Option<String> {
    Command::new(program)
        .args(arguments)
        .current_dir(directory)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}
