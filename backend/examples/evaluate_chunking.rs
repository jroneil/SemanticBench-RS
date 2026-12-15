//! Evaluate fixed-token and heading-aware directory chunking configurations.
//!
//! The harness uses one small labeled synthetic documentation collection, one
//! embedding model, one query set and the existing semantic, BM25 and hybrid
//! retrieval code. Only the chunking strategy, token budget and overlap vary.
use semanticbench::{
    bm25,
    chunking::{markdown_heading_paths, ChunkingStrategy, DirectoryChunkConfig},
    hybrid::{self, HybridIndex, IdentifierInfo},
    search::{Corpus, Hit as SemanticHit, Index as SemanticIndex, PassageMetadata},
    source::load_directory,
    Embedder, Result, MODEL, REVISION,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    env, fs, io,
    path::PathBuf,
    time::Instant,
};

const TOP_K: usize = 10;
const LATENCY_REPETITIONS: usize = 5;
const METHODS: [&str; 3] = ["semantic", "bm25", "hybrid"];

const REQUIRED_CATEGORIES: [&str; 7] = [
    "conceptual",
    "procedure",
    "section_context",
    "exact_identifier",
    "mixed_identifier",
    "nonexistent_identifier",
    "unrelated",
];

#[derive(Debug, Deserialize)]
struct QuerySet {
    dataset_id: String,
    description: String,
    labeling: String,
    queries: Vec<Query>,
}

#[derive(Debug, Deserialize)]
struct Query {
    id: String,
    text: String,
    category: String,
    relevant_document_ids: Vec<String>,
    relevant_sections: Vec<RelevantSection>,
    identifier_expectation: String,
    identifiers: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
struct RelevantSection {
    document_id: String,
    heading_path: Vec<String>,
}

#[derive(Clone, Copy)]
struct Experiment {
    id: &'static str,
    strategy: ChunkingStrategy,
    requested_max_tokens: usize,
    max_tokens: usize,
    overlap: usize,
    note: Option<&'static str>,
}

const EXPERIMENTS: [Experiment; 5] = [
    Experiment {
        id: "fixed-128-0",
        strategy: ChunkingStrategy::Fixed,
        requested_max_tokens: 128,
        max_tokens: 128,
        overlap: 0,
        note: None,
    },
    Experiment {
        id: "fixed-128-16",
        strategy: ChunkingStrategy::Fixed,
        requested_max_tokens: 128,
        max_tokens: 128,
        overlap: 16,
        note: None,
    },
    Experiment {
        id: "heading-128-0",
        strategy: ChunkingStrategy::Heading,
        requested_max_tokens: 128,
        max_tokens: 128,
        overlap: 0,
        note: None,
    },
    Experiment {
        id: "heading-128-16",
        strategy: ChunkingStrategy::Heading,
        requested_max_tokens: 128,
        max_tokens: 128,
        overlap: 16,
        note: None,
    },
    Experiment {
        id: "heading-254-32",
        strategy: ChunkingStrategy::Heading,
        requested_max_tokens: 256,
        max_tokens: 254,
        overlap: 32,
        note: Some(
            "Requested 256-token target reduced to 254 content tokens because the model input limit is 256 tokens including two special tokens.",
        ),
    },
];

#[derive(Debug, Serialize)]
struct Configuration {
    id: &'static str,
    strategy: String,
    requested_max_tokens: usize,
    max_tokens: usize,
    overlap: usize,
    note: Option<&'static str>,
}

#[derive(Clone, Debug, Serialize, Default)]
struct Latency {
    median_ms: f64,
    p95_ms: f64,
    min_ms: f64,
    max_ms: f64,
    samples: usize,
}

#[derive(Clone, Copy, Debug, Serialize, Default)]
struct RelevanceMetrics {
    recall_at_1: f64,
    recall_at_3: f64,
    recall_at_5: f64,
    mrr_at_10: f64,
}

#[derive(Clone, Debug, Serialize)]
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
}

#[derive(Debug, Serialize)]
struct QueryMethodResult {
    returned_count: usize,
    results: Vec<RankedResult>,
    document: Option<RelevanceMetrics>,
    passage: Option<RelevanceMetrics>,
    duplicate_documents_top5: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    identifier: Option<IdentifierInfo>,
}

