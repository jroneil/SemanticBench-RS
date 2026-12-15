//! Controlled Phase 13 evaluation of tail balancing and contextual enrichment.
//!
//! The harness uses the public Phase 11 and Phase 13 collections, one embedding
//! model, the existing semantic, BM25 and hybrid retrieval code, and isolated
//! persistent indexes. It never requires a private collection.
use semanticbench::{
    bm25,
    chunking::{
        ChunkingStrategy, DirectoryChunkConfig, DirectoryPassageConfig, TailBalancingConfig,
    },
    context::{ChannelContextConfig, ContextEnrichmentConfig, ContextPolicy},
    directory_index::{
        initialize_directory_configured_with_progress, DirectoryIndexMode, DirectoryIndexSettings,
        IndexLifecycle,
    },
    hybrid::{self, HybridIndex, IdentifierInfo},
    progress::StartupProgress,
    search::{Index as SemanticIndex, Passage, PassageMetadata},
    source::{load_directory, DirectoryLoad},
    Embedder, Result, MODEL, REVISION,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Instant, SystemTime, UNIX_EPOCH},
};
use tokenizers::{Tokenizer, TruncationParams};

const TOP_K: usize = 10;
const LATENCY_REPETITIONS: usize = 1;
const METHODS: [&str; 3] = ["semantic", "bm25", "hybrid"];

#[derive(Debug, Deserialize)]
struct QuerySet {
    dataset_id: String,
    description: String,
    labeling: String,
    #[serde(default)]
    procedural_definition: Option<String>,
    queries: Vec<Query>,
}

