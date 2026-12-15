use crate::{
    bm25,
    chunking::{
        ChunkingStrategy, DirectoryChunkConfig, DirectoryPassageConfig, TailBalancingConfig,
        PASSAGE_TRANSFORM_VERSION,
    },
    context::{ContextEnrichmentConfig, CONTEXT_BUDGET_POLICY},
    directory_index::{
        DirectoryInitialization, IndexCompatibilityStatus, IndexInitializationMode, IndexLifecycle,
        IndexValidationStatus,
    },
    hybrid,
    incremental::IndexOperation,
    search::{self, ChunkConfig, Corpus},
    source, Embedder, Result, MODEL, REVISION,
};
use axum::{
    extract::{rejection::JsonRejection, DefaultBodyLimit, Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeSet,
    fs,
    path::Path as FilePath,
    sync::{Arc, Mutex},
    time::Instant,
};
use tokenizers::TruncationParams;
use tokio::sync::Semaphore;

const MAX_BODY: usize = 8192;
const MAX_QUERY: usize = 2048;
#[derive(Clone)]
pub struct AppState {
    inner: Arc<Inner>,
}
struct Inner {
    corpus: Corpus,
    model: Mutex<Embedder>,
    semantic: search::Index,
    bm25: bm25::Index,
    hybrid: hybrid::HybridIndex,
    permits: Arc<Semaphore>,
    source_type: &'static str,
    supported_file_types: Vec<&'static str>,
    index_build_ms: Option<f64>,
    chunking_strategy: ChunkingStrategy,
    tail_balancing: TailBalancingConfig,
    context_enrichment: ContextEnrichmentConfig,
    context_budget_policy: &'static str,
    index_lifecycle: IndexLifecycle,
    last_index_operation: Option<IndexOperation>,
}
#[derive(Debug, Serialize)]
pub struct StartupTimes {
    pub source_ms: f64,
    pub model_ms: f64,
    pub indexes_ms: f64,
    pub total_ms: f64,
}
fn millis(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}
impl AppState {
    pub fn load(
        corpus_path: &FilePath,
        semantic_path: &FilePath,
        bm25_path: &FilePath,
        max_inflight: usize,
    ) -> Result<(Self, StartupTimes)> {
        if max_inflight == 0 || max_inflight > 64 {
            return Err(
                std::io::Error::other("SEMANTIC_CONCURRENCY must be between 1 and 64").into(),
            );
        }
        let start = Instant::now();
        let source_start = Instant::now();
        let (corpus, fingerprint) = search::load_corpus(corpus_path)?;
        let source_ms = millis(source_start);
        let t = Instant::now();
        let model = Embedder::load()?;
        let model_ms = millis(t);
        let t = Instant::now();
        let semantic = search::Index::load(
            semantic_path,
            &corpus,
            &fingerprint,
            ChunkConfig {
                max_tokens: 128,
                overlap: 16,
            },
            &model.tokenizer(),
        )?;
        let bm25 = bm25::Index::load(
            bm25_path,
            &corpus,
            &fingerprint,
            bm25::Parameters::default(),
        )?;
        let hybrid = hybrid::HybridIndex::build(&semantic);
        let indexes_ms = millis(t);
        validate_aligned(&semantic, &bm25)?;
        let disk_footprint_bytes = [semantic_path, bm25_path]
            .iter()
            .filter_map(|path| fs::metadata(path).ok())
            .map(|metadata| metadata.len())
            .sum::<u64>();
        let index_lifecycle = IndexLifecycle::synthetic(indexes_ms, Some(disk_footprint_bytes));
        Ok((
            Self {
                inner: Arc::new(Inner {
                    corpus,
                    model: Mutex::new(model),
                    semantic,
                    bm25,
                    hybrid,
                    permits: Arc::new(Semaphore::new(max_inflight)),
                    source_type: "synthetic",
                    supported_file_types: vec!["json"],
                    index_build_ms: None,
                    chunking_strategy: ChunkingStrategy::Fixed,
                    tail_balancing: TailBalancingConfig::default(),
                    context_enrichment: ContextEnrichmentConfig::default(),
                    context_budget_policy: CONTEXT_BUDGET_POLICY,
                    index_lifecycle,
                    last_index_operation: None,
                }),
            },
            StartupTimes {
                source_ms,
                model_ms,
                indexes_ms,
                total_ms: millis(start),
            },
        ))
    }

    /// Build the semantic, BM25 and hybrid indexes in memory from a loaded
    /// directory corpus. Discovery and filesystem validation happen in the
    /// caller.
    pub fn load_directory(
        corpus: Corpus,
        fingerprint: String,
        max_inflight: usize,
        chunking: DirectoryChunkConfig,
    ) -> Result<(Self, StartupTimes)> {
        Self::load_directory_configured(
            corpus,
            fingerprint,
            max_inflight,
            DirectoryPassageConfig {
                chunking,
                ..DirectoryPassageConfig::default()
            },
        )
    }

    pub fn load_directory_configured(
        corpus: Corpus,
        fingerprint: String,
        max_inflight: usize,
        config: DirectoryPassageConfig,
    ) -> Result<(Self, StartupTimes)> {
        if max_inflight == 0 || max_inflight > 64 {
            return Err(
                std::io::Error::other("SEMANTIC_CONCURRENCY must be between 1 and 64").into(),
            );
        }
        let start = Instant::now();
        let t = Instant::now();
        let model = Embedder::load()?;
        let model_ms = millis(t);
        let t = Instant::now();
        let semantic = search::Index::build_directory_configured(
            &model,
            &corpus,
            fingerprint.clone(),
            config,
        )?;
        let bm25 = bm25::Index::build_from_passages(
            &corpus.dataset_id,
            &fingerprint,
            corpus.documents.len(),
            &semantic.passages,
            bm25::Parameters::default(),
        )?;
        let hybrid = hybrid::HybridIndex::build(&semantic);
        let indexes_ms = millis(t);
        validate_aligned(&semantic, &bm25)?;
        let index_lifecycle = IndexLifecycle {
            initialization_mode: IndexInitializationMode::Built,
            compatibility: IndexCompatibilityStatus::Missing,
            validation: IndexValidationStatus::Valid,
            index_id: None,
            build_timestamp_unix_ms: None,
            initialization_ms: indexes_ms,
            disk_footprint_bytes: None,
            schema_version: Some(crate::directory_index::DIRECTORY_INDEX_SCHEMA_VERSION),
        };
        Ok((
            Self {
                inner: Arc::new(Inner {
                    corpus,
                    model: Mutex::new(model),
                    semantic,
                    bm25,
                    hybrid,
                    permits: Arc::new(Semaphore::new(max_inflight)),
                    source_type: "directory",
                    supported_file_types: source::SUPPORTED_EXTENSIONS.to_vec(),
                    index_build_ms: Some(indexes_ms),
                    chunking_strategy: config.chunking.strategy,
                    tail_balancing: config.tail_balancing,
                    context_enrichment: config.context_enrichment,
                    context_budget_policy: CONTEXT_BUDGET_POLICY,
                    index_lifecycle,
                    last_index_operation: None,
                }),
            },
            StartupTimes {
                source_ms: 0.0,
                model_ms,
                indexes_ms,
                total_ms: millis(start),
            },
        ))
    }

    /// Build the application state from a persistent directory index
    /// initialization result. The corpus is the live, fingerprint-validated
    /// source collection.
    pub fn load_persistent_directory(
        corpus: Corpus,
        initialization: DirectoryInitialization,
        max_inflight: usize,
    ) -> Result<Self> {
        if max_inflight == 0 || max_inflight > 64 {
            return Err(
                std::io::Error::other("SEMANTIC_CONCURRENCY must be between 1 and 64").into(),
            );
        }
        let DirectoryInitialization {
            model,
            semantic,
            bm25,
            hybrid,
            chunking,
            tail_balancing,
            context_enrichment,
            lifecycle,
            last_operation,
            ..
        } = initialization;
        validate_aligned(&semantic, &bm25)?;
        let initialization_ms = lifecycle.initialization_ms;
        Ok(Self {
            inner: Arc::new(Inner {
                corpus,
                model: Mutex::new(model),
                semantic,
                bm25,
                hybrid,
                permits: Arc::new(Semaphore::new(max_inflight)),
                source_type: "directory",
                supported_file_types: source::SUPPORTED_EXTENSIONS.to_vec(),
                index_build_ms: Some(initialization_ms),
                chunking_strategy: chunking.strategy,
                tail_balancing,
                context_enrichment,
                context_budget_policy: CONTEXT_BUDGET_POLICY,
                index_lifecycle: lifecycle,
                last_index_operation: last_operation,
            }),
        })
    }

    pub fn source_type(&self) -> &'static str {
        self.inner.source_type
    }

    pub fn collection_name(&self) -> &str {
        &self.inner.corpus.dataset_id
    }

    pub fn document_count(&self) -> usize {
        self.inner.corpus.documents.len()
    }

    pub fn passage_count(&self) -> usize {
        self.inner.semantic.passages.len()
    }

    pub fn index_build_ms(&self) -> Option<f64> {
        self.inner.index_build_ms
    }

    pub fn index_lifecycle(&self) -> &IndexLifecycle {
        &self.inner.index_lifecycle
    }

    pub fn last_index_operation(&self) -> Option<&IndexOperation> {
        self.inner.last_index_operation.as_ref()
    }

    pub fn chunking(&self) -> (ChunkingStrategy, usize, usize) {
        (
            self.inner.chunking_strategy,
            self.inner.semantic.chunking.max_tokens,
            self.inner.semantic.chunking.overlap,
        )
    }

    pub fn tail_balancing(&self) -> TailBalancingConfig {
        self.inner.tail_balancing
    }

    pub fn context_enrichment(&self) -> ContextEnrichmentConfig {
        self.inner.context_enrichment
    }

    pub fn context_budget_policy(&self) -> &'static str {
        self.inner.context_budget_policy
    }
}