#[derive(Debug, Serialize)]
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
}

#[derive(Debug, Serialize, Default)]
struct DuplicateSummary {
    total_duplicate_occurrences: usize,
    queries_with_duplicates: usize,
    queries_with_results: usize,
    mean_per_query: f64,
    mean_per_query_with_results: f64,
}

#[derive(Debug, Serialize, Default)]
struct IdentifierSummary {
    evaluated_queries: usize,
    present_queries: usize,
    absent_queries: usize,
    none_queries: usize,
    correct_queries: usize,
    accuracy: Option<f64>,
    false_positives: usize,
    false_negatives: usize,
    absent_identifier_extraction_failures: usize,
    unexpected_identifier_detections: usize,
    hybrid_identifier_mismatch_results: usize,
    hybrid_identifier_results_outside_labeled_sections: usize,
}

#[derive(Debug, Serialize)]
struct MethodAggregate {
    queries: usize,
    answerable_document_queries: usize,
    answerable_passage_queries: usize,
    document: Option<RelevanceMetrics>,
    passage: Option<RelevanceMetrics>,
    duplicate_documents_top5: DuplicateSummary,
    identifier: Option<IdentifierSummary>,
}

#[derive(Debug, Serialize)]
struct Metrics {
    overall: BTreeMap<String, MethodAggregate>,
    by_category: BTreeMap<String, BTreeMap<String, MethodAggregate>>,
}

#[derive(Debug, Serialize)]
struct ConfigurationResult {
    configuration: Configuration,
    document_count: usize,
    passage_count: usize,
    average_passage_tokens: f64,
    average_passage_bytes: f64,
    passage_text_bytes: usize,
    embedding_bytes: usize,
    metadata_json_bytes: usize,
    estimated_passage_payload_bytes: usize,
    semantic_index_json_bytes: usize,
    index_build_ms: f64,
    latency_ms: BTreeMap<String, Latency>,
    metrics: Metrics,
    queries: Vec<QueryEvaluation>,
}

#[derive(Debug, Serialize)]
struct Report {
    description: String,
    dataset_id: String,
    query_set_description: String,
    labeling: String,
    query_count: usize,
    model: String,
    revision: String,
    dimensions: usize,
    environment: serde_json::Value,
    top_k: usize,
    latency_repetitions: usize,
    corpus_load_ms: f64,
    model_load_ms: f64,
    configurations: Vec<ConfigurationResult>,
}

fn error(message: impl Into<String>) -> Box<dyn std::error::Error + Send + Sync> {
    io::Error::new(io::ErrorKind::InvalidInput, message.into()).into()
}

fn millis(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

fn summarize_latency(samples: &[f64]) -> Latency {
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let count = sorted.len();
    let median_ms = if count == 0 {
        0.0
    } else if count % 2 == 1 {
        sorted[count / 2]
    } else {
        (sorted[count / 2 - 1] + sorted[count / 2]) / 2.0
    };
    let p95_index = if count == 0 {
        0
    } else {
        (count as f64 * 0.95).ceil() as usize - 1
    };
    Latency {
        median_ms,
        p95_ms: if count == 0 {
            0.0
        } else {
            sorted[p95_index.min(count - 1)]
        },
        min_ms: sorted.first().copied().unwrap_or(0.0),
        max_ms: sorted.last().copied().unwrap_or(0.0),
        samples: count,
    }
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
    }
}