#[derive(Clone, Debug, Deserialize)]
struct Query {
    id: String,
    text: String,
    category: String,
    relevant_document_ids: Vec<String>,
    relevant_sections: Vec<RelevantSection>,
    identifier_expectation: String,
    identifiers: Vec<String>,
    #[serde(default)]
    procedural: Option<ProceduralAnnotation>,
    #[serde(default)]
    note: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct RelevantSection {
    document_id: String,
    heading_path: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
struct ProceduralAnnotation {
    required_spans: Vec<RequiredSpan>,
    #[serde(default)]
    description: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct RequiredSpan {
    document_id: String,
    start_line: usize,
    end_line: usize,
}

#[derive(Clone)]
struct ExperimentSpec {
    id: &'static str,
    description: &'static str,
    scope: &'static str,
    config: DirectoryPassageConfig,
}

#[derive(Clone, Serialize)]
struct ConfigurationReport {
    id: &'static str,
    description: &'static str,
    scope: &'static str,
    config: DirectoryPassageConfig,
}

struct CollectionSpec {
    id: &'static str,
    label: &'static str,
    relative_root: &'static str,
    historical_artifact: Option<&'static str>,
}

#[derive(Serialize)]
struct CollectionReport {
    id: &'static str,
    label: &'static str,
    root: String,
    docs_root: String,
    query_path: String,
    dataset_id: String,
    description: String,
    labeling: String,
    procedural_definition: Option<String>,
    query_count: usize,
    query_sha256: String,
    source_fingerprint: String,
    source_bytes: usize,
    document_count: usize,
    source_load: Value,
    historical_artifact: Option<String>,
}

#[derive(Serialize, Default)]
struct PassageStatistics {
    document_count: usize,
    passage_count: usize,
    min_tokens: usize,
    max_tokens: usize,
    median_tokens: f64,
    mean_tokens: f64,
    p05_tokens: f64,
    p95_tokens: f64,
    under_8: usize,
    under_16: usize,
    under_32: usize,
    average_passage_tokens: f64,
    average_passage_bytes: f64,
    passage_text_bytes: usize,
    metadata_json_bytes: usize,
    embedding_bytes: usize,
    semantic_index_json_bytes: usize,
    tail_balanced_passages: usize,
    semantic_context_applied: usize,
    bm25_context_applied: usize,
    semantic_truncated_passages: usize,
    semantic_omitted_passages: usize,
    bm25_truncated_passages: usize,
    bm25_omitted_passages: usize,
    semantic_prefix_tokens_total: usize,
    bm25_prefix_tokens_total: usize,
    semantic_prefix_tokens_average: f64,
    bm25_prefix_tokens_average: f64,
    semantic_prefix_tokens_average_applied: f64,
    bm25_prefix_tokens_average_applied: f64,
    total_embedding_input_tokens: usize,
    total_embedding_content_tokens: usize,
    total_bm25_terms: usize,
    bm25_unique_terms: usize,
    bm25_average_length: f64,
    bm25_context_introduced_terms: usize,
    bm25_context_introduced_term_frequency: usize,
    bm25_heading_terms: Vec<HeadingTermAudit>,
}

#[derive(Serialize)]
struct HeadingTermAudit {
    term: String,
    heading_passages: usize,
    source_passages: usize,
    bm25_passages: usize,
    bm25_document_frequency: usize,
    bm25_total_frequency: usize,
}

#[derive(Clone, Serialize, Default)]
struct Latency {
    median_ms: f64,
    p95_ms: f64,
    min_ms: f64,
    max_ms: f64,
    samples: usize,
}

#[derive(Clone, Copy, Debug, Serialize, Default, PartialEq)]
struct RelevanceMetrics {
    recall_at_1: f64,
    recall_at_3: f64,
    recall_at_5: f64,
    mrr_at_10: f64,
}

#[derive(Serialize, Clone)]
struct RankedResult {
    rank: usize,
    document_id: String,
    passage_id: String,
    title: String,
    relative_path: Option<String>,
    section_heading: Option<String>,
    heading_path: Vec<String>,
    score: f64,
    relevant_document: bool,
    relevant_section: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    identifier_match: Option<bool>,
    line_start: usize,
    line_end: usize,
    token_count: usize,
    tail_balanced: bool,
    semantic_context_prefix_tokens: usize,
    bm25_context_prefix_tokens: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    procedural_complete: Option<bool>,
}

#[derive(Serialize, Clone, Copy)]
struct ProceduralResult {
    first_complete_rank: Option<usize>,
    complete_top1: bool,
    complete_top5: bool,
    complete_any: bool,
}

#[derive(Serialize)]
struct QueryMethodResult {
    returned_count: usize,
    results: Vec<RankedResult>,
    document: Option<RelevanceMetrics>,
    passage: Option<RelevanceMetrics>,
    duplicate_documents_top5: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    identifier: Option<IdentifierInfo>,
    procedural: Option<ProceduralResult>,
    unique_relevant_documents_top5: usize,
    latency_ms: f64,
}

#[derive(Serialize)]
struct QueryEvaluation {
    id: String,
    text: String,
    category: String,
    answerable_document: bool,
    answerable_passage: bool,
    identifier_expectation: String,
    identifiers: Vec<String>,
    semantic: QueryMethodResult,
    bm25: QueryMethodResult,
    hybrid: QueryMethodResult,
    procedural: Option<ProceduralAnnotation>,
}

#[derive(Serialize, Default)]
struct DuplicateSummary {
    total_duplicate_occurrences: usize,
    queries_with_duplicates: usize,
    queries_with_results: usize,
    mean_per_query: f64,
    mean_per_query_with_results: f64,
}

#[derive(Serialize, Default)]
struct IdentifierSummary {
    evaluated_queries: usize,
    present_queries: usize,
    absent_queries: usize,
    heading_only_queries: usize,
    none_queries: usize,
    correct_queries: usize,
    accuracy: Option<f64>,
    false_positives: usize,
    false_negatives: usize,
    absent_identifier_extraction_failures: usize,
    heading_only_extraction_failures: usize,
    heading_only_correct: usize,
    unexpected_identifier_detections: usize,
    hybrid_identifier_mismatch_results: usize,
    hybrid_identifier_results_outside_labeled_sections: usize,
}

#[derive(Serialize, Default)]
struct ProceduralAggregate {
    queries: usize,
    complete_top1: usize,
    complete_top5: usize,
    complete_any: usize,
    rate_top1: f64,
    rate_top5: f64,
    procedural_mrr: f64,
}

#[derive(Serialize)]
struct MethodAggregate {
    queries: usize,
    answerable_document_queries: usize,
    answerable_passage_queries: usize,
    document: Option<RelevanceMetrics>,
    passage: Option<RelevanceMetrics>,
    duplicate_documents_top5: DuplicateSummary,
    identifier: Option<IdentifierSummary>,
    procedural: Option<ProceduralAggregate>,
    mean_unique_relevant_documents_top5: f64,
}

#[derive(Serialize)]
struct MetricsReport {
    overall: BTreeMap<String, MethodAggregate>,
    by_category: BTreeMap<String, BTreeMap<String, MethodAggregate>>,
}

#[derive(Serialize, Default)]
struct IdentifierMethodAudit {
    results: usize,
    source_bearing_results: usize,
    context_only_results: usize,
    context_only_queries: usize,
    outside_relevant_sections: usize,
}

fn accumulate_identifier_audit(
    target: &mut IdentifierMethodAudit,
    addition: IdentifierMethodAudit,
) {
    target.results += addition.results;
    target.source_bearing_results += addition.source_bearing_results;
    target.context_only_results += addition.context_only_results;
    target.context_only_queries += addition.context_only_queries;
    target.outside_relevant_sections += addition.outside_relevant_sections;
}

#[derive(Serialize, Default)]
struct ContextIdentifierSummary {
    identifier_bearing_queries: usize,
    semantic: IdentifierMethodAudit,
    bm25: IdentifierMethodAudit,
    hybrid: IdentifierMethodAudit,
    first_context_only_example: Option<String>,
}

#[derive(Serialize, Default)]
struct CacheParity {
    index_id_matches: bool,
    passage_counts_match: bool,
    metadata_matches: bool,
    passage_embeddings_match: bool,
    bm25_postings_match: bool,
    first_difference: Option<String>,
}

#[derive(Serialize, Default)]
struct QueryParity {
    queries_checked: usize,
    semantic_matches: bool,
    bm25_matches: bool,
    hybrid_matches: bool,
    identifier_matches: bool,
    first_difference: Option<String>,
}

#[derive(Serialize)]
struct InitializationReport {
    built: IndexLifecycle,
    warm: IndexLifecycle,
    cache_parity: CacheParity,
    query_parity: QueryParity,
}

#[derive(Serialize)]
struct CostReport {
    passage_count: usize,
    document_count: usize,
    persisted_index_bytes: Option<u64>,
    build_timings: Value,
    warm_timings: Value,
    warm_startup_ms: f64,
    warm_cache_load_ms: Option<f64>,
    warm_model_load_ms: f64,
    query_latency_ms: BTreeMap<String, Latency>,
    peak_rss_kb: Option<u64>,
}

#[derive(Serialize)]
struct CaseResult {
    rank: usize,
    score: f64,
    document_id: String,
    passage_id: String,
    relevant_document: bool,
    relevant_section: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    identifier_match: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    procedural_complete: Option<bool>,
    passage_text: String,
    metadata: PassageMetadata,
}

#[derive(Serialize)]
struct CaseStudy {
    query_id: String,
    text: String,
    category: String,
    relevant_sections: Vec<RelevantSection>,
    procedural: Option<ProceduralAnnotation>,
    methods: BTreeMap<String, Vec<CaseResult>>,
}

#[derive(Serialize)]
struct ExperimentResult {
    experiment_id: &'static str,
    description: &'static str,
    scope: &'static str,
    collection_id: &'static str,
    dataset_id: String,
    source_fingerprint: String,
    document_count: usize,
    configuration: ConfigurationReport,
    passage_statistics: PassageStatistics,
    metrics: MetricsReport,
    context_identifier: ContextIdentifierSummary,
    initialization: InitializationReport,
    costs: CostReport,
    queries: Vec<QueryEvaluation>,
    case_studies: Vec<CaseStudy>,
}

#[derive(Serialize)]
struct BaselineReproduction {
    historical_artifact: String,
    historical_configuration: String,
    current_configuration: String,
    matches: bool,
    differences: Vec<String>,
    difference_count: usize,
    compared_fields: Vec<String>,
    source_fingerprint: String,
    passage_count: usize,
}

fn main() -> Result<()> {
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repository root")
        .to_owned();
    let mut output: Option<PathBuf> = None;
    let mut private_acceptance: Option<Value> = None;
    let mut args = env::args().skip(1);
    while let Some(argument) = args.next() {
        if argument == "--output" {
            output = Some(PathBuf::from(args.next().ok_or("--output needs a path")?));
        } else if argument == "--private-acceptance" {
            let path = PathBuf::from(args.next().ok_or("--private-acceptance needs a path")?);
            private_acceptance = Some(serde_json::from_slice(&fs::read(path)?)?);
        } else {
            return Err(format!("unknown argument: {argument}").into());
        }
    }
    let temp_root = env::temp_dir().join(format!(
        "semanticbench-phase13-benchmark-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&temp_root);
    fs::create_dir_all(&temp_root)?;
    let (git_revision, git_dirty) = git_state(&repo_root);
    let collections = [
        CollectionSpec {
            id: "phase11",
            label: "Phase 11 public collection",
            relative_root: "datasets/chunking",
            historical_artifact: Some("benchmarks/chapter-11-chunking.json"),
        },
        CollectionSpec {
            id: "contextual",
            label: "Phase 13 supplemental collection",
            relative_root: "datasets/contextual-enrichment",
            historical_artifact: None,
        },
    ];
    let primary = primary_experiments();
    let secondary = secondary_experiments();
    let mut collection_reports = Vec::new();
    let mut primary_results = Vec::new();
    let mut secondary_results = Vec::new();
    for collection in &collections {
        let root = repo_root.join(collection.relative_root);
        let docs_root = root.join("docs");
        let query_path = root.join("queries.json");
        let query_set = load_queries(&query_path)?;
        let source_start = Instant::now();
        let loaded = load_directory(&docs_root, Some(query_set.dataset_id.as_str()), &[])?;
        let source_load_ms = source_start.elapsed().as_secs_f64() * 1000.0;
        validate_query_set(&loaded, &query_set, &root)?;
        let query_bytes = fs::read(&query_path)?;
        collection_reports.push(CollectionReport {
            id: collection.id,
            label: collection.label,
            root: collection.relative_root.to_owned(),
            docs_root: format!("{}/docs", collection.relative_root),
            query_path: format!("{}/queries.json", collection.relative_root),
            dataset_id: loaded.corpus.dataset_id.clone(),
            description: query_set.description.clone(),
            labeling: query_set.labeling.clone(),
            procedural_definition: query_set.procedural_definition.clone(),
            query_count: query_set.queries.len(),
            query_sha256: sha256_hex(&query_bytes),
            source_fingerprint: loaded.fingerprint.clone(),
            source_bytes: loaded.source_bytes,
            document_count: loaded.corpus.documents.len(),
            source_load: json!({
                "timings": loaded.timings,
                "measured_wall_ms": source_load_ms
            }),
            historical_artifact: collection.historical_artifact.map(str::to_owned),
        });
        for experiment in &primary {
            let result = evaluate_experiment(
                &temp_root,
                collection.id,
                &loaded,
                &query_set,
                experiment,
                &query_path,
            )?;
            primary_results.push(result);
        }
        if collection.id == "contextual" {
            for experiment in &secondary {
                let result = evaluate_experiment(
                    &temp_root,
                    collection.id,
                    &loaded,
                    &query_set,
                    experiment,
                    &query_path,
                )?;
                secondary_results.push(result);
            }
        }
    }
    let baseline = primary_results
        .iter()
        .find(|result| result.collection_id == "phase11" && result.experiment_id == "A");
    let baseline_reproduction = match (baseline, &collections[0].historical_artifact) {
        (Some(baseline), Some(historical)) => Some(compare_phase11_baseline(
            baseline,
            &repo_root.join(historical),
            historical,
        )?),
        _ => None,
    };
    let comparisons = comparison_summary(&primary_results);
    let report = json!({
        "tool": "evaluate_contextual_enrichment",
        "generated_at_unix_ms": unix_ms(),
        "tested_git_revision": git_revision,
        "git_worktree_dirty": git_dirty,
        "package_version": env!("CARGO_PKG_VERSION"),
        "environment": environment(&repo_root),
        "model": {
            "id": MODEL,
            "revision": REVISION,
            "dimensions": 384
        },
        "top_k": TOP_K,
        "latency_repetitions": LATENCY_REPETITIONS,
        "warm_up_query": true,
        "methodology": {
            "relevance": "document and passage relevance use stable source document IDs and exact heading paths, never historical passage IDs",
            "procedural": "a passage is complete when its inclusive source line range contains every annotated required span",
            "identifiers": "exact hybrid matching uses document ID, title and original passage text; context-only matches are reported separately",
            "timings": "timings use a warm loaded index, one untimed warm-up query and LATENCY_REPETITIONS timed pass per query; OS page cache is not dropped"
        },
        "configurations": {
            "primary": primary.iter().map(configuration_report).collect::<Vec<_>>(),
            "secondary": secondary.iter().map(configuration_report).collect::<Vec<_>>()
        },
        "collections": collection_reports,
        "primary_experiments": primary_results,
        "secondary_experiments": secondary_results,
        "phase11_baseline_reproduction": baseline_reproduction,
        "private_real_world_acceptance": private_acceptance,
        "comparisons": comparisons,
        "peak_rss_kb": peak_rss_kb(),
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
    let _ = fs::remove_dir_all(&temp_root);
    Ok(())
}

fn base_chunking() -> DirectoryChunkConfig {
    DirectoryChunkConfig {
        strategy: ChunkingStrategy::Heading,
        max_tokens: 128,
        overlap: 0,
    }
}

fn base_config() -> DirectoryPassageConfig {
    DirectoryPassageConfig {
        chunking: base_chunking(),
        ..DirectoryPassageConfig::default()
    }
}

fn channel(policy: ContextPolicy, max_tokens: usize) -> ChannelContextConfig {
    ChannelContextConfig { policy, max_tokens }
}

fn primary_experiments() -> Vec<ExperimentSpec> {
    let hierarchy = ContextEnrichmentConfig {
        semantic: channel(ContextPolicy::HeadingHierarchy, 48),
        bm25: channel(ContextPolicy::HeadingHierarchy, 48),
    };
    vec![
        ExperimentSpec {
            id: "A",
            description: "Baseline: heading-aware 128/0 with no tail balancing and no context.",
            scope: "primary",
            config: base_config(),
        },
        ExperimentSpec {
            id: "B",
            description: "Tail balancing only, minimum tail 32 tokens.",
            scope: "primary",
            config: DirectoryPassageConfig {
                tail_balancing: TailBalancingConfig {
                    enabled: true,
                    minimum_tail_tokens: 32,
                },
                ..base_config()
            },
        },
        ExperimentSpec {
            id: "C",
            description: "Semantic heading hierarchy context only, 48-token prefix budget.",
            scope: "primary",
            config: DirectoryPassageConfig {
                context_enrichment: ContextEnrichmentConfig {
                    semantic: channel(ContextPolicy::HeadingHierarchy, 48),
                    bm25: channel(ContextPolicy::None, 48),
                },
                ..base_config()
            },
        },
        ExperimentSpec {
            id: "D",
            description: "BM25 heading hierarchy context only, 48-token prefix budget.",
            scope: "primary",
            config: DirectoryPassageConfig {
                context_enrichment: ContextEnrichmentConfig {
                    semantic: channel(ContextPolicy::None, 48),
                    bm25: channel(ContextPolicy::HeadingHierarchy, 48),
                },
                ..base_config()
            },
        },
        ExperimentSpec {
            id: "E",
            description: "Both semantic and BM25 heading hierarchy context, no tail balancing.",
            scope: "primary",
            config: DirectoryPassageConfig {
                context_enrichment: hierarchy,
                ..base_config()
            },
        },
        ExperimentSpec {
            id: "F",
            description:
                "Combined candidate: tail balancing 32 plus both heading hierarchy contexts.",
            scope: "primary",
            config: DirectoryPassageConfig {
                tail_balancing: TailBalancingConfig {
                    enabled: true,
                    minimum_tail_tokens: 32,
                },
                context_enrichment: hierarchy,
                ..base_config()
            },
        },
    ]
}

fn secondary_experiments() -> Vec<ExperimentSpec> {
    let both = |policy| ContextEnrichmentConfig {
        semantic: channel(policy, 48),
        bm25: channel(policy, 48),
    };
    vec![
        ExperimentSpec {
            id: "S-current-heading",
            description: "Secondary: current section heading only for both retrieval channels.",
            scope: "secondary",
            config: DirectoryPassageConfig {
                context_enrichment: both(ContextPolicy::CurrentHeading),
                ..base_config()
            },
        },
        ExperimentSpec {
            id: "S-heading-hierarchy",
            description: "Secondary: full heading hierarchy for both retrieval channels.",
            scope: "secondary",
            config: DirectoryPassageConfig {
                context_enrichment: both(ContextPolicy::HeadingHierarchy),
                ..base_config()
            },
        },
        ExperimentSpec {
            id: "S-title-heading-hierarchy",
            description:
                "Secondary: document title plus full heading hierarchy for both retrieval channels.",
            scope: "secondary",
            config: DirectoryPassageConfig {
                context_enrichment: both(ContextPolicy::TitleAndHeadingHierarchy),
                ..base_config()
            },
        },
    ]
}

fn configuration_report(experiment: &ExperimentSpec) -> ConfigurationReport {
    ConfigurationReport {
        id: experiment.id,
        description: experiment.description,
        scope: experiment.scope,
        config: experiment.config,
    }
}

fn load_queries(path: &Path) -> Result<QuerySet> {
    let bytes = fs::read(path)?;
    let query_set: QuerySet = serde_json::from_slice(&bytes)?;
    Ok(query_set)
}

fn validate_query_set(loaded: &DirectoryLoad, query_set: &QuerySet, _root: &Path) -> Result<()> {
    if query_set.dataset_id != loaded.corpus.dataset_id {
        return Err(format!(
            "query dataset '{}' does not match source dataset '{}'",
            query_set.dataset_id, loaded.corpus.dataset_id
        )
        .into());
    }
    if !(20..=40).contains(&query_set.queries.len()) {
        return Err(format!(
            "query set must contain 20 to 40 queries, found {}",
            query_set.queries.len()
        )
        .into());
    }
    let documents = loaded
        .corpus
        .documents
        .iter()
        .map(|document| (document.id.as_str(), document))
        .collect::<HashMap<_, _>>();
    let headings = loaded
        .corpus
        .documents
        .iter()
        .map(|document| {
            (
                document.id.as_str(),
                semanticbench::chunking::markdown_heading_paths(&document.text)
                    .into_iter()
                    .collect::<BTreeSet<_>>(),
            )
        })
        .collect::<HashMap<_, _>>();
    let mut ids = BTreeSet::new();
    for query in &query_set.queries {
        if !ids.insert(&query.id) {
            return Err(format!("duplicate query id '{}'", query.id).into());
        }
        let _ = query.note.as_deref();
        if !matches!(
            query.identifier_expectation.as_str(),
            "present" | "absent" | "heading_only" | "none"
        ) {
            return Err(format!(
                "query '{}' has an unsupported identifier expectation '{}'",
                query.id, query.identifier_expectation
            )
            .into());
        }
        for document_id in &query.relevant_document_ids {
            if !documents.contains_key(document_id.as_str()) {
                return Err(format!(
                    "query '{}' references unknown document '{document_id}'",
                    query.id
                )
                .into());
            }
        }
        for section in &query.relevant_sections {
            if !documents.contains_key(section.document_id.as_str()) {
                return Err(format!(
                    "query '{}' references unknown section document '{}'",
                    query.id, section.document_id
                )
                .into());
            }
            let Some(document_headings) = headings.get(section.document_id.as_str()) else {
                return Err(format!("missing heading map for '{}'", section.document_id).into());
            };
            if !document_headings.contains(&section.heading_path) {
                return Err(format!(
                    "query '{}' references an unknown heading path {:?}",
                    query.id, section.heading_path
                )
                .into());
            }
        }
        if let Some(procedural) = &query.procedural {
            for span in &procedural.required_spans {
                let Some(document) = documents.get(span.document_id.as_str()) else {
                    return Err(format!(
                        "query '{}' procedural span references unknown document '{}'",
                        query.id, span.document_id
                    )
                    .into());
                };
                let line_count = document.text.lines().count().max(1);
                if span.start_line == 0
                    || span.end_line < span.start_line
                    || span.end_line > line_count
                {
                    return Err(format!(
                        "query '{}' has an invalid procedural span {}:{}-{} (document lines {})",
                        query.id, span.document_id, span.start_line, span.end_line, line_count
                    )
                    .into());
                }
            }
        }
    }
    Ok(())
}

fn evaluate_experiment(
    temp_root: &Path,
    collection_id: &'static str,
    loaded: &DirectoryLoad,
    query_set: &QuerySet,
    experiment: &ExperimentSpec,
    _query_path: &Path,
) -> Result<ExperimentResult> {
    let cache_root = temp_root.join(collection_id).join(experiment.id);
    let _ = fs::remove_dir_all(&cache_root);
    fs::create_dir_all(&cache_root)?;
    let build_settings = DirectoryIndexSettings {
        directory: cache_root.clone(),
        mode: DirectoryIndexMode::Auto,
    };
    let built = initialize_directory_configured_with_progress(
        loaded,
        experiment.config,
        &build_settings,
        &StartupProgress::silent(),
    )?;
    let cache_settings = DirectoryIndexSettings {
        directory: cache_root,
        mode: DirectoryIndexMode::CacheOnly,
    };
    let warm = initialize_directory_configured_with_progress(
        loaded,
        experiment.config,
        &cache_settings,
        &StartupProgress::silent(),
    )?;
    let cache_parity = compare_cache_parity(
        &built.semantic,
        &built.bm25,
        &warm.semantic,
        &warm.bm25,
        built.lifecycle.index_id.as_deref(),
        warm.lifecycle.index_id.as_deref(),
    );
    let _ = warm
        .semantic
        .search(&warm.model, "semanticbench phase 13 warm-up", 1)?;
    let _ = warm.bm25.search("semanticbench phase 13 warm-up", 1)?;
    let _ = hybrid::search(
        &warm.semantic,
        &warm.bm25,
        &warm.hybrid,
        &warm.model,
        "semanticbench phase 13 warm-up",
        1,
    )?;
    let queries = evaluate_queries(
        &query_set.queries,
        &warm.semantic,
        &warm.bm25,
        &warm.hybrid,
        &warm.model,
    )?;
    let built_queries = evaluate_queries(
        &query_set.queries,
        &built.semantic,
        &built.bm25,
        &built.hybrid,
        &built.model,
    )?;
    let query_parity = compare_query_parity(&queries, &built_queries);
    let passage_statistics = passage_statistics(&warm.semantic, &warm.bm25, &warm.model)?;
    let metrics = metrics_report(&queries);
    let context_identifier =
        context_identifier_summary(&query_set.queries, &queries, &warm.semantic);
    let case_studies = if experiment.scope == "primary" {
        case_studies(collection_id, &query_set.queries, &queries, &warm.semantic)
    } else {
        Vec::new()
    };
    let query_latency_ms = summarize_query_latency(&queries);
    let costs = CostReport {
        passage_count: warm.semantic.passages.len(),
        document_count: loaded.corpus.documents.len(),
        persisted_index_bytes: built.lifecycle.disk_footprint_bytes,
        build_timings: serde_json::to_value(&built.timings)?,
        warm_timings: serde_json::to_value(&warm.timings)?,
        warm_startup_ms: warm.timings.total_ms,
        warm_cache_load_ms: warm
            .timings
            .cache_load
            .as_ref()
            .map(|timings| timings.total_ms),
        warm_model_load_ms: warm.timings.model_load_ms,
        query_latency_ms,
        peak_rss_kb: peak_rss_kb(),
    };
    Ok(ExperimentResult {
        experiment_id: experiment.id,
        description: experiment.description,
        scope: experiment.scope,
        collection_id,
        dataset_id: loaded.corpus.dataset_id.clone(),
        source_fingerprint: loaded.fingerprint.clone(),
        document_count: loaded.corpus.documents.len(),
        configuration: configuration_report(experiment),
        passage_statistics,
        metrics,
        context_identifier,
        initialization: InitializationReport {
            built: built.lifecycle.clone(),
            warm: warm.lifecycle.clone(),
            cache_parity,
            query_parity,
        },
        costs,
        queries,
        case_studies,
    })
}

fn evaluate_queries(
    queries: &[Query],
    semantic: &SemanticIndex,
    bm25_index: &bm25::Index,
    hybrid_index: &HybridIndex,
    model: &Embedder,
) -> Result<Vec<QueryEvaluation>> {
    let metadata_by_passage = semantic
        .passages
        .iter()
        .filter_map(|passage| {
            passage
                .metadata
                .as_ref()
                .map(|metadata| (passage.passage_id.as_str(), metadata))
        })
        .collect::<HashMap<_, _>>();
    let mut evaluations = Vec::with_capacity(queries.len());
    for query in queries {
        let semantic_start = Instant::now();
        let semantic_hits = semantic.search(model, &query.text, TOP_K)?;
        let semantic_ms = millis(semantic_start);
        let semantic_ranked = semantic_results(&semantic_hits, query);

        let bm25_start = Instant::now();
        let bm25_hits = bm25_index.search(&query.text, TOP_K)?;
        let bm25_ms = millis(bm25_start);
        let bm25_ranked = bm25_results(&bm25_hits, query, &metadata_by_passage);

        let hybrid_start = Instant::now();
        let hybrid_outcome = hybrid::search(
            semantic,
            bm25_index,
            hybrid_index,
            model,
            &query.text,
            TOP_K,
        )?;
        let hybrid_ms = millis(hybrid_start);
        let identifier = hybrid_outcome.identifier.clone();
        let hybrid_ranked = hybrid_results(&hybrid_outcome, query);

        evaluations.push(QueryEvaluation {
            id: query.id.clone(),
            text: query.text.clone(),
            category: query.category.clone(),
            answerable_document: !query.relevant_document_ids.is_empty(),
            answerable_passage: !query.relevant_sections.is_empty(),
            identifier_expectation: query.identifier_expectation.clone(),
            identifiers: query.identifiers.clone(),
            semantic: method_query_result(query, semantic_ranked, None, semantic_ms),
            bm25: method_query_result(query, bm25_ranked, None, bm25_ms),
            hybrid: method_query_result(query, hybrid_ranked, Some(identifier), hybrid_ms),
            procedural: query.procedural.clone(),
        });
    }
    Ok(evaluations)
}

#[allow(clippy::too_many_arguments)]
fn ranked_result(
    rank: usize,
    document_id: &str,
    passage_id: &str,
    title: &str,
    score: f64,
    metadata: Option<&PassageMetadata>,
    query: &Query,
    identifier_match: Option<bool>,
) -> RankedResult {
    let heading_path = metadata
        .map(|metadata| metadata.heading_path.clone())
        .unwrap_or_default();
    let relevant_document = query
        .relevant_document_ids
        .iter()
        .any(|relevant| relevant == document_id);
    let relevant_section = query.relevant_sections.iter().any(|relevant| {
        relevant.document_id == document_id && relevant.heading_path == heading_path
    });
    let procedural_complete = procedural_complete(query, document_id, metadata);
    RankedResult {
        rank,
        document_id: document_id.to_owned(),
        passage_id: passage_id.to_owned(),
        title: title.to_owned(),
        relative_path: metadata.map(|metadata| metadata.relative_path.clone()),
        section_heading: metadata.and_then(|metadata| metadata.section_heading.clone()),
        heading_path,
        score,
        relevant_document,
        relevant_section,
        identifier_match,
        line_start: metadata.map(|metadata| metadata.line_start).unwrap_or(0),
        line_end: metadata.map(|metadata| metadata.line_end).unwrap_or(0),
        token_count: metadata.map(|metadata| metadata.token_count).unwrap_or(0),
        tail_balanced: metadata.is_some_and(|metadata| metadata.tail_balanced),
        semantic_context_prefix_tokens: metadata
            .and_then(|metadata| metadata.context.as_ref())
            .map(|context| context.semantic_prefix_tokens)
            .unwrap_or(0),
        bm25_context_prefix_tokens: metadata
            .and_then(|metadata| metadata.context.as_ref())
            .map(|context| context.bm25_prefix_tokens)
            .unwrap_or(0),
        procedural_complete,
    }
}

fn semantic_results(hits: &[semanticbench::search::Hit<'_>], query: &Query) -> Vec<RankedResult> {
    hits.iter()
        .enumerate()
        .map(|(index, hit)| {
            ranked_result(
                index + 1,
                &hit.passage.document_id,
                &hit.passage.passage_id,
                &hit.passage.title,
                f64::from(hit.score),
                hit.passage.metadata.as_ref(),
                query,
                None,
            )
        })
        .collect()
}

fn bm25_results(
    hits: &[bm25::Hit<'_>],
    query: &Query,
    metadata_by_passage: &HashMap<&str, &PassageMetadata>,
) -> Vec<RankedResult> {
    hits.iter()
        .enumerate()
        .map(|(index, hit)| {
            let metadata = metadata_by_passage
                .get(hit.passage.passage_id.as_str())
                .copied();
            ranked_result(
                index + 1,
                &hit.passage.document_id,
                &hit.passage.passage_id,
                &hit.passage.title,
                hit.score,
                metadata,
                query,
                None,
            )
        })
        .collect()
}

fn hybrid_results(outcome: &hybrid::Outcome, query: &Query) -> Vec<RankedResult> {
    outcome
        .results
        .iter()
        .map(|hit| {
            ranked_result(
                hit.rank,
                &hit.document_id,
                &hit.passage_id,
                &hit.title,
                hit.score,
                hit.passage_metadata.as_ref(),
                query,
                Some(hit.identifier_match),
            )
        })
        .collect()
}

fn document_metrics(results: &[RankedResult], relevant: &[String]) -> RelevanceMetrics {
    let recall = |k: usize| {
        if relevant.is_empty() {
            return 0.0;
        }
        let retrieved = results
            .iter()
            .take(k)
            .filter(|result| result.relevant_document)
            .map(|result| result.document_id.as_str())
            .collect::<BTreeSet<_>>();
        let found = relevant
            .iter()
            .filter(|document| retrieved.contains(document.as_str()))
            .count();
        found as f64 / relevant.len() as f64
    };
    let mrr_at_10 = results
        .iter()
        .enumerate()
        .find(|(_, result)| result.relevant_document)
        .map_or(0.0, |(index, _)| 1.0 / (index + 1) as f64);
    RelevanceMetrics {
        recall_at_1: recall(1),
        recall_at_3: recall(3),
        recall_at_5: recall(5),
        mrr_at_10,
    }
}

fn passage_metrics(results: &[RankedResult], relevant: &[RelevantSection]) -> RelevanceMetrics {
    let recall = |k: usize| {
        if relevant.is_empty() {
            return 0.0;
        }
        let found = relevant
            .iter()
            .filter(|section| {
                results.iter().take(k).any(|result| {
                    result.relevant_section
                        && result.document_id == section.document_id
                        && result.heading_path == section.heading_path
                })
            })
            .count();
        found as f64 / relevant.len() as f64
    };
    let mrr_at_10 = results
        .iter()
        .enumerate()
        .find(|(_, result)| result.relevant_section)
        .map_or(0.0, |(index, _)| 1.0 / (index + 1) as f64);
    RelevanceMetrics {
        recall_at_1: recall(1),
        recall_at_3: recall(3),
        recall_at_5: recall(5),
        mrr_at_10,
    }
}

fn duplicate_documents_top5(results: &[RankedResult]) -> usize {
    let documents = results
        .iter()
        .take(5)
        .map(|result| result.document_id.as_str())
        .collect::<Vec<_>>();
    let unique = documents.iter().copied().collect::<BTreeSet<_>>();
    documents.len().saturating_sub(unique.len())
}

fn unique_relevant_documents_top5(results: &[RankedResult]) -> usize {
    results
        .iter()
        .take(5)
        .filter(|result| result.relevant_document)
        .map(|result| result.document_id.as_str())
        .collect::<BTreeSet<_>>()
        .len()
}

fn procedural_complete(
    query: &Query,
    document_id: &str,
    metadata: Option<&PassageMetadata>,
) -> Option<bool> {
    let procedural = query.procedural.as_ref()?;
    let Some(metadata) = metadata else {
        return Some(false);
    };
    Some(procedural.required_spans.iter().all(|span| {
        span.document_id == document_id
            && metadata.line_start <= span.start_line
            && metadata.line_end >= span.end_line
    }))
}

fn procedural_result(query: &Query, results: &[RankedResult]) -> Option<ProceduralResult> {
    query.procedural.as_ref()?;
    let first_complete_rank = results
        .iter()
        .position(|result| result.procedural_complete == Some(true))
        .map(|index| index + 1);
    Some(ProceduralResult {
        first_complete_rank,
        complete_top1: results
            .first()
            .is_some_and(|result| result.procedural_complete == Some(true)),
        complete_top5: results
            .iter()
            .take(5)
            .any(|result| result.procedural_complete == Some(true)),
        complete_any: first_complete_rank.is_some(),
    })
}

fn method_query_result(
    query: &Query,
    results: Vec<RankedResult>,
    identifier: Option<IdentifierInfo>,
    latency_ms: f64,
) -> QueryMethodResult {
    let document = if query.relevant_document_ids.is_empty() {
        None
    } else {
        Some(document_metrics(&results, &query.relevant_document_ids))
    };
    let passage = if query.relevant_sections.is_empty() {
        None
    } else {
        Some(passage_metrics(&results, &query.relevant_sections))
    };
    let duplicate_documents_top5 = duplicate_documents_top5(&results);
    let unique_relevant_documents_top5 = unique_relevant_documents_top5(&results);
    let procedural = procedural_result(query, &results);
    QueryMethodResult {
        returned_count: results.len(),
        results,
        document,
        passage,
        duplicate_documents_top5,
        identifier,
        procedural,
        unique_relevant_documents_top5,
        latency_ms,
    }
}

fn method_result<'a>(query: &'a QueryEvaluation, method: &str) -> &'a QueryMethodResult {
    match method {
        "semantic" => &query.semantic,
        "bm25" => &query.bm25,
        "hybrid" => &query.hybrid,
        _ => unreachable!("unknown retrieval method"),
    }
}

fn millis(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

fn add_metrics(sum: &mut RelevanceMetrics, value: RelevanceMetrics) {
    sum.recall_at_1 += value.recall_at_1;
    sum.recall_at_3 += value.recall_at_3;
    sum.recall_at_5 += value.recall_at_5;
    sum.mrr_at_10 += value.mrr_at_10;
}

fn average_metrics(sum: RelevanceMetrics, count: usize) -> Option<RelevanceMetrics> {
    if count == 0 {
        return None;
    }
    let divisor = count as f64;
    Some(RelevanceMetrics {
        recall_at_1: sum.recall_at_1 / divisor,
        recall_at_3: sum.recall_at_3 / divisor,
        recall_at_5: sum.recall_at_5 / divisor,
        mrr_at_10: sum.mrr_at_10 / divisor,
    })
}

fn duplicate_summary(queries: &[&QueryEvaluation], method: &str) -> DuplicateSummary {
    let mut summary = DuplicateSummary::default();
    for query in queries {
        let duplicates = method_result(query, method).duplicate_documents_top5;
        if duplicates > 0 {
            summary.queries_with_duplicates += 1;
        }
        if method_result(query, method).returned_count > 0 {
            summary.queries_with_results += 1;
        }
        summary.total_duplicate_occurrences += duplicates;
    }
    if !queries.is_empty() {
        summary.mean_per_query = summary.total_duplicate_occurrences as f64 / queries.len() as f64;
    }
    if summary.queries_with_results > 0 {
        summary.mean_per_query_with_results =
            summary.total_duplicate_occurrences as f64 / summary.queries_with_results as f64;
    }
    summary
}

fn identifier_summary(queries: &[&QueryEvaluation]) -> IdentifierSummary {
    let mut summary = IdentifierSummary::default();
    for query in queries {
        let info = query.hybrid.identifier.as_ref();
        match query.identifier_expectation.as_str() {
            "present" => {
                summary.present_queries += 1;
                summary.evaluated_queries += 1;
                let found = info.and_then(|info| info.found);
                let matching_ids = info.is_some_and(|info| {
                    query.identifiers.iter().all(|expected| {
                        info.identifiers
                            .iter()
                            .any(|actual| actual.eq_ignore_ascii_case(expected))
                    })
                });
                if found == Some(true) && matching_ids {
                    summary.correct_queries += 1;
                } else {
                    summary.false_negatives += 1;
                }
                for result in &query.hybrid.results {
                    if result.identifier_match == Some(false) {
                        summary.hybrid_identifier_mismatch_results += 1;
                    }
                    if result.identifier_match == Some(true) && !result.relevant_section {
                        summary.hybrid_identifier_results_outside_labeled_sections += 1;
                    }
                }
            }
            "absent" => {
                summary.absent_queries += 1;
                summary.evaluated_queries += 1;
                match info.and_then(|info| info.found) {
                    Some(false) => summary.correct_queries += 1,
                    Some(true) => summary.false_positives += 1,
                    None => summary.absent_identifier_extraction_failures += 1,
                }
            }
            "heading_only" => {
                summary.heading_only_queries += 1;
                summary.evaluated_queries += 1;
                match info.and_then(|info| info.found) {
                    Some(false) => {
                        summary.correct_queries += 1;
                        summary.heading_only_correct += 1;
                    }
                    Some(true) => summary.false_positives += 1,
                    None => summary.heading_only_extraction_failures += 1,
                }
            }
            "none" => {
                summary.none_queries += 1;
                if info.is_some_and(|info| info.mode != "none" || info.found.is_some()) {
                    summary.unexpected_identifier_detections += 1;
                }
            }
            _ => {}
        }
    }
    summary.accuracy = if summary.evaluated_queries > 0 {
        Some(summary.correct_queries as f64 / summary.evaluated_queries as f64)
    } else {
        None
    };
    summary
}

fn procedural_aggregate(queries: &[&QueryEvaluation], method: &str) -> Option<ProceduralAggregate> {
    let mut aggregate = ProceduralAggregate::default();
    let mut mrr_sum = 0.0;
    for query in queries {
        let Some(procedural) = method_result(query, method).procedural else {
            continue;
        };
        aggregate.queries += 1;
        if procedural.complete_top1 {
            aggregate.complete_top1 += 1;
        }
        if procedural.complete_top5 {
            aggregate.complete_top5 += 1;
        }
        if procedural.complete_any {
            aggregate.complete_any += 1;
        }
        if let Some(rank) = procedural.first_complete_rank {
            mrr_sum += 1.0 / rank as f64;
        }
    }
    if aggregate.queries == 0 {
        return None;
    }
    aggregate.rate_top1 = aggregate.complete_top1 as f64 / aggregate.queries as f64;
    aggregate.rate_top5 = aggregate.complete_top5 as f64 / aggregate.queries as f64;
    aggregate.procedural_mrr = mrr_sum / aggregate.queries as f64;
    Some(aggregate)
}

fn aggregate(queries: &[&QueryEvaluation], method: &str) -> MethodAggregate {
    let mut document_sum = RelevanceMetrics::default();
    let mut passage_sum = RelevanceMetrics::default();
    let mut answerable_document_queries = 0usize;
    let mut answerable_passage_queries = 0usize;
    let mut unique_relevant_sum = 0usize;
    for query in queries {
        let result = method_result(query, method);
        if let Some(metrics) = result.document {
            add_metrics(&mut document_sum, metrics);
            answerable_document_queries += 1;
            unique_relevant_sum += result.unique_relevant_documents_top5;
        }
        if let Some(metrics) = result.passage {
            add_metrics(&mut passage_sum, metrics);
            answerable_passage_queries += 1;
        }
    }
    MethodAggregate {
        queries: queries.len(),
        answerable_document_queries,
        answerable_passage_queries,
        document: average_metrics(document_sum, answerable_document_queries),
        passage: average_metrics(passage_sum, answerable_passage_queries),
        duplicate_documents_top5: duplicate_summary(queries, method),
        identifier: (method == "hybrid").then(|| identifier_summary(queries)),
        procedural: procedural_aggregate(queries, method),
        mean_unique_relevant_documents_top5: if answerable_document_queries == 0 {
            0.0
        } else {
            unique_relevant_sum as f64 / answerable_document_queries as f64
        },
    }
}

fn metrics_report(queries: &[QueryEvaluation]) -> MetricsReport {
    let all_queries = queries.iter().collect::<Vec<_>>();
    let overall = BTreeMap::from([
        ("semantic".to_owned(), aggregate(&all_queries, "semantic")),
        ("bm25".to_owned(), aggregate(&all_queries, "bm25")),
        ("hybrid".to_owned(), aggregate(&all_queries, "hybrid")),
    ]);
    let mut by_category = BTreeMap::new();
    let mut grouped: BTreeMap<String, Vec<&QueryEvaluation>> = BTreeMap::new();
    for query in queries {
        grouped
            .entry(query.category.clone())
            .or_default()
            .push(query);
    }
    for (category, category_queries) in grouped {
        by_category.insert(
            category,
            BTreeMap::from([
                (
                    "semantic".to_owned(),
                    aggregate(&category_queries, "semantic"),
                ),
                ("bm25".to_owned(), aggregate(&category_queries, "bm25")),
                ("hybrid".to_owned(), aggregate(&category_queries, "hybrid")),
            ]),
        );
    }
    MetricsReport {
        overall,
        by_category,
    }
}

fn summarize_query_latency(queries: &[QueryEvaluation]) -> BTreeMap<String, Latency> {
    let mut by_method: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    for query in queries {
        for method in METHODS {
            by_method
                .entry(method.to_owned())
                .or_default()
                .push(method_result(query, method).latency_ms);
        }
    }
    by_method
        .into_iter()
        .map(|(method, samples)| (method, summarize_latency(&samples)))
        .collect()
}

fn summarize_latency(samples: &[f64]) -> Latency {
    if samples.is_empty() {
        return Latency::default();
    }
    let mut sorted = samples.to_vec();
    sorted.sort_by(|left, right| left.partial_cmp(right).expect("finite latency"));
    let count = sorted.len();
    let median = if count.is_multiple_of(2) {
        (sorted[count / 2 - 1] + sorted[count / 2]) / 2.0
    } else {
        sorted[count / 2]
    };
    let p95_index = ((count as f64 - 1.0) * 0.95).round() as usize;
    Latency {
        median_ms: median,
        p95_ms: sorted[p95_index.min(count - 1)],
        min_ms: sorted[0],
        max_ms: sorted[count - 1],
        samples: count,
    }
}

fn prepared_tokenizer(model: &Embedder) -> Result<Tokenizer> {
    let mut tokenizer = model.tokenizer();
    tokenizer.with_padding(None);
    tokenizer.with_truncation(None::<TruncationParams>)?;
    Ok(tokenizer)
}

fn quantify(sorted: &[usize], quantile: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = ((sorted.len() - 1) as f64 * quantile).round() as usize;
    sorted[index.min(sorted.len() - 1)] as f64
}

fn passage_statistics(
    semantic: &SemanticIndex,
    bm25_index: &bm25::Index,
    model: &Embedder,
) -> Result<PassageStatistics> {
    let tokenizer = prepared_tokenizer(model)?;
    let mut lengths = Vec::with_capacity(semantic.passages.len());
    let mut passage_text_bytes = 0usize;
    let mut metadata_json_bytes = 0usize;
    let mut tail_balanced_passages = 0usize;
    let mut semantic_context_applied = 0usize;
    let mut bm25_context_applied = 0usize;
    let mut semantic_truncated_passages = 0usize;
    let mut semantic_omitted_passages = 0usize;
    let mut bm25_truncated_passages = 0usize;
    let mut bm25_omitted_passages = 0usize;
    let mut semantic_prefix_tokens_total = 0usize;
    let mut bm25_prefix_tokens_total = 0usize;
    let mut total_embedding_input_tokens = 0usize;
    let mut total_embedding_content_tokens = 0usize;
    let mut total_bm25_terms = 0usize;
    let mut source_terms = BTreeSet::new();
    let mut heading_counts: BTreeMap<String, usize> = BTreeMap::new();
    for passage in &semantic.passages {
        passage_text_bytes += passage.text.len();
        lengths.push(
            passage
                .metadata
                .as_ref()
                .map_or(0, |metadata| metadata.token_count),
        );
        if let Some(metadata) = &passage.metadata {
            metadata_json_bytes += serde_json::to_vec(metadata)?.len();
            if metadata.tail_balanced {
                tail_balanced_passages += 1;
            }
            if let Some(context) = &metadata.context {
                if context.semantic_prefix.is_some() {
                    semantic_context_applied += 1;
                }
                if context.bm25_prefix.is_some() {
                    bm25_context_applied += 1;
                }
                if context.semantic_truncated {
                    semantic_truncated_passages += 1;
                }
                if context.semantic_omitted {
                    semantic_omitted_passages += 1;
                }
                if context.bm25_truncated {
                    bm25_truncated_passages += 1;
                }
                if context.bm25_omitted {
                    bm25_omitted_passages += 1;
                }
                semantic_prefix_tokens_total += context.semantic_prefix_tokens;
                bm25_prefix_tokens_total += context.bm25_prefix_tokens;
            }
            let source_tokens = bm25::tokenize(&passage.text);
            for term in &source_tokens {
                source_terms.insert(term.clone());
            }
            let bm25_input = metadata.bm25_input.as_deref().unwrap_or(&passage.text);
            total_bm25_terms += bm25::tokenize(bm25_input).len();
            let semantic_input = metadata.semantic_input.as_deref().unwrap_or(&passage.text);
            total_embedding_input_tokens += tokenizer.encode(semantic_input, true)?.len();
            total_embedding_content_tokens += tokenizer.encode(semantic_input, false)?.len();
            let mut seen_heading_terms = BTreeSet::new();
            for heading in &metadata.heading_path {
                for term in bm25::tokenize(heading) {
                    if seen_heading_terms.insert(term.clone()) {
                        *heading_counts.entry(term).or_default() += 1;
                    }
                }
            }
        }
    }
    lengths.sort_unstable();
    let passage_count = lengths.len();
    let total_tokens: usize = lengths.iter().sum();
    let sum_tokens = total_tokens as f64;
    let average_passage_tokens = if passage_count == 0 {
        0.0
    } else {
        sum_tokens / passage_count as f64
    };
    let average_passage_bytes = if passage_count == 0 {
        0.0
    } else {
        passage_text_bytes as f64 / passage_count as f64
    };
    let mut heading_terms = heading_counts.into_iter().collect::<Vec<_>>();
    heading_terms.sort_by(|(left_term, left_count), (right_term, right_count)| {
        right_count
            .cmp(left_count)
            .then_with(|| left_term.cmp(right_term))
    });
    heading_terms.truncate(12);
    let bm25_terms = bm25_index
        .inverted_index
        .keys()
        .cloned()
        .collect::<BTreeSet<_>>();
    let introduced = bm25_terms
        .difference(&source_terms)
        .cloned()
        .collect::<Vec<_>>();
    let bm25_context_introduced_term_frequency = introduced
        .iter()
        .map(|term| {
            bm25_index
                .inverted_index
                .get(term)
                .map(|postings| {
                    postings
                        .iter()
                        .map(|posting| posting.frequency)
                        .sum::<usize>()
                })
                .unwrap_or(0)
        })
        .sum();
    let bm25_heading_terms = heading_terms
        .into_iter()
        .map(|(term, heading_passages)| {
            let source_passages = semantic
                .passages
                .iter()
                .filter(|passage| bm25::tokenize(&passage.text).contains(&term))
                .count();
            let bm25_passages = semantic
                .passages
                .iter()
                .filter(|passage| {
                    let input = passage
                        .metadata
                        .as_ref()
                        .and_then(|metadata| metadata.bm25_input.as_deref())
                        .unwrap_or(&passage.text);
                    bm25::tokenize(input).contains(&term)
                })
                .count();
            let bm25_document_frequency = bm25_index
                .document_frequencies
                .get(&term)
                .copied()
                .unwrap_or(0);
            let bm25_total_frequency = bm25_index
                .inverted_index
                .get(&term)
                .map(|postings| postings.iter().map(|posting| posting.frequency).sum())
                .unwrap_or(0);
            HeadingTermAudit {
                term,
                heading_passages,
                source_passages,
                bm25_passages,
                bm25_document_frequency,
                bm25_total_frequency,
            }
        })
        .collect();
    let semantic_prefix_tokens_average = if passage_count == 0 {
        0.0
    } else {
        semantic_prefix_tokens_total as f64 / passage_count as f64
    };
    let bm25_prefix_tokens_average = if passage_count == 0 {
        0.0
    } else {
        bm25_prefix_tokens_total as f64 / passage_count as f64
    };
    let semantic_prefix_tokens_average_applied = if semantic_context_applied == 0 {
        0.0
    } else {
        semantic_prefix_tokens_total as f64 / semantic_context_applied as f64
    };
    let bm25_prefix_tokens_average_applied = if bm25_context_applied == 0 {
        0.0
    } else {
        bm25_prefix_tokens_total as f64 / bm25_context_applied as f64
    };
    Ok(PassageStatistics {
        document_count: semantic.document_count,
        passage_count,
        min_tokens: lengths.first().copied().unwrap_or(0),
        max_tokens: lengths.last().copied().unwrap_or(0),
        median_tokens: quantify(&lengths, 0.5),
        mean_tokens: average_passage_tokens,
        p05_tokens: quantify(&lengths, 0.05),
        p95_tokens: quantify(&lengths, 0.95),
        under_8: lengths.iter().filter(|length| **length < 8).count(),
        under_16: lengths.iter().filter(|length| **length < 16).count(),
        under_32: lengths.iter().filter(|length| **length < 32).count(),
        average_passage_tokens,
        average_passage_bytes,
        passage_text_bytes,
        metadata_json_bytes,
        embedding_bytes: passage_count.saturating_mul(384 * std::mem::size_of::<f32>()),
        semantic_index_json_bytes: serde_json::to_vec(semantic)?.len(),
        tail_balanced_passages,
        semantic_context_applied,
        bm25_context_applied,
        semantic_truncated_passages,
        semantic_omitted_passages,
        bm25_truncated_passages,
        bm25_omitted_passages,
        semantic_prefix_tokens_total,
        bm25_prefix_tokens_total,
        semantic_prefix_tokens_average,
        bm25_prefix_tokens_average,
        semantic_prefix_tokens_average_applied,
        bm25_prefix_tokens_average_applied,
        total_embedding_input_tokens,
        total_embedding_content_tokens,
        total_bm25_terms,
        bm25_unique_terms: bm25_index.inverted_index.len(),
        bm25_average_length: bm25_index.average_length,
        bm25_context_introduced_terms: introduced.len(),
        bm25_context_introduced_term_frequency,
        bm25_heading_terms,
    })
}

fn contains_any_identifier(text: &str, identifiers: &[String]) -> bool {
    let lower = text.to_ascii_lowercase();
    identifiers
        .iter()
        .any(|identifier| lower.contains(&identifier.to_ascii_lowercase()))
}

fn identifier_method_audit(
    query: &Query,
    method: &str,
    result: &QueryMethodResult,
    passages: &HashMap<&str, &Passage>,
) -> (IdentifierMethodAudit, bool) {
    let mut audit = IdentifierMethodAudit::default();
    let mut context_only_query = false;
    for ranked in &result.results {
        let Some(passage) = passages.get(ranked.passage_id.as_str()) else {
            continue;
        };
        let source_text = format!("{} {} {}", ranked.document_id, ranked.title, passage.text);
        let source_bearing = contains_any_identifier(&source_text, &query.identifiers);
        let context_bearing = match method {
            "semantic" => contains_any_identifier(
                passage
                    .metadata
                    .as_ref()
                    .and_then(|metadata| metadata.semantic_input.as_deref())
                    .unwrap_or(&passage.text),
                &query.identifiers,
            ),
            "bm25" => contains_any_identifier(
                passage
                    .metadata
                    .as_ref()
                    .and_then(|metadata| metadata.bm25_input.as_deref())
                    .unwrap_or(&passage.text),
                &query.identifiers,
            ),
            "hybrid" => {
                let metadata = passage.metadata.as_ref();
                contains_any_identifier(
                    metadata
                        .and_then(|metadata| metadata.semantic_input.as_deref())
                        .unwrap_or(&passage.text),
                    &query.identifiers,
                ) || contains_any_identifier(
                    metadata
                        .and_then(|metadata| metadata.bm25_input.as_deref())
                        .unwrap_or(&passage.text),
                    &query.identifiers,
                )
            }
            _ => false,
        };
        let context_only = context_bearing && !source_bearing;
        audit.results += 1;
        if source_bearing {
            audit.source_bearing_results += 1;
        }
        if context_only {
            audit.context_only_results += 1;
            context_only_query = true;
        }
        if (source_bearing || context_only) && !ranked.relevant_section {
            audit.outside_relevant_sections += 1;
        }
    }
    audit.context_only_queries = usize::from(context_only_query);
    (audit, context_only_query)
}

fn context_identifier_summary(
    queries: &[Query],
    evaluations: &[QueryEvaluation],
    semantic: &SemanticIndex,
) -> ContextIdentifierSummary {
    let passages = semantic
        .passages
        .iter()
        .map(|passage| (passage.passage_id.as_str(), passage))
        .collect::<HashMap<_, _>>();
    let mut summary = ContextIdentifierSummary::default();
    for (query, evaluation) in queries.iter().zip(evaluations) {
        if query.identifiers.is_empty() {
            continue;
        }
        summary.identifier_bearing_queries += 1;
        for method in METHODS {
            let (audit, context_only) = identifier_method_audit(
                query,
                method,
                method_result(evaluation, method),
                &passages,
            );
            if context_only && summary.first_context_only_example.is_none() {
                summary.first_context_only_example = Some(format!("{}:{}", query.id, method));
            }
            match method {
                "semantic" => accumulate_identifier_audit(&mut summary.semantic, audit),
                "bm25" => accumulate_identifier_audit(&mut summary.bm25, audit),
                "hybrid" => accumulate_identifier_audit(&mut summary.hybrid, audit),
                _ => {}
            }
        }
    }
    summary
}

fn case_study_ids(collection_id: &str) -> &'static [&'static str] {
    match collection_id {
        "phase11" => &["q05", "q11", "q15", "q22", "q28"],
        "contextual" => &[
            "ctx-01", "ctx-03", "ctx-04", "ctx-05", "ctx-06", "ctx-07", "tail-01", "tail-02",
            "tail-03", "short-02", "head-01", "head-02", "bm25-01", "neg-02",
        ],
        _ => &[],
    }
}

fn case_studies(
    collection_id: &str,
    queries: &[Query],
    evaluations: &[QueryEvaluation],
    semantic: &SemanticIndex,
) -> Vec<CaseStudy> {
    let passages = semantic
        .passages
        .iter()
        .map(|passage| (passage.passage_id.as_str(), passage))
        .collect::<HashMap<_, _>>();
    let mut studies = Vec::new();
    for query_id in case_study_ids(collection_id) {
        let Some(query) = queries.iter().find(|query| query.id == *query_id) else {
            continue;
        };
        let Some(evaluation) = evaluations
            .iter()
            .find(|evaluation| evaluation.id == *query_id)
        else {
            continue;
        };
        let mut methods = BTreeMap::new();
        for method in METHODS {
            let results = method_result(evaluation, method)
                .results
                .iter()
                .take(5)
                .filter_map(|ranked| {
                    let passage = passages.get(ranked.passage_id.as_str())?;
                    let metadata = passage.metadata.clone()?;
                    Some(CaseResult {
                        rank: ranked.rank,
                        score: ranked.score,
                        document_id: ranked.document_id.clone(),
                        passage_id: ranked.passage_id.clone(),
                        relevant_document: ranked.relevant_document,
                        relevant_section: ranked.relevant_section,
                        identifier_match: ranked.identifier_match,
                        procedural_complete: ranked.procedural_complete,
                        passage_text: passage.text.clone(),
                        metadata,
                    })
                })
                .collect::<Vec<_>>();
            methods.insert(method.to_owned(), results);
        }
        studies.push(CaseStudy {
            query_id: query.id.clone(),
            text: query.text.clone(),
            category: query.category.clone(),
            relevant_sections: query.relevant_sections.clone(),
            procedural: query.procedural.clone(),
            methods,
        });
    }
    studies
}

fn compare_cache_parity(
    built_semantic: &SemanticIndex,
    built_bm25: &bm25::Index,
    warm_semantic: &SemanticIndex,
    warm_bm25: &bm25::Index,
    built_id: Option<&str>,
    warm_id: Option<&str>,
) -> CacheParity {
    let mut parity = CacheParity {
        index_id_matches: built_id == warm_id,
        passage_counts_match: built_semantic.passages.len() == warm_semantic.passages.len(),
        metadata_matches: true,
        passage_embeddings_match: true,
        bm25_postings_match: built_bm25.persisted() == warm_bm25.persisted(),
        first_difference: None,
    };
    if !parity.index_id_matches {
        parity.first_difference =
            Some("index identifier differs between fresh build and persisted load".to_owned());
    }
    if !parity.passage_counts_match {
        parity.first_difference.get_or_insert_with(|| {
            "passage count differs between fresh build and persisted load".to_owned()
        });
    }
    for (left, right) in built_semantic.passages.iter().zip(&warm_semantic.passages) {
        if left.document_id != right.document_id
            || left.passage_id != right.passage_id
            || left.title != right.title
            || left.text != right.text
            || left.metadata != right.metadata
        {
            parity.metadata_matches = false;
            parity
                .first_difference
                .get_or_insert_with(|| format!("passage metadata differs at {}", left.passage_id));
        }
        if left.embedding.len() != right.embedding.len()
            || left
                .embedding
                .iter()
                .zip(&right.embedding)
                .any(|(left, right)| left.to_bits() != right.to_bits())
        {
            parity.passage_embeddings_match = false;
            parity
                .first_difference
                .get_or_insert_with(|| format!("passage embedding differs at {}", left.passage_id));
        }
    }
    if !parity.bm25_postings_match {
        parity.first_difference.get_or_insert_with(|| {
            "persisted BM25 lengths, postings or parameters differ".to_owned()
        });
    }
    parity
}

fn query_method_matches(left: &QueryMethodResult, right: &QueryMethodResult) -> bool {
    left.returned_count == right.returned_count
        && left.results.len() == right.results.len()
        && left
            .results
            .iter()
            .zip(&right.results)
            .all(|(left, right)| {
                left.passage_id == right.passage_id
                    && left.document_id == right.document_id
                    && left.score.to_bits() == right.score.to_bits()
                    && left.identifier_match == right.identifier_match
                    && left.relevant_section == right.relevant_section
                    && left.procedural_complete == right.procedural_complete
            })
}

fn compare_query_parity(loaded: &[QueryEvaluation], built: &[QueryEvaluation]) -> QueryParity {
    let mut parity = QueryParity {
        queries_checked: loaded.len().min(built.len()),
        semantic_matches: loaded.len() == built.len(),
        bm25_matches: loaded.len() == built.len(),
        hybrid_matches: loaded.len() == built.len(),
        identifier_matches: loaded.len() == built.len(),
        first_difference: None,
    };
    for (left, right) in loaded.iter().zip(built) {
        if !query_method_matches(&left.semantic, &right.semantic) {
            parity.semantic_matches = false;
            parity
                .first_difference
                .get_or_insert_with(|| format!("semantic results differ for query {}", left.id));
        }
        if !query_method_matches(&left.bm25, &right.bm25) {
            parity.bm25_matches = false;
            parity
                .first_difference
                .get_or_insert_with(|| format!("BM25 results differ for query {}", left.id));
        }
        if !query_method_matches(&left.hybrid, &right.hybrid) {
            parity.hybrid_matches = false;
            parity
                .first_difference
                .get_or_insert_with(|| format!("hybrid results differ for query {}", left.id));
        }
        if left.hybrid.identifier != right.hybrid.identifier {
            parity.identifier_matches = false;
            parity
                .first_difference
                .get_or_insert_with(|| format!("identifier outcomes differ for query {}", left.id));
        }
    }
    parity
}

fn compare_json_subset(
    expected: &Value,
    actual: &Value,
    path: &str,
    differences: &mut Vec<String>,
) {
    match (expected, actual) {
        (Value::Object(expected), Value::Object(actual)) => {
            for (key, expected) in expected {
                let child = format!("{path}.{key}");
                match actual.get(key) {
                    Some(actual) => compare_json_subset(expected, actual, &child, differences),
                    None => differences.push(format!("{child}: missing from current result")),
                }
            }
        }
        (Value::Array(expected), Value::Array(actual)) => {
            if expected.len() != actual.len() {
                differences.push(format!(
                    "{path}: length {} != current length {}",
                    expected.len(),
                    actual.len()
                ));
            } else {
                for (index, (expected, actual)) in expected.iter().zip(actual).enumerate() {
                    compare_json_subset(expected, actual, &format!("{path}[{index}]"), differences);
                }
            }
        }
        (Value::Number(expected), Value::Number(actual)) => {
            let expected = expected.as_f64().unwrap_or(f64::NAN);
            let actual = actual.as_f64().unwrap_or(f64::NAN);
            if (expected - actual).abs() > 1e-9 {
                differences.push(format!("{path}: {expected} != current {actual}"));
            }
        }
        (Value::String(expected), Value::String(actual)) => {
            if expected != actual {
                differences.push(format!("{path}: {expected:?} != current {actual:?}"));
            }
        }
        (Value::Bool(expected), Value::Bool(actual)) => {
            if expected != actual {
                differences.push(format!("{path}: {expected} != current {actual}"));
            }
        }
        (Value::Null, Value::Null) => {}
        _ => differences.push(format!(
            "{path}: type differs (historical {expected}, current {actual})"
        )),
    }
}

fn compare_phase11_baseline(
    baseline: &ExperimentResult,
    historical_path: &Path,
    historical_name: &str,
) -> Result<BaselineReproduction> {
    let historical: Value = serde_json::from_slice(&fs::read(historical_path)?)?;
    let config = historical["configurations"]
        .as_array()
        .and_then(|configurations| {
            configurations
                .iter()
                .find(|configuration| configuration["configuration"]["id"] == "heading-128-0")
        })
        .ok_or("historical heading-128-0 configuration was not found")?;
    let mut differences = Vec::new();
    let mut compared_fields = Vec::new();
    let expected_scalars = json!({
        "passage_count": config["passage_count"],
        "document_count": config["document_count"],
        "average_passage_tokens": config["average_passage_tokens"],
        "average_passage_bytes": config["average_passage_bytes"],
        "passage_text_bytes": config["passage_text_bytes"],
        "metadata_json_bytes": config["metadata_json_bytes"],
        "embedding_bytes": config["embedding_bytes"],
        "semantic_index_json_bytes": config["semantic_index_json_bytes"],
    });
    let current_scalars = json!({
        "passage_count": baseline.passage_statistics.passage_count,
        "document_count": baseline.document_count,
        "average_passage_tokens": baseline.passage_statistics.average_passage_tokens,
        "average_passage_bytes": baseline.passage_statistics.average_passage_bytes,
        "passage_text_bytes": baseline.passage_statistics.passage_text_bytes,
        "metadata_json_bytes": baseline.passage_statistics.metadata_json_bytes,
        "embedding_bytes": baseline.passage_statistics.embedding_bytes,
        "semantic_index_json_bytes": baseline.passage_statistics.semantic_index_json_bytes,
    });
    compare_json_subset(
        &expected_scalars,
        &current_scalars,
        "passage_statistics",
        &mut differences,
    );
    compared_fields.push("config scalar fields".to_owned());
    compare_json_subset(
        &config["metrics"],
        &serde_json::to_value(&baseline.metrics)?,
        "metrics",
        &mut differences,
    );
    compared_fields.push("metrics".to_owned());
    let mut current_queries = HashMap::new();
    for query in &baseline.queries {
        current_queries.insert(query.id.as_str(), query);
    }
    if let Some(historical_queries) = config["queries"].as_array() {
        for historical_query in historical_queries {
            let id = historical_query["id"].as_str().unwrap_or("unknown");
            match current_queries.get(id) {
                Some(current) => {
                    compare_json_subset(
                        historical_query,
                        &serde_json::to_value(current)?,
                        &format!("queries.{id}"),
                        &mut differences,
                    );
                }
                None => differences.push(format!("queries.{id}: missing from current result")),
            }
        }
        compared_fields.push("queries".to_owned());
    }
    let difference_count = differences.len();
    differences.truncate(200);
    Ok(BaselineReproduction {
        historical_artifact: historical_name.to_owned(),
        historical_configuration: "heading-128-0".to_owned(),
        current_configuration: "A".to_owned(),
        matches: difference_count == 0,
        differences,
        difference_count,
        compared_fields,
        source_fingerprint: baseline.source_fingerprint.clone(),
        passage_count: baseline.passage_statistics.passage_count,
    })
}

fn peak_rss_kb() -> Option<u64> {
    fs::read_to_string("/proc/self/status")
        .ok()?
        .lines()
        .find_map(|line| {
            line.strip_prefix("VmHWM:")
                .and_then(|rest| rest.split_whitespace().next())
                .and_then(|value| value.parse::<u64>().ok())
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

fn environment(repo_root: &Path) -> Value {
    json!({
        "os": env::consts::OS,
        "architecture": env::consts::ARCH,
        "device": "cpu",
        "precision": "float32",
        "available_parallelism": std::thread::available_parallelism().map(|value| value.get()).ok(),
        "cpu_model": cpu_model(),
        "memory_total_kb": memory_total_kb(),
        "rustc_version": command_output("rustc", &["--version"], repo_root),
        "cargo_version": command_output("cargo", &["--version"], repo_root)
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

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

#[derive(Serialize, Default)]
struct MetricComparison {
    improved: Vec<String>,
    regressed: Vec<String>,
    unchanged: usize,
}

#[derive(Serialize, Default)]
struct DuplicateComparison {
    improved: Vec<String>,
    regressed: Vec<String>,
    unchanged: usize,
}

#[derive(Serialize, Default)]
struct MethodComparison {
    document_recall_at_5: MetricComparison,
    passage_recall_at_5: MetricComparison,
    passage_mrr_at_10: MetricComparison,
    procedural_complete_top5: MetricComparison,
    duplicate_documents_top5: DuplicateComparison,
    top_passage_changed: Vec<String>,
    identifier_correct: MetricComparison,
}

#[derive(Serialize, Default)]
struct ConfigComparison {
    methods: BTreeMap<String, MethodComparison>,
}

fn update_metric(
    comparison: &mut MetricComparison,
    query_id: &str,
    baseline: Option<f64>,
    candidate: Option<f64>,
) {
    let (Some(baseline), Some(candidate)) = (baseline, candidate) else {
        return;
    };
    if (candidate - baseline).abs() <= 1e-12 {
        comparison.unchanged += 1;
    } else if candidate > baseline {
        comparison.improved.push(query_id.to_owned());
    } else {
        comparison.regressed.push(query_id.to_owned());
    }
}

fn update_duplicate(
    comparison: &mut DuplicateComparison,
    query_id: &str,
    baseline: usize,
    candidate: usize,
) {
    if candidate == baseline {
        comparison.unchanged += 1;
    } else if candidate < baseline {
        comparison.improved.push(query_id.to_owned());
    } else {
        comparison.regressed.push(query_id.to_owned());
    }
}

fn identifier_correct(query: &QueryEvaluation) -> Option<bool> {
    match query.identifier_expectation.as_str() {
        "present" => {
            let info = query.hybrid.identifier.as_ref()?;
            Some(
                info.found == Some(true)
                    && query.identifiers.iter().all(|expected| {
                        info.identifiers
                            .iter()
                            .any(|actual| actual.eq_ignore_ascii_case(expected))
                    }),
            )
        }
        "absent" | "heading_only" => {
            Some(query.hybrid.identifier.as_ref().and_then(|info| info.found) == Some(false))
        }
        _ => None,
    }
}

fn comparison_summary(
    experiments: &[ExperimentResult],
) -> BTreeMap<String, BTreeMap<String, ConfigComparison>> {
    let mut report = BTreeMap::new();
    for collection in ["phase11", "contextual"] {
        let Some(baseline) = experiments
            .iter()
            .find(|result| result.collection_id == collection && result.experiment_id == "A")
        else {
            continue;
        };
        let mut configurations = BTreeMap::new();
        for candidate in experiments.iter().filter(|result| {
            result.collection_id == collection
                && result.scope == "primary"
                && result.experiment_id != "A"
        }) {
            let mut methods = BTreeMap::new();
            for method in METHODS {
                let mut comparison = MethodComparison::default();
                for (baseline_query, candidate_query) in
                    baseline.queries.iter().zip(&candidate.queries)
                {
                    let baseline_result = method_result(baseline_query, method);
                    let candidate_result = method_result(candidate_query, method);
                    update_metric(
                        &mut comparison.document_recall_at_5,
                        &baseline_query.id,
                        baseline_result.document.map(|metrics| metrics.recall_at_5),
                        candidate_result.document.map(|metrics| metrics.recall_at_5),
                    );
                    update_metric(
                        &mut comparison.passage_recall_at_5,
                        &baseline_query.id,
                        baseline_result.passage.map(|metrics| metrics.recall_at_5),
                        candidate_result.passage.map(|metrics| metrics.recall_at_5),
                    );
                    update_metric(
                        &mut comparison.passage_mrr_at_10,
                        &baseline_query.id,
                        baseline_result.passage.map(|metrics| metrics.mrr_at_10),
                        candidate_result.passage.map(|metrics| metrics.mrr_at_10),
                    );
                    update_metric(
                        &mut comparison.procedural_complete_top5,
                        &baseline_query.id,
                        baseline_result
                            .procedural
                            .map(|value| if value.complete_top5 { 1.0 } else { 0.0 }),
                        candidate_result.procedural.map(|value| {
                            if value.complete_top5 {
                                1.0
                            } else {
                                0.0
                            }
                        }),
                    );
                    update_duplicate(
                        &mut comparison.duplicate_documents_top5,
                        &baseline_query.id,
                        baseline_result.duplicate_documents_top5,
                        candidate_result.duplicate_documents_top5,
                    );
                    let baseline_top = baseline_result
                        .results
                        .first()
                        .map(|result| result.passage_id.as_str());
                    let candidate_top = candidate_result
                        .results
                        .first()
                        .map(|result| result.passage_id.as_str());
                    if baseline_top != candidate_top {
                        comparison
                            .top_passage_changed
                            .push(baseline_query.id.clone());
                    }
                }
                if method == "hybrid" {
                    for (baseline_query, candidate_query) in
                        baseline.queries.iter().zip(&candidate.queries)
                    {
                        update_metric(
                            &mut comparison.identifier_correct,
                            &baseline_query.id,
                            identifier_correct(baseline_query)
                                .map(|value| if value { 1.0 } else { 0.0 }),
                            identifier_correct(candidate_query)
                                .map(|value| if value { 1.0 } else { 0.0 }),
                        );
                    }
                }
                methods.insert(method.to_owned(), comparison);
            }
            configurations.insert(
                candidate.experiment_id.to_owned(),
                ConfigComparison { methods },
            );
        }
        report.insert(collection.to_owned(), configurations);
    }
    report
}