fn validate_aligned(semantic: &search::Index, bm25: &bm25::Index) -> Result<()> {
    let same = semantic.passages.len() == bm25.passages.len()
        && semantic.passages.iter().zip(&bm25.passages).all(|(a, b)| {
            a.document_id == b.document_id && a.passage_id == b.passage_id && a.text == b.text
        });
    if !same {
        return Err(std::io::Error::other("search indexes have different passage content").into());
    }
    Ok(())
}
#[derive(Serialize)]
struct ErrorBody {
    error: &'static str,
}
#[derive(Debug)]
struct ApiError(StatusCode, &'static str);
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(ErrorBody { error: self.1 })).into_response()
    }
}
fn bad(msg: &'static str) -> ApiError {
    ApiError(StatusCode::BAD_REQUEST, msg)
}
fn internal() -> ApiError {
    ApiError(
        StatusCode::SERVICE_UNAVAILABLE,
        "search component unavailable",
    )
}
fn relative_path(corpus: &Corpus, document_id: &str) -> Option<String> {
    corpus
        .documents
        .iter()
        .find(|document| document.id == document_id)
        .and_then(|document| document.metadata.as_ref())
        .map(|metadata| metadata.relative_path.clone())
}
fn passage_metadata_for(s: &AppState, passage_id: &str) -> Option<search::PassageMetadata> {
    let index = s.inner.hybrid.passage_index(passage_id)?;
    s.inner.semantic.passages.get(index)?.metadata.clone()
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchRequest {
    pub query: String,
    pub top_k: usize,
}
#[derive(Serialize)]
pub struct SearchResult {
    pub rank: usize,
    pub document_id: String,
    pub passage_id: String,
    pub title: String,
    pub passage_text: String,
    pub score: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relative_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passage_metadata: Option<search::PassageMetadata>,
}
#[derive(Serialize)]
pub struct Timings {
    pub query_processing_ms: f64,
    pub query_embedding_ms: Option<f64>,
    pub ranking_ms: f64,
    pub total_ms: f64,
}
#[derive(Serialize)]
pub struct SearchResponse {
    pub query: String,
    pub method: &'static str,
    pub top_k: usize,
    pub returned_count: usize,
    pub score_meaning: &'static str,
    pub results: Vec<SearchResult>,
    pub timings: Timings,
}
#[derive(Serialize)]
struct CompareResponse {
    query: String,
    semantic: SearchResponse,
    bm25: SearchResponse,
    total_ms: f64,
}
#[derive(Serialize)]
struct HybridResponse {
    query: String,
    method: &'static str,
    top_k: usize,
    returned_count: usize,
    score_meaning: &'static str,
    identifier: hybrid::IdentifierInfo,
    results: Vec<hybrid::Hit>,
    timings: Timings,
}
#[derive(Serialize)]
struct CompareAllResponse {
    query: String,
    semantic: SearchResponse,
    bm25: SearchResponse,
    hybrid: HybridResponse,
    total_ms: f64,
}
fn validate(r: &SearchRequest) -> std::result::Result<(), ApiError> {
    if r.query.trim().is_empty() {
        return Err(bad("query must not be empty"));
    }
    if r.query.len() > MAX_QUERY {
        return Err(bad("query exceeds 2048 UTF-8 bytes"));
    }
    if r.top_k == 0 || r.top_k > 50 {
        return Err(bad("top_k must be between 1 and 50"));
    }
    Ok(())
}
fn body(
    payload: std::result::Result<Json<SearchRequest>, JsonRejection>,
) -> std::result::Result<SearchRequest, ApiError> {
    match payload {
        Ok(Json(v)) => {
            validate(&v)?;
            Ok(v)
        }
        Err(e) => {
            let status = e.status();
            if status == StatusCode::PAYLOAD_TOO_LARGE {
                Err(ApiError(status, "request body exceeds 8192 bytes"))
            } else {
                Err(bad("invalid JSON request"))
            }
        }
    }
}
async fn semantic(s: AppState, r: SearchRequest) -> std::result::Result<SearchResponse, ApiError> {
    let total = Instant::now();
    let permit = s.inner.permits.clone().try_acquire_owned().map_err(|_| {
        ApiError(
            StatusCode::SERVICE_UNAVAILABLE,
            "semantic inference capacity is full",
        )
    })?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let model = s.inner.model.lock().map_err(|_| internal())?;
        let t = Instant::now();
        let mut tokenizer = model.tokenizer();
        tokenizer
            .with_truncation(None::<TruncationParams>)
            .map_err(|_| internal())?;
        tokenizer.with_padding(None);
        if tokenizer
            .encode(r.query.as_str(), true)
            .map_err(|_| internal())?
            .len()
            > 256
        {
            return Err(bad("semantic query exceeds 256 tokens"));
        }
        let query_processing_ms = millis(t);
        let t = Instant::now();
        let v = model.embed(&r.query).map_err(|_| internal())?;
        let embed_ms = millis(t);
        drop(model);
        let t = Instant::now();
        let hits = s.inner.semantic.rank(&v, r.top_k).map_err(|_| internal())?;
        let ranking_ms = millis(t);
        let mut results = hits
            .iter()
            .enumerate()
            .map(|(i, h)| SearchResult {
                rank: i + 1,
                document_id: h.passage.document_id.clone(),
                passage_id: h.passage.passage_id.clone(),
                title: h.passage.title.clone(),
                passage_text: h.passage.text.clone(),
                score: f64::from(h.score),
                relative_path: None,
                passage_metadata: h.passage.metadata.clone(),
            })
            .collect::<Vec<_>>();
        for result in &mut results {
            result.relative_path = relative_path(&s.inner.corpus, &result.document_id);
        }
        Ok(SearchResponse {
            query: r.query,
            method: "semantic",
            top_k: r.top_k,
            returned_count: results.len(),
            score_meaning: "cosine similarity",
            results,
            timings: Timings {
                query_processing_ms,
                query_embedding_ms: Some(embed_ms),
                ranking_ms,
                total_ms: millis(total),
            },
        })
    })
    .await
    .map_err(|_| internal())?
}
async fn lexical(s: AppState, r: SearchRequest) -> std::result::Result<SearchResponse, ApiError> {
    let total = Instant::now();
    tokio::task::spawn_blocking(move || {
        let t = Instant::now();
        let terms: BTreeSet<String> = bm25::tokenize(&r.query).into_iter().collect();
        let query_processing_ms = millis(t);
        if terms.is_empty() {
            return Err(bad("query has no searchable terms"));
        }
        let t = Instant::now();
        let hits = s
            .inner
            .bm25
            .search_terms(terms, r.top_k)
            .map_err(|_| internal())?;
        let ranking_ms = millis(t);
        let mut results = hits
            .iter()
            .enumerate()
            .map(|(i, h)| SearchResult {
                rank: i + 1,
                document_id: h.passage.document_id.clone(),
                passage_id: h.passage.passage_id.clone(),
                title: h.passage.title.clone(),
                passage_text: h.passage.text.clone(),
                score: h.score,
                relative_path: None,
                passage_metadata: passage_metadata_for(&s, &h.passage.passage_id),
            })
            .collect::<Vec<_>>();
        for result in &mut results {
            result.relative_path = relative_path(&s.inner.corpus, &result.document_id);
        }
        Ok(SearchResponse {
            query: r.query,
            method: "bm25",
            top_k: r.top_k,
            returned_count: results.len(),
            score_meaning: "BM25 relevance score",
            results,
            timings: Timings {
                query_processing_ms,
                query_embedding_ms: None,
                ranking_ms,
                total_ms: millis(total),
            },
        })
    })
    .await
    .map_err(|_| internal())?
}
fn hybrid_error(error: hybrid::Error) -> ApiError {
    match error {
        hybrid::Error::EmptyQuery => bad("query must not be empty"),
        hybrid::Error::QueryTooManyTokens => bad("semantic query exceeds 256 tokens"),
        hybrid::Error::NoSearchableTerms => bad("query has no searchable terms"),
        hybrid::Error::Search(_) => internal(),
    }
}
async fn hybrid_search(
    s: AppState,
    r: SearchRequest,
) -> std::result::Result<HybridResponse, ApiError> {
    let total = Instant::now();
    let permit = s.inner.permits.clone().try_acquire_owned().map_err(|_| {
        ApiError(
            StatusCode::SERVICE_UNAVAILABLE,
            "semantic inference capacity is full",
        )
    })?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        let model = s.inner.model.lock().map_err(|_| internal())?;
        let mut outcome = hybrid::search(
            &s.inner.semantic,
            &s.inner.bm25,
            &s.inner.hybrid,
            &model,
            &r.query,
            r.top_k,
        )
        .map_err(hybrid_error)?;
        drop(model);
        for result in &mut outcome.results {
            result.relative_path = relative_path(&s.inner.corpus, &result.document_id);
        }
        Ok(HybridResponse {
            query: r.query,
            method: "hybrid",
            top_k: r.top_k,
            returned_count: outcome.results.len(),
            score_meaning: "RRF score (k=60, higher is better)",
            identifier: outcome.identifier,
            results: outcome.results,
            timings: Timings {
                query_processing_ms: outcome.timings.query_processing_ms,
                query_embedding_ms: outcome.timings.query_embedding_ms,
                ranking_ms: outcome.timings.ranking_ms,
                total_ms: millis(total),
            },
        })
    })
    .await
    .map_err(|_| internal())?
}
async fn health(State(_): State<AppState>) -> Json<serde_json::Value> {
    Json(
        serde_json::json!({"status":"ok","semantic_ready":true,"bm25_ready":true,"model_ready":true}),
    )
}
async fn info(State(s): State<AppState>) -> Json<serde_json::Value> {
    let x = &s.inner;
    let mut tail_balanced_passages = 0usize;
    let mut semantic_context_passages = 0usize;
    let mut bm25_context_passages = 0usize;
    for passage in &x.semantic.passages {
        if let Some(metadata) = &passage.metadata {
            if metadata.tail_balanced {
                tail_balanced_passages += 1;
            }
            if let Some(context) = &metadata.context {
                if context.semantic_prefix.is_some() {
                    semantic_context_passages += 1;
                }
                if context.bm25_prefix.is_some() {
                    bm25_context_passages += 1;
                }
            }
        }
    }
    Json(serde_json::json!({
        "version": env!("CARGO_PKG_VERSION"),
        "model": MODEL,
        "revision": REVISION,
        "dimensions": 384,
        "dataset_id": x.corpus.dataset_id,
        "collection_name": x.corpus.dataset_id,
        "source_type": x.source_type,
        "supported_file_types": x.supported_file_types,
        "document_count": x.corpus.documents.len(),
        "passage_count": x.semantic.passages.len(),
        "index_ready": true,
        "index_build_ms": x.index_build_ms,
        "index_lifecycle": x.index_lifecycle,
        "last_index_operation": x.last_index_operation,
        "chunking": {
            "strategy": x.chunking_strategy,
            "max_tokens": x.semantic.chunking.max_tokens,
            "overlap": x.semantic.chunking.overlap
        },
        "tail_balancing": x.tail_balancing,
        "context_enrichment": x.context_enrichment,
        "context_budget_policy": x.context_budget_policy,
        "context_statistics": {
            "tail_balanced_passages": tail_balanced_passages,
            "semantic_context_passages": semantic_context_passages,
            "bm25_context_passages": bm25_context_passages
        },
        "passage_transform_version": PASSAGE_TRANSFORM_VERSION,
        "methods": ["semantic", "bm25", "hybrid"],
        "bm25_parameters": x.bm25.parameters,
        "index_format_versions": {
            "semantic": x.semantic.format_version,
            "bm25": x.bm25.format_version
        }
    }))
}
async fn documents(State(s): State<AppState>) -> Json<serde_json::Value> {
    Json(serde_json::json!(s
        .inner
        .corpus
        .documents
        .iter()
        .map(|d| serde_json::json!({
            "id": d.id,
            "title": d.title,
            "relative_path": d.metadata.as_ref().map(|metadata| metadata.relative_path.as_str())
        }))
        .collect::<Vec<_>>()))
}
async fn document(
    State(s): State<AppState>,
    Path(id): Path<String>,
) -> std::result::Result<Json<search::Document>, ApiError> {
    s.inner
        .corpus
        .documents
        .iter()
        .find(|d| d.id == id)
        .cloned()
        .map(Json)
        .ok_or(ApiError(StatusCode::NOT_FOUND, "document not found"))
}
async fn semantic_handler(
    State(s): State<AppState>,
    v: std::result::Result<Json<SearchRequest>, JsonRejection>,
) -> std::result::Result<Json<SearchResponse>, ApiError> {
    Ok(Json(semantic(s, body(v)?).await?))
}
async fn bm25_handler(
    State(s): State<AppState>,
    v: std::result::Result<Json<SearchRequest>, JsonRejection>,
) -> std::result::Result<Json<SearchResponse>, ApiError> {
    Ok(Json(lexical(s, body(v)?).await?))
}
async fn hybrid_handler(
    State(s): State<AppState>,
    v: std::result::Result<Json<SearchRequest>, JsonRejection>,
) -> std::result::Result<Json<HybridResponse>, ApiError> {
    Ok(Json(hybrid_search(s, body(v)?).await?))
}
async fn compare_handler(
    State(s): State<AppState>,
    v: std::result::Result<Json<SearchRequest>, JsonRejection>,
) -> std::result::Result<Json<CompareResponse>, ApiError> {
    let t = Instant::now();
    let r = body(v)?;
    let sem = semantic(s.clone(), r.clone()).await?;
    let bm = lexical(s, r.clone()).await?;
    Ok(Json(CompareResponse {
        query: r.query,
        semantic: sem,
        bm25: bm,
        total_ms: millis(t),
    }))
}
async fn compare_all_handler(
    State(s): State<AppState>,
    v: std::result::Result<Json<SearchRequest>, JsonRejection>,
) -> std::result::Result<Json<CompareAllResponse>, ApiError> {
    let t = Instant::now();
    let r = body(v)?;
    let sem = semantic(s.clone(), r.clone()).await?;
    let bm = lexical(s.clone(), r.clone()).await?;
    let hyb = hybrid_search(s, r.clone()).await?;
    Ok(Json(CompareAllResponse {
        query: r.query,
        semantic: sem,
        bm25: bm,
        hybrid: hyb,
        total_ms: millis(t),
    }))
}
async fn not_found() -> ApiError {
    ApiError(StatusCode::NOT_FOUND, "endpoint not found")
}
async fn method_not_allowed() -> ApiError {
    ApiError(StatusCode::METHOD_NOT_ALLOWED, "method not allowed")
}
pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(health))
        .route("/api/info", get(info))
        .route("/api/documents", get(documents))
        .route("/api/documents/{id}", get(document))
        .route("/api/search/semantic", post(semantic_handler))
        .route("/api/search/bm25", post(bm25_handler))
        .route("/api/search/hybrid", post(hybrid_handler))
        .route("/api/search/compare", post(compare_handler))
        .route("/api/search/compare-all", post(compare_all_handler))
        .method_not_allowed_fallback(method_not_allowed)
        .fallback(not_found)
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .with_state(state)
}
