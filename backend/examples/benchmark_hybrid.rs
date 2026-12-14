use semanticbench::{
    bm25,
    hybrid::{self, HybridIndex, IdentifierInfo},
    search::{self, ChunkConfig, Index as SemanticIndex},
    Embedder, Result, MODEL, REVISION,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs, io,
    path::PathBuf,
    time::Instant,
};

const TOP_K: usize = 10;
const ITERATIONS: usize = 10;

#[derive(Deserialize)]
struct QuerySet {
    dataset_id: String,
    description: String,
    queries: Vec<Query>,
}

#[derive(Clone, Deserialize)]
struct Query {
    id: String,
    text: String,
    category: String,
    relevant_document_ids: Vec<String>,
    identifier_expectation: String,
}

#[derive(Clone, Serialize)]
struct Ranking {
    rank: usize,
    document_id: String,
    passage_id: String,
    title: String,
    score: f64,
}

#[derive(Serialize)]
struct LinearResult {
    rankings: Vec<Ranking>,
    latency_ms: Latency,
}

#[derive(Serialize)]
struct HybridResult {
    rankings: Vec<hybrid::Hit>,
    identifier: IdentifierInfo,
    latency_ms: Latency,
}

#[derive(Serialize)]
struct QueryResult {
    id: String,
    query: String,
    category: String,
    relevant_document_ids: Vec<String>,
    identifier_expectation: String,
    semantic: LinearResult,
    bm25: LinearResult,
    hybrid: HybridResult,
}

#[derive(Clone, Serialize)]
struct Latency {
    median_ms: f64,
    p95_ms: f64,
    min_ms: f64,
    max_ms: f64,
    samples: usize,
}

#[derive(Clone)]
struct QueryMetric {
    recall_at_1: f64,
    recall_at_3: f64,
    recall_at_5: f64,
    reciprocal_rank: f64,
}

#[derive(Serialize)]
struct MetricSummary {
    answerable_queries: usize,
    recall_at_1: Option<f64>,
    recall_at_3: Option<f64>,
    recall_at_5: Option<f64>,
    mrr_at_10: Option<f64>,
}

