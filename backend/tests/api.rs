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
    assert_eq!(info["index_lifecycle"]["initialization_mode"], "loaded");
    assert_eq!(info["index_lifecycle"]["compatibility"], "compatible");
    assert_eq!(info["index_lifecycle"]["validation"], "valid");
    assert!(info["index_lifecycle"]["disk_footprint_bytes"].is_number());
    assert_eq!(info["index_lifecycle"]["schema_version"], 1);
    assert!(info["last_index_operation"].is_null());
    assert_eq!(
        info["chunking"],
        serde_json::json!({
            "strategy": "fixed",
            "max_tokens": 128,
            "overlap": 16
        })
    );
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
    assert!(bm["results"][0].get("passage_metadata").is_none());
    let (status, sem) = request("POST", "/api/search/semantic", input).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(sem["method"], "semantic");
    assert!(sem["results"][0].get("passage_metadata").is_none());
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
#[tokio::test]
async fn hybrid_identifiers_and_compare_all() -> Result<()> {
    let _guard = TEST_LOCK.lock().await;
    let (status, info) = request("GET", "/api/info", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(info["methods"]
        .as_array()
        .unwrap()
        .contains(&serde_json::json!("hybrid")));

    for (query, expected) in [
        ("SPEC-482", "QIN-001"),
        ("spec-482", "QIN-001"),
        ("PX-482", "RCV-002"),
        ("CAL-SPEC-17", "CAL-003"),
        ("G-204", "CAL-003"),
        ("CAL-002", "CAL-002"),
    ] {
        let body = serde_json::json!({"query": query, "top_k": 5}).to_string();
        let (status, response) = request("POST", "/api/search/hybrid", &body).await;
        assert_eq!(status, StatusCode::OK, "{query}");
        assert_eq!(response["method"], "hybrid");
        assert_eq!(response["identifier"]["mode"], "identifier_only", "{query}");
        assert_eq!(response["identifier"]["found"], true, "{query}");
        assert_eq!(response["results"][0]["document_id"], expected, "{query}");
        assert_eq!(response["results"][0]["identifier_match"], true, "{query}");
        assert!(
            response["results"][0].get("passage_metadata").is_none(),
            "{query}"
        );
        assert!(
            response["results"][0]["semantic_rank"].is_number(),
            "{query}"
        );
    }

    for query in [
        "SPEC-452",
        "SPEC-48",
        "PX-48",
        "CAL-SPEC-1",
        "SPEC-4820",
        "CAL-999",
    ] {
        let body = serde_json::json!({"query": query, "top_k": 5}).to_string();
        let (status, response) = request("POST", "/api/search/hybrid", &body).await;
        assert_eq!(status, StatusCode::OK, "{query}");
        assert_eq!(response["identifier"]["found"], false, "{query}");
        assert_eq!(response["returned_count"], 0, "{query}");
        assert!(
            response["identifier"]["message"]
                .as_str()
                .unwrap()
                .contains(query),
            "{query}"
        );
    }

    let (status, mixed) = request(
        "POST",
        "/api/search/hybrid",
        r#"{"query":"inspection requirements for SPEC-482","top_k":5}"#,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(mixed["identifier"]["mode"], "mixed");
    assert_eq!(mixed["identifier"]["found"], true);
    assert_eq!(mixed["results"][0]["document_id"], "QIN-001");

    let (status, no_identifier) = request(
        "POST",
        "/api/search/hybrid",
        r#"{"query":"vendor sent us bad parts","top_k":5}"#,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(no_identifier["identifier"]["mode"], "none");
    assert!(no_identifier["identifier"]["found"].is_null());
    assert!(no_identifier["returned_count"].as_u64().unwrap() > 0);
    assert!(no_identifier["results"][0]["identifier_match"].is_boolean());
    assert_eq!(no_identifier["results"][0]["identifier_match"], false);

    let (status, all) = request(
        "POST",
        "/api/search/compare-all",
        r#"{"query":"SPEC-452","top_k":5}"#,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(all["semantic"]["returned_count"].as_u64().unwrap() > 0);
    assert_eq!(all["hybrid"]["returned_count"], 0);
    assert_eq!(all["hybrid"]["identifier"]["found"], false);
    assert!(all["hybrid"]["identifier"]["message"]
        .as_str()
        .unwrap()
        .contains("SPEC-452"));
    assert!(all["bm25"]["method"].is_string());

    let (status, all) = request(
        "POST",
        "/api/search/compare-all",
        r#"{"query":"SPEC-482","top_k":5}"#,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(all["hybrid"]["results"][0]["document_id"], "QIN-001");
    assert_eq!(all["semantic"]["method"], "semantic");
    assert_eq!(all["bm25"]["method"], "bm25");

    let (status, both) = request(
        "POST",
        "/api/search/compare",
        r#"{"query":"SPEC-452","top_k":5}"#,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(both.get("hybrid").is_none());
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
