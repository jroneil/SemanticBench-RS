use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use semanticbench::{
    api::{router, AppState},
    bm25,
    search::{self, ChunkConfig},
    Embedder, Result,
};
use std::{path::PathBuf, sync::OnceLock};
use tower::ServiceExt;
static TEST_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
fn paths() -> (PathBuf, PathBuf, PathBuf) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    (
        root.join("../datasets/manufacturing/documents.json"),
        root.join("indexes/manufacturing-v1.json"),
        root.join("indexes/manufacturing-bm25-v1.json"),
    )
}
fn state() -> AppState {
    static STATE: OnceLock<AppState> = OnceLock::new();
    STATE
        .get_or_init(|| {
            let (c, s, b) = paths();
            AppState::load(&c, &s, &b, 1)
                .expect("model and indexes required")
                .0
        })
        .clone()
}
async fn request(method: &str, uri: &str, body: &str) -> (StatusCode, serde_json::Value) {
    let response = router(state())
        .oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .header("content-type", "application/json")
                .body(Body::from(body.to_owned()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).expect("JSON response"),
    )
}
#[tokio::test]
async fn contracts_errors_and_search_rankings() -> Result<()> {
    let _guard = TEST_LOCK.lock().await;
    let (status, health) = request("GET", "/api/health", "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(health["model_ready"], true);
    let (_, info) = request("GET", "/api/info", "").await;
    assert_eq!(info["document_count"], 48);
    assert_eq!(info["dimensions"], 384);
    assert!(info.get("path").is_none());
    let (_, docs) = request("GET", "/api/documents", "").await;
    assert_eq!(docs.as_array().unwrap().len(), 48);
    let (status, doc) = request("GET", "/api/documents/CAL-002", "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(doc["id"], "CAL-002");
    let (status, method_error) = request("POST", "/api/health", "{}").await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert!(method_error["error"].is_string());
    let (status, _) = request("GET", "/api/documents/not-found", "").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    for (input, expected) in [
        ("{", StatusCode::BAD_REQUEST),
        (r#"{"query":"  ","top_k":5}"#, StatusCode::BAD_REQUEST),
        (r#"{"query":"ok","top_k":0}"#, StatusCode::BAD_REQUEST),
        (r#"{"query":"ok","top_k":51}"#, StatusCode::BAD_REQUEST),
    ] {
        let (s, b) = request("POST", "/api/search/bm25", input).await;
        assert_eq!(s, expected);
        assert!(b["error"].is_string());
    }
    let huge = serde_json::json!({"query":"x".repeat(9000),"top_k":5}).to_string();
    let (status, _) = request("POST", "/api/search/bm25", &huge).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    let long = serde_json::json!({"query":"x".repeat(2049),"top_k":5}).to_string();
    assert_eq!(
        request("POST", "/api/search/bm25", &long).await.0,
        StatusCode::BAD_REQUEST
    );
    let tokens = serde_json::json!({"query":"a ".repeat(300),"top_k":5}).to_string();
    assert_eq!(
        request("POST", "/api/search/semantic", &tokens).await.0,
        StatusCode::BAD_REQUEST
    );
    let input = r#"{"query":"calibration failure","top_k":5}"#;
    let (status, bm) = request("POST", "/api/search/bm25", input).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(bm["method"], "bm25");
    let (status, sem) = request("POST", "/api/search/semantic", input).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sem["method"], "semantic");
    let (status, both) = request("POST", "/api/search/compare", input).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(both["semantic"]["results"], sem["results"]);
    assert_eq!(both["bm25"]["results"], bm["results"]);
    let (c, sp, bp) = paths();
    let (corpus, fp) = search::load_corpus(&c)?;
    let model = Embedder::load()?;
    let si = search::Index::load(
        &sp,
        &corpus,
        &fp,
        ChunkConfig {
            max_tokens: 128,
            overlap: 16,
        },
        &model.tokenizer(),
    )?;
    let bi = bm25::Index::load(&bp, &corpus, &fp, bm25::Parameters::default())?;
    let semantic_ids: Vec<_> = si
        .search(&model, "calibration failure", 5)?
        .iter()
        .map(|x| x.passage.document_id.clone())
        .collect();
    let bm_ids: Vec<_> = bi
        .search("calibration failure", 5)?
        .iter()
        .map(|x| x.passage.document_id.clone())
        .collect();
    let ids = |v: &serde_json::Value| {
        v["results"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x["document_id"].as_str().unwrap().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&sem), semantic_ids);
    assert_eq!(ids(&bm), bm_ids);
    for response in [&sem, &bm] {
        assert_eq!(
            response["returned_count"].as_u64().unwrap() as usize,
            response["results"].as_array().unwrap().len()
        );
        assert!(response["timings"]["ranking_ms"].is_number());
        assert!(response["results"][0]["passage_text"].is_string());
    }
    Ok(())
}
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn concurrency_is_bounded() {
    let _guard = TEST_LOCK.lock().await;
    let mut tasks = Vec::new();
    for _ in 0..16 {
        tasks.push(tokio::spawn(async {
            request(
                "POST",
                "/api/search/semantic",
                r#"{"query":"calibration failure","top_k":5}"#,
            )
            .await
            .0
        }));
    }
    let mut full = 0;
    let mut ok = 0;
    for task in tasks {
        match task.await.unwrap() {
            StatusCode::OK => ok += 1,
            StatusCode::SERVICE_UNAVAILABLE => full += 1,
            x => panic!("unexpected status {x}"),
        }
    }
    assert!(ok >= 1 && full >= 1, "ok={ok}, full={full}");
}
#[test]
fn startup_rejects_missing_or_incompatible_indexes() {
    let (c, s, b) = paths();
    assert!(AppState::load(&c, &s, &PathBuf::from("/definitely/missing-index"), 1).is_err());
    assert!(AppState::load(&c, &s, &s, 1).is_err());
    assert!(AppState::load(&c, &s, &b, 0).is_err());
}