fn millis(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

fn summarize_latency(samples: &[f64]) -> Latency {
    let mut sorted = samples.to_vec();
    sorted.sort_by(f64::total_cmp);
    let samples = sorted.len();
    let median_ms = if samples == 0 {
        0.0
    } else if samples % 2 == 1 {
        sorted[samples / 2]
    } else {
        (sorted[samples / 2 - 1] + sorted[samples / 2]) / 2.0
    };
    let p95_index = if samples == 0 {
        0
    } else {
        (samples as f64 * 0.95).ceil() as usize - 1
    };
    Latency {
        median_ms,
        p95_ms: if samples == 0 {
            0.0
        } else {
            sorted[p95_index.min(samples - 1)]
        },
        min_ms: sorted.first().copied().unwrap_or(0.0),
        max_ms: sorted.last().copied().unwrap_or(0.0),
        samples,
    }
}

fn unique_documents(ids: impl Iterator<Item = String>) -> Vec<String> {
    let mut seen = BTreeSet::new();
    ids.filter(|id| seen.insert(id.clone())).collect()
}

fn evaluate(ranked: &[String], relevant: &[String]) -> Option<QueryMetric> {
    if relevant.is_empty() {
        return None;
    }
    let recall_at = |depth: usize| {
        let hits = relevant
            .iter()
            .filter(|id| ranked.iter().take(depth).any(|seen| seen == *id))
            .count();
        hits as f64 / relevant.len() as f64
    };
    let reciprocal_rank = ranked
        .iter()
        .take(10)
        .position(|id| relevant.contains(id))
        .map(|position| 1.0 / (position + 1) as f64)
        .unwrap_or(0.0);
    Some(QueryMetric {
        recall_at_1: recall_at(1),
        recall_at_3: recall_at(3),
        recall_at_5: recall_at(5),
        reciprocal_rank,
    })
}

fn summarize_metrics(values: &[QueryMetric]) -> MetricSummary {
    if values.is_empty() {
        return MetricSummary {
            answerable_queries: 0,
            recall_at_1: None,
            recall_at_3: None,
            recall_at_5: None,
            mrr_at_10: None,
        };
    }
    let mean = |values: &[QueryMetric], metric: fn(&QueryMetric) -> f64| {
        values.iter().map(metric).sum::<f64>() / values.len() as f64
    };
    MetricSummary {
        answerable_queries: values.len(),
        recall_at_1: Some(mean(values, |metric| metric.recall_at_1)),
        recall_at_3: Some(mean(values, |metric| metric.recall_at_3)),
        recall_at_5: Some(mean(values, |metric| metric.recall_at_5)),
        mrr_at_10: Some(mean(values, |metric| metric.reciprocal_rank)),
    }
}

fn top1_relevant(result: &QueryResult, method: &str) -> bool {
    let top = match method {
        "semantic" => result.semantic.rankings.first().map(|hit| &hit.document_id),
        "bm25" => result.bm25.rankings.first().map(|hit| &hit.document_id),
        "hybrid" => result.hybrid.rankings.first().map(|hit| &hit.document_id),
        _ => None,
    };
    top.is_some_and(|id| result.relevant_document_ids.contains(id))
}

fn any_results(result: &QueryResult, method: &str) -> bool {
    match method {
        "semantic" => !result.semantic.rankings.is_empty(),
        "bm25" => !result.bm25.rankings.is_empty(),
        "hybrid" => !result.hybrid.rankings.is_empty(),
        _ => false,
    }
}

fn main() -> Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let corpus_path = root.join("../datasets/manufacturing/documents.json");
    let query_path = root.join("../datasets/manufacturing/chapter-09-queries.json");
    let semantic_path = root.join("indexes/manufacturing-v1.json");
    let bm25_path = root.join("indexes/manufacturing-bm25-v1.json");
    let output_path = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("../benchmarks/chapter-09-comparison.json"));

    let query_set: QuerySet = serde_json::from_slice(&fs::read(&query_path)?)?;
    let setup_start = Instant::now();
    let (corpus, fingerprint) = search::load_corpus(&corpus_path)?;
    if query_set.dataset_id != corpus.dataset_id {
        return Err(io::Error::other("query set and corpus dataset IDs differ").into());
    }
    let model_start = Instant::now();
    let model = Embedder::load()?;
    let model_load_ms = millis(model_start);
    let index_start = Instant::now();
    let semantic: SemanticIndex = search::Index::load(
        &semantic_path,
        &corpus,
        &fingerprint,
        ChunkConfig {
            max_tokens: 128,
            overlap: 16,
        },
        &model.tokenizer(),
    )?;
    let bm25 = bm25::Index::load(
        &bm25_path,
        &corpus,
        &fingerprint,
        bm25::Parameters::default(),
    )?;
    let hybrid_index = HybridIndex::build(&semantic);
    let index_load_ms = millis(index_start);
    let setup_ms = millis(setup_start);

    let warmup = "calibration failure";
    let _ = semantic.search(&model, warmup, TOP_K)?;
    let _ = bm25.search(warmup, TOP_K)?;
    let _ = hybrid::search(&semantic, &bm25, &hybrid_index, &model, warmup, TOP_K)?;

    let mut results = Vec::with_capacity(query_set.queries.len());
    let mut semantic_latencies = Vec::new();
    let mut bm25_latencies = Vec::new();
    let mut hybrid_latencies = Vec::new();
    let mut semantic_metrics: BTreeMap<String, Vec<QueryMetric>> = BTreeMap::new();
    let mut category_metrics: BTreeMap<String, BTreeMap<String, Vec<QueryMetric>>> =
        BTreeMap::new();

    for query in &query_set.queries {
        let mut semantic_samples = Vec::with_capacity(ITERATIONS);
        let mut semantic_hits = Vec::new();
        for _ in 0..ITERATIONS {
            let start = Instant::now();
            semantic_hits = semantic.search(&model, &query.text, TOP_K)?;
            semantic_samples.push(millis(start));
        }
        let semantic_rankings = semantic_hits
            .iter()
            .enumerate()
            .map(|(index, hit)| Ranking {
                rank: index + 1,
                document_id: hit.passage.document_id.clone(),
                passage_id: hit.passage.passage_id.clone(),
                title: hit.passage.title.clone(),
                score: f64::from(hit.score),
            })
            .collect::<Vec<_>>();

        let mut bm25_samples = Vec::with_capacity(ITERATIONS);
        let mut bm25_hits = Vec::new();
        for _ in 0..ITERATIONS {
            let start = Instant::now();
            bm25_hits = bm25.search(&query.text, TOP_K)?;
            bm25_samples.push(millis(start));
        }
        let bm25_rankings = bm25_hits
            .iter()
            .enumerate()
            .map(|(index, hit)| Ranking {
                rank: index + 1,
                document_id: hit.passage.document_id.clone(),
                passage_id: hit.passage.passage_id.clone(),
                title: hit.passage.title.clone(),
                score: hit.score,
            })
            .collect::<Vec<_>>();

        let mut hybrid_samples = Vec::with_capacity(ITERATIONS);
        let mut hybrid_outcome = None;
        for _ in 0..ITERATIONS {
            let start = Instant::now();
            let outcome =
                hybrid::search(&semantic, &bm25, &hybrid_index, &model, &query.text, TOP_K)?;
            hybrid_samples.push(millis(start));
            hybrid_outcome = Some(outcome);
        }
        let hybrid_outcome = hybrid_outcome.expect("at least one hybrid iteration");
        let hybrid_rankings = hybrid_outcome.results;

        let result = QueryResult {
            id: query.id.clone(),
            query: query.text.clone(),
            category: query.category.clone(),
            relevant_document_ids: query.relevant_document_ids.clone(),
            identifier_expectation: query.identifier_expectation.clone(),
            semantic: LinearResult {
                rankings: semantic_rankings,
                latency_ms: summarize_latency(&semantic_samples),
            },
            bm25: LinearResult {
                rankings: bm25_rankings,
                latency_ms: summarize_latency(&bm25_samples),
            },
            hybrid: HybridResult {
                rankings: hybrid_rankings,
                identifier: hybrid_outcome.identifier.clone(),
                latency_ms: summarize_latency(&hybrid_samples),
            },
        };

        let semantic_documents = unique_documents(
            result
                .semantic
                .rankings
                .iter()
                .map(|hit| hit.document_id.clone()),
        );
        let bm25_documents = unique_documents(
            result
                .bm25
                .rankings
                .iter()
                .map(|hit| hit.document_id.clone()),
        );
        let hybrid_documents = unique_documents(
            result
                .hybrid
                .rankings
                .iter()
                .map(|hit| hit.document_id.clone()),
        );
        for (method, ranked) in [
            ("semantic", &semantic_documents),
            ("bm25", &bm25_documents),
            ("hybrid", &hybrid_documents),
        ] {
            if let Some(metric) = evaluate(ranked, &query.relevant_document_ids) {
                semantic_metrics
                    .entry(method.to_owned())
                    .or_default()
                    .push(metric.clone());
                category_metrics
                    .entry(query.category.clone())
                    .or_default()
                    .entry(method.to_owned())
                    .or_default()
                    .push(metric);
            }
        }
        semantic_latencies.extend_from_slice(&semantic_samples);
        bm25_latencies.extend_from_slice(&bm25_samples);
        hybrid_latencies.extend_from_slice(&hybrid_samples);
        results.push(result);
    }

    let overall = ["semantic", "bm25", "hybrid"]
        .into_iter()
        .map(|method| {
            (
                method.to_owned(),
                summarize_metrics(
                    semantic_metrics
                        .get(method)
                        .map(Vec::as_slice)
                        .unwrap_or(&[]),
                ),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let by_category = category_metrics
        .iter()
        .map(|(category, methods)| {
            let metrics = methods
                .iter()
                .map(|(method, values)| (method.clone(), summarize_metrics(values)))
                .collect::<BTreeMap<_, _>>();
            (category.clone(), metrics)
        })
        .collect::<BTreeMap<_, _>>();

    let match_results = results
        .iter()
        .filter(|result| result.identifier_expectation == "match")
        .collect::<Vec<_>>();
    let missing_results = results
        .iter()
        .filter(|result| result.identifier_expectation == "not_found")
        .collect::<Vec<_>>();
    let unrelated_results = results
        .iter()
        .filter(|result| result.category == "unrelated")
        .collect::<Vec<_>>();
    let rate = |count: usize, total: usize| {
        if total == 0 {
            None
        } else {
            Some(count as f64 / total as f64)
        }
    };
    let identifier_checks = json!({
        "match_queries": match_results.len(),
        "hybrid_identifier_found_rate": rate(
            match_results.iter().filter(|result| result.hybrid.identifier.found == Some(true)).count(),
            match_results.len()
        ),
        "top1_relevant_rate": {
            "semantic": rate(match_results.iter().filter(|result| top1_relevant(result, "semantic")).count(), match_results.len()),
            "bm25": rate(match_results.iter().filter(|result| top1_relevant(result, "bm25")).count(), match_results.len()),
            "hybrid": rate(match_results.iter().filter(|result| top1_relevant(result, "hybrid")).count(), match_results.len())
        },
        "missing_identifier_queries": missing_results.len(),
        "hybrid_false_exact_match_rate": rate(
            missing_results.iter().filter(|result| result.hybrid.identifier.found == Some(true)).count(),
            missing_results.len()
        ),
        "any_results_rate_on_missing_identifiers": {
            "semantic": rate(missing_results.iter().filter(|result| any_results(result, "semantic")).count(), missing_results.len()),
            "bm25": rate(missing_results.iter().filter(|result| any_results(result, "bm25")).count(), missing_results.len()),
            "hybrid": rate(missing_results.iter().filter(|result| any_results(result, "hybrid")).count(), missing_results.len())
        }
    });
    let unrelated = json!({
        "queries": unrelated_results.len(),
        "any_results": {
            "semantic": unrelated_results.iter().filter(|result| any_results(result, "semantic")).count(),
            "bm25": unrelated_results.iter().filter(|result| any_results(result, "bm25")).count(),
            "hybrid": unrelated_results.iter().filter(|result| any_results(result, "hybrid")).count()
        }
    });

    let report = json!({
        "description": format!(
            "Phase 09 retrieval comparison. {} exploratory synthetic queries; {} iterations per query after warm-up. Not a statistical or production benchmark.",
            query_set.queries.len(),
            ITERATIONS
        ),
        "query_set_description": query_set.description,
        "environment": {
            "os": std::env::consts::OS,
            "architecture": std::env::consts::ARCH,
            "device": "cpu",
            "precision": "float32",
            "execution": "single process, sequential queries, release build when run with --release"
        },
        "corpus": {
            "dataset_id": corpus.dataset_id,
            "fingerprint": fingerprint,
            "documents": corpus.documents.len(),
            "passages": semantic.passages.len()
        },
        "model": MODEL,
        "revision": REVISION,
        "parameters": {
            "top_k": TOP_K,
            "metric_depth": 10,
            "rrf_k": hybrid::RRF_K,
            "iterations_per_query": ITERATIONS,
            "warmup_query": warmup
        },
        "setup_ms": {
            "model_load": model_load_ms,
            "index_load": index_load_ms,
            "total": setup_ms
        },
        "summary": {
            "overall": overall,
            "by_category": by_category,
            "identifier_checks": identifier_checks,
            "unrelated": unrelated,
            "latency_ms": {
                "semantic": summarize_latency(&semantic_latencies),
                "bm25": summarize_latency(&bm25_latencies),
                "hybrid": summarize_latency(&hybrid_latencies)
            }
        },
        "queries": results
    });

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
    println!(
        "setup: model {:.2} ms; indexes {:.2} ms; total {:.2} ms",
        model_load_ms, index_load_ms, setup_ms
    );
    for (method, metrics) in &overall {
        println!(
            "{}: recall@1 {:?}; recall@3 {:?}; recall@5 {:?}; MRR@10 {:?}",
            method,
            metrics.recall_at_1,
            metrics.recall_at_3,
            metrics.recall_at_5,
            metrics.mrr_at_10
        );
    }
    println!("report: {}", output_path.display());
    Ok(())
}