fn semantic_results(hits: &[SemanticHit<'_>], query: &Query) -> Vec<RankedResult> {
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

fn method_query_result(
    query: &Query,
    results: Vec<RankedResult>,
    identifier: Option<IdentifierInfo>,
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
    let duplicates_top5 = duplicate_documents_top5(&results);
    QueryMethodResult {
        returned_count: results.len(),
        results,
        document,
        passage,
        duplicate_documents_top5: duplicates_top5,
        identifier,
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
        let result = method_result(query, method);
        summary.total_duplicate_occurrences += result.duplicate_documents_top5;
        if result.duplicate_documents_top5 > 0 {
            summary.queries_with_duplicates += 1;
        }
        if result.returned_count > 0 {
            summary.queries_with_results += 1;
        }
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

fn aggregate(queries: &[&QueryEvaluation], method: &str) -> MethodAggregate {
    let mut document_sum = RelevanceMetrics::default();
    let mut passage_sum = RelevanceMetrics::default();
    let mut answerable_document_queries = 0usize;
    let mut answerable_passage_queries = 0usize;
    for query in queries {
        let result = method_result(query, method);
        if let Some(metrics) = result.document {
            add_metrics(&mut document_sum, metrics);
            answerable_document_queries += 1;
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
    }
}

fn validate_query_set(query_set: &QuerySet, corpus: &Corpus) -> Result<()> {
    if query_set.dataset_id != corpus.dataset_id {
        return Err(error("query set and corpus dataset IDs differ"));
    }
    if query_set.queries.len() < 20 || query_set.queries.len() > 30 {
        return Err(error("query set must contain 20 to 30 queries"));
    }
    let documents = corpus
        .documents
        .iter()
        .map(|document| (document.id.as_str(), document))
        .collect::<HashMap<_, _>>();
    let headings = corpus
        .documents
        .iter()
        .map(|document| {
            let paths = if document
                .metadata
                .as_ref()
                .is_some_and(|metadata| metadata.extension.eq_ignore_ascii_case("md"))
            {
                markdown_heading_paths(&document.text)
            } else {
                Vec::new()
            };
            let paths = paths.into_iter().collect::<BTreeSet<_>>();
            (document.id.as_str(), paths)
        })
        .collect::<HashMap<_, _>>();
    let mut query_ids = BTreeSet::new();
    let mut categories = BTreeSet::new();
    for query in &query_set.queries {
        if !query_ids.insert(query.id.as_str()) {
            return Err(error(format!("duplicate query id: {}", query.id)));
        }
        if !REQUIRED_CATEGORIES.contains(&query.category.as_str()) {
            return Err(error(format!(
                "unknown query category '{}' in {}",
                query.category, query.id
            )));
        }
        categories.insert(query.category.as_str());
        for document_id in &query.relevant_document_ids {
            if !documents.contains_key(document_id.as_str()) {
                return Err(error(format!(
                    "{} references unknown document {}",
                    query.id, document_id
                )));
            }
        }
        for section in &query.relevant_sections {
            if !documents.contains_key(section.document_id.as_str()) {
                return Err(error(format!(
                    "{} references unknown section document {}",
                    query.id, section.document_id
                )));
            }
            if !query
                .relevant_document_ids
                .iter()
                .any(|document_id| document_id == &section.document_id)
            {
                return Err(error(format!(
                    "{} section document {} is absent from relevant_document_ids",
                    query.id, section.document_id
                )));
            }
            if !headings
                .get(section.document_id.as_str())
                .is_some_and(|paths| paths.contains(&section.heading_path))
            {
                return Err(error(format!(
                    "{} references unknown heading path {:?} in {}",
                    query.id, section.heading_path, section.document_id
                )));
            }
        }
        let document_ids = query
            .relevant_document_ids
            .iter()
            .map(String::as_str)
            .collect::<BTreeSet<_>>();
        let section_documents = query
            .relevant_sections
            .iter()
            .map(|section| section.document_id.as_str())
            .collect::<BTreeSet<_>>();
        if document_ids != section_documents {
            return Err(error(format!(
                "{} relevant documents and relevant sections disagree",
                query.id
            )));
        }
        match query.category.as_str() {
            "unrelated" => {
                if !query.relevant_document_ids.is_empty()
                    || !query.relevant_sections.is_empty()
                    || query.identifier_expectation != "none"
                    || !query.identifiers.is_empty()
                {
                    return Err(error(format!(
                        "{} is unrelated and must not have labels or identifiers",
                        query.id
                    )));
                }
            }
            "nonexistent_identifier" => {
                if !query.relevant_document_ids.is_empty()
                    || !query.relevant_sections.is_empty()
                    || query.identifier_expectation != "absent"
                {
                    return Err(error(format!(
                        "{} must be absent and have no relevant documents",
                        query.id
                    )));
                }
            }
            "exact_identifier" | "mixed_identifier" => {
                if query.identifier_expectation != "present"
                    || query.relevant_document_ids.is_empty()
                    || query.relevant_sections.is_empty()
                {
                    return Err(error(format!(
                        "{} must be present and have relevant sections",
                        query.id
                    )));
                }
            }
            "conceptual" | "procedure" | "section_context"
                if query.identifier_expectation != "none"
                    || query.relevant_document_ids.is_empty()
                    || query.relevant_sections.is_empty() =>
            {
                return Err(error(format!(
                    "{} must be non-identifier and have relevant sections",
                    query.id
                )));
            }
            _ => {}
        }
        let extracted = hybrid::extract_identifiers(&query.text)
            .into_iter()
            .map(|identifier| identifier.to_ascii_uppercase())
            .collect::<BTreeSet<_>>();
        let expected = query
            .identifiers
            .iter()
            .map(|identifier| identifier.to_ascii_uppercase())
            .collect::<BTreeSet<_>>();
        if extracted != expected {
            return Err(error(format!(
                "{} identifier labels {:?} differ from query identifiers {:?}",
                query.id, expected, extracted
            )));
        }
        if query.identifier_expectation == "none" && !query.identifiers.is_empty() {
            return Err(error(format!(
                "{} has identifiers but expectation none",
                query.id
            )));
        }
        if query.identifier_expectation != "none" && query.identifiers.is_empty() {
            return Err(error(format!(
                "{} has expectation {} but no identifiers",
                query.id, query.identifier_expectation
            )));
        }
    }
    for category in REQUIRED_CATEGORIES {
        if !categories.contains(category) {
            return Err(error(format!(
                "query set does not cover category '{category}'"
            )));
        }
    }
    Ok(())
}

fn evaluate_configuration(
    model: &Embedder,
    corpus: &Corpus,
    fingerprint: &str,
    query_set: &QuerySet,
    experiment: Experiment,
) -> Result<ConfigurationResult> {
    let chunk_config = DirectoryChunkConfig {
        strategy: experiment.strategy,
        max_tokens: experiment.max_tokens,
        overlap: experiment.overlap,
    };
    chunk_config.validate()?;
    let build_start = Instant::now();
    let semantic =
        SemanticIndex::build_directory(model, corpus, fingerprint.to_owned(), chunk_config)?;
    let bm25_index = bm25::Index::build_from_passages(
        &corpus.dataset_id,
        fingerprint,
        corpus.documents.len(),
        &semantic.passages,
        bm25::Parameters::default(),
    )?;
    let hybrid_index = HybridIndex::build(&semantic);
    let index_build_ms = millis(build_start);
    if semantic.passages.len() != bm25_index.passages.len() {
        return Err(error("semantic and BM25 passage counts differ"));
    }
    for (semantic_passage, lexical_passage) in semantic.passages.iter().zip(&bm25_index.passages) {
        if semantic_passage.passage_id != lexical_passage.passage_id
            || semantic_passage.document_id != lexical_passage.document_id
            || semantic_passage.text != lexical_passage.text
        {
            return Err(error("semantic and BM25 passages are not aligned"));
        }
    }

    let passage_count = semantic.passages.len();
    let mut token_sum = 0usize;
    let mut passage_text_bytes = 0usize;
    let mut metadata_json_bytes = 0usize;
    for passage in &semantic.passages {
        if let Some(metadata) = &passage.metadata {
            token_sum += metadata.token_count;
            metadata_json_bytes += serde_json::to_vec(metadata)?.len();
        }
        passage_text_bytes += passage.text.len();
    }
    let embedding_bytes = passage_count.saturating_mul(384 * std::mem::size_of::<f32>());
    let estimated_passage_payload_bytes =
        passage_text_bytes + embedding_bytes + metadata_json_bytes;
    let semantic_index_json_bytes = serde_json::to_vec(&semantic)?.len();
    let average_passage_tokens = if passage_count == 0 {
        0.0
    } else {
        token_sum as f64 / passage_count as f64
    };
    let average_passage_bytes = if passage_count == 0 {
        0.0
    } else {
        passage_text_bytes as f64 / passage_count as f64
    };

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
    let mut semantic_latencies = Vec::new();
    let mut bm25_latencies = Vec::new();
    let mut hybrid_latencies = Vec::new();
    let mut query_evaluations = Vec::with_capacity(query_set.queries.len());
    for query in &query_set.queries {
        let semantic_hits = semantic.search(model, &query.text, TOP_K)?;
        let semantic_ranked = semantic_results(&semantic_hits, query);
        for _ in 0..LATENCY_REPETITIONS {
            let start = Instant::now();
            let hits = semantic.search(model, &query.text, TOP_K)?;
            semantic_latencies.push(millis(start));
            std::hint::black_box(hits.len());
        }

        let bm25_hits = bm25_index.search(&query.text, TOP_K)?;
        let bm25_ranked = bm25_results(&bm25_hits, query, &metadata_by_passage);
        for _ in 0..LATENCY_REPETITIONS {
            let start = Instant::now();
            let hits = bm25_index.search(&query.text, TOP_K)?;
            bm25_latencies.push(millis(start));
            std::hint::black_box(hits.len());
        }

        let hybrid_outcome = hybrid::search(
            &semantic,
            &bm25_index,
            &hybrid_index,
            model,
            &query.text,
            TOP_K,
        )?;
        let identifier = hybrid_outcome.identifier.clone();
        let hybrid_ranked = hybrid_results(&hybrid_outcome, query);
        for _ in 0..LATENCY_REPETITIONS {
            let start = Instant::now();
            let outcome = hybrid::search(
                &semantic,
                &bm25_index,
                &hybrid_index,
                model,
                &query.text,
                TOP_K,
            )?;
            hybrid_latencies.push(millis(start));
            std::hint::black_box(outcome.results.len());
        }

        let semantic_result = method_query_result(query, semantic_ranked, None);
        let bm25_result = method_query_result(query, bm25_ranked, None);
        let hybrid_result = method_query_result(query, hybrid_ranked, Some(identifier));
        query_evaluations.push(QueryEvaluation {
            id: query.id.clone(),
            text: query.text.clone(),
            category: query.category.clone(),
            answerable_document: !query.relevant_document_ids.is_empty(),
            answerable_passage: !query.relevant_sections.is_empty(),
            identifier_expectation: query.identifier_expectation.clone(),
            identifiers: query.identifiers.clone(),
            semantic: semantic_result,
            bm25: bm25_result,
            hybrid: hybrid_result,
        });
    }
    let latency_ms = BTreeMap::from([
        (
            "semantic".to_owned(),
            summarize_latency(&semantic_latencies),
        ),
        ("bm25".to_owned(), summarize_latency(&bm25_latencies)),
        ("hybrid".to_owned(), summarize_latency(&hybrid_latencies)),
    ]);
    let all_queries = query_evaluations.iter().collect::<Vec<_>>();
    let overall = METHODS
        .iter()
        .map(|method| ((*method).to_owned(), aggregate(&all_queries, method)))
        .collect::<BTreeMap<_, _>>();
    let mut queries_by_category: BTreeMap<String, Vec<&QueryEvaluation>> = BTreeMap::new();
    for query in &query_evaluations {
        queries_by_category
            .entry(query.category.clone())
            .or_default()
            .push(query);
    }
    let by_category = queries_by_category
        .into_iter()
        .map(|(category, queries)| {
            let methods = METHODS
                .iter()
                .map(|method| ((*method).to_owned(), aggregate(&queries, method)))
                .collect::<BTreeMap<_, _>>();
            (category, methods)
        })
        .collect::<BTreeMap<_, _>>();
    Ok(ConfigurationResult {
        configuration: Configuration {
            id: experiment.id,
            strategy: experiment.strategy.to_string(),
            requested_max_tokens: experiment.requested_max_tokens,
            max_tokens: experiment.max_tokens,
            overlap: experiment.overlap,
            note: experiment.note,
        },
        document_count: corpus.documents.len(),
        passage_count,
        average_passage_tokens,
        average_passage_bytes,
        passage_text_bytes,
        embedding_bytes,
        metadata_json_bytes,
        estimated_passage_payload_bytes,
        semantic_index_json_bytes,
        index_build_ms,
        latency_ms,
        metrics: Metrics {
            overall,
            by_category,
        },
        queries: query_evaluations,
    })
}

fn print_summary(result: &ConfigurationResult) {
    println!(
        "\n=== {} ({}, requested {}, actual {} / overlap {}) ===",
        result.configuration.id,
        result.configuration.strategy,
        result.configuration.requested_max_tokens,
        result.configuration.max_tokens,
        result.configuration.overlap
    );
    println!(
        "documents {}; passages {}; avg tokens {:.1}; avg bytes {:.1}; index build {:.1} ms",
        result.document_count,
        result.passage_count,
        result.average_passage_tokens,
        result.average_passage_bytes,
        result.index_build_ms
    );
    for method in METHODS {
        let metrics = &result.metrics.overall[method];
        let document = metrics.document;
        let passage = metrics.passage;
        let latency = &result.latency_ms[method];
        println!(
            "  {method}: doc R@1/3/5 {:.3}/{:.3}/{:.3} MRR {:.3}; passage R@1/3/5 {:.3}/{:.3}/{:.3} MRR {:.3}; duplicate top5 mean {:.2}; latency median {:.2} ms p95 {:.2} ms",
            document.map_or(0.0, |value| value.recall_at_1),
            document.map_or(0.0, |value| value.recall_at_3),
            document.map_or(0.0, |value| value.recall_at_5),
            document.map_or(0.0, |value| value.mrr_at_10),
            passage.map_or(0.0, |value| value.recall_at_1),
            passage.map_or(0.0, |value| value.recall_at_3),
            passage.map_or(0.0, |value| value.recall_at_5),
            passage.map_or(0.0, |value| value.mrr_at_10),
            metrics.duplicate_documents_top5.mean_per_query,
            latency.median_ms,
            latency.p95_ms
        );
    }
    if let Some(identifier) = result
        .metrics
        .overall
        .get("hybrid")
        .and_then(|metrics| metrics.identifier.as_ref())
    {
        println!(
            "  hybrid identifiers: accuracy {:?}; false positives {}; false negatives {}",
            identifier.accuracy, identifier.false_positives, identifier.false_negatives
        );
    }
}

fn main() -> Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let corpus_root = root.join("../datasets/chunking/docs");
    let query_path = root.join("../datasets/chunking/queries.json");
    let output_path = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("../benchmarks/chapter-11-chunking.json"));

    let query_set: QuerySet = serde_json::from_slice(&fs::read(&query_path)?)?;
    let corpus_start = Instant::now();
    let loaded = load_directory(&corpus_root, Some(query_set.dataset_id.as_str()), &[])?;
    let corpus_load_ms = millis(corpus_start);
    validate_query_set(&query_set, &loaded.corpus)?;
    let model_start = Instant::now();
    let model = Embedder::load()?;
    let model_load_ms = millis(model_start);

    let mut configurations = Vec::with_capacity(EXPERIMENTS.len());
    for experiment in EXPERIMENTS {
        let result = evaluate_configuration(
            &model,
            &loaded.corpus,
            &loaded.fingerprint,
            &query_set,
            experiment,
        )?;
        print_summary(&result);
        configurations.push(result);
    }

    let report = Report {
        description: "Controlled directory-chunking comparison on the labeled Larkspur Works synthetic documentation collection."
            .to_owned(),
        dataset_id: query_set.dataset_id.clone(),
        query_set_description: query_set.description.clone(),
        labeling: query_set.labeling.clone(),
        query_count: query_set.queries.len(),
        model: MODEL.to_owned(),
        revision: REVISION.to_owned(),
        dimensions: 384,
        environment: json!({
            "architecture": env::consts::ARCH,
            "os": env::consts::OS,
            "device": "cpu",
            "precision": "float32",
            "execution": "single process, sequential queries, release build",
        }),
        top_k: TOP_K,
        latency_repetitions: LATENCY_REPETITIONS,
        corpus_load_ms,
        model_load_ms,
        configurations,
    };
    if let Some(parent) = output_path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    fs::write(
        &output_path,
        format!("{}\n", serde_json::to_string_pretty(&report)?),
    )?;
    println!("\nreport: {}", output_path.display());
    Ok(())
}
