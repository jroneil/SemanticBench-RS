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
    source::load_directory,
    Result,
};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tower::ServiceExt;

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "semanticbench-directory-api-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temporary directory");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn write_text(root: &Path, relative: &str, text: &str) -> PathBuf {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent directory");
    }
    fs::write(&path, text).expect("write temporary file");
    path
}

async fn request(
    state: AppState,
    method: &str,
    uri: &str,
    body: &str,
) -> (StatusCode, serde_json::Value) {
    let response = router(state)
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
async fn directory_collection_works_through_all_retrieval_endpoints() -> Result<()> {
    let root = TempDir::new("collection");
    write_text(
        root.path(),
        "receipt.md",
        "# Reverse a Receipt\n\nUse the Returns workspace to reverse a posted receipt. Reversing restores stock and creates a credit note. Inspect the original receipt before approval.\n",
    );
    write_text(
        root.path(),
        "quality/notes.txt",
        "When an inspection fails, quarantine the affected lot and notify the quality team.\n",
    );
    write_text(
        root.path(),
        "identifiers.md",
        "# Supplier References\n\nRejected material references SPEC-900 and part PX-777. Use the exact reference when contacting the supplier.\n",
    );
    write_text(
        root.path(),
        "symbols.md",
        &format!("# Symbols\n\n{}", "--- ".repeat(200)),
    );
    let filler = "inspect the measuring device and record the reading. ".repeat(120);
    write_text(
        root.path(),
        "long.md",
        &format!("# Long Procedure\n\n{filler}\n\nThe final marker is zebracorn.\n"),
    );

    let loaded = load_directory(root.path(), Some("phase10-test-docs"), &[])?;
    let (state, _) = AppState::load_directory(
        loaded.corpus,
        loaded.fingerprint,
        1,
        DirectoryChunkConfig {
            strategy: ChunkingStrategy::Fixed,
            max_tokens: 128,
            overlap: 0,
        },
    )?;
    let root_string = root.path().to_string_lossy().to_string();

    let (status, info) = request(state.clone(), "GET", "/api/info", "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(info["source_type"], "directory");
    assert_eq!(info["collection_name"], "phase10-test-docs");
    assert_eq!(info["dataset_id"], "phase10-test-docs");
    assert_eq!(
        info["supported_file_types"],
        serde_json::json!(["md", "txt"])
    );
    assert_eq!(info["index_ready"], true);
    assert!(info["index_build_ms"].is_number());
    assert_eq!(info["index_lifecycle"]["initialization_mode"], "built");
    assert_eq!(info["index_lifecycle"]["compatibility"], "missing");
    assert_eq!(info["index_lifecycle"]["validation"], "valid");
    assert!(info["index_lifecycle"]["disk_footprint_bytes"].is_null());
    assert_eq!(info["index_lifecycle"]["schema_version"], 3);
    assert!(info["last_index_operation"].is_null());
    assert_eq!(
        info["chunking"],
        serde_json::json!({
            "strategy": "fixed",
            "max_tokens": 128,
            "overlap": 0
        })
    );
    assert_eq!(info["document_count"], 5);
    assert!(info["passage_count"].as_u64().unwrap() > 5);
    assert!(info.to_string().contains("hybrid"));
    assert!(!info.to_string().contains(&root_string));

    let (status, documents) = request(state.clone(), "GET", "/api/documents", "").await;
    assert_eq!(status, StatusCode::OK);
    let documents = documents.as_array().unwrap();
    assert_eq!(documents.len(), 5);
    assert!(!documents
        .iter()
        .any(|document| document.to_string().contains(&root_string)));
    let receipt = documents
        .iter()
        .find(|document| document["relative_path"] == "receipt.md")
        .expect("receipt document");
    assert_eq!(receipt["title"], "Reverse a Receipt");
    let receipt_id = receipt["id"].as_str().unwrap().to_owned();
    let long = documents
        .iter()
        .find(|document| document["relative_path"] == "long.md")
        .expect("long document");
    let long_id = long["id"].as_str().unwrap().to_owned();
    let identifiers = documents
        .iter()
        .find(|document| document["relative_path"] == "identifiers.md")
        .expect("identifier document");
    let identifiers_id = identifiers["id"].as_str().unwrap().to_owned();

    let semantic_body = serde_json::json!({
        "query": "reverse a posted receipt",
        "top_k": 5
    })
    .to_string();
    let (status, semantic) = request(
        state.clone(),
        "POST",
        "/api/search/semantic",
        &semantic_body,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let receipt_result = semantic["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|result| result["relative_path"] == "receipt.md")
        .expect("semantic receipt result");
    assert_eq!(
        receipt_result["passage_metadata"]["relative_path"],
        "receipt.md"
    );
    assert_eq!(
        receipt_result["passage_metadata"]["section_heading"],
        "Reverse a Receipt"
    );
    assert_eq!(
        receipt_result["passage_metadata"]["heading_path"],
        serde_json::json!(["Reverse a Receipt"])
    );
    assert_eq!(
        receipt_result["passage_metadata"]["chunking_strategy"],
        "fixed"
    );
    assert!(receipt_result["passage_metadata"]["line_start"].is_number());
    assert!(receipt_result["passage_metadata"]["line_end"].is_number());
    assert!(receipt_result["passage_metadata"]["token_count"].is_number());
    assert!(!semantic.to_string().contains(&root_string));

    let (status, bm25) = request(
        state.clone(),
        "POST",
        "/api/search/bm25",
        r#"{"query":"zebracorn","top_k":5}"#,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let bm25_results = bm25["results"].as_array().unwrap();
    assert_eq!(bm25_results.len(), 1);
    assert_eq!(bm25_results[0]["document_id"], long_id);
    assert_eq!(bm25_results[0]["relative_path"], "long.md");
    assert_eq!(
        bm25_results[0]["passage_metadata"]["section_heading"],
        "Long Procedure"
    );
    assert_eq!(
        bm25_results[0]["passage_metadata"]["chunking_strategy"],
        "fixed"
    );
    assert!(
        !bm25_results[0]["passage_id"]
            .as_str()
            .unwrap()
            .ends_with(":0"),
        "the marker must be in a later segment"
    );
    assert!(!bm25.to_string().contains(&root_string));

    let hybrid_body = serde_json::json!({
        "query": "SPEC-900",
        "top_k": 5
    })
    .to_string();
    let (status, hybrid) = request(state.clone(), "POST", "/api/search/hybrid", &hybrid_body).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(hybrid["identifier"]["mode"], "identifier_only");
    assert_eq!(hybrid["identifier"]["found"], true);
    assert_eq!(hybrid["results"][0]["document_id"], identifiers_id);
    assert_eq!(hybrid["results"][0]["relative_path"], "identifiers.md");
    assert_eq!(hybrid["results"][0]["identifier_match"], true);
    assert_eq!(
        hybrid["results"][0]["passage_metadata"]["section_heading"],
        "Supplier References"
    );
    assert_eq!(
        hybrid["results"][0]["passage_metadata"]["chunking_strategy"],
        "fixed"
    );
    assert!(!hybrid.to_string().contains(&root_string));

    let (status, missing) = request(
        state.clone(),
        "POST",
        "/api/search/hybrid",
        r#"{"query":"SPEC-999","top_k":5}"#,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(missing["identifier"]["found"], false);
    assert_eq!(missing["returned_count"], 0);

    let (status, isolation) = request(
        state.clone(),
        "POST",
        "/api/search/hybrid",
        r#"{"query":"CAL-002","top_k":5}"#,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(isolation["identifier"]["found"], false);
    assert_eq!(isolation["returned_count"], 0);

    let (status, source) = request(
        state.clone(),
        "GET",
        &format!("/api/documents/{long_id}"),
        "",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(source["id"], long_id);
    assert_eq!(source["title"], "Long Procedure");
    assert!(source["text"].as_str().unwrap().contains("zebracorn"));
    assert_eq!(source["metadata"]["relative_path"], "long.md");
    assert_eq!(source["metadata"]["filename"], "long.md");
    assert_eq!(source["metadata"]["extension"], "md");
    assert!(source["metadata"]["content_hash"]
        .as_str()
        .unwrap()
        .starts_with("fnv1a64:"));
    assert!(!source.to_string().contains(&root_string));

    let (status, receipt_source) = request(
        state.clone(),
        "GET",
        &format!("/api/documents/{receipt_id}"),
        "",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(receipt_source["metadata"]["relative_path"], "receipt.md");
    assert!(receipt_source["text"]
        .as_str()
        .unwrap()
        .contains("reverse a posted receipt"));
    Ok(())
}

#[tokio::test]
async fn heading_collection_reports_chunking_and_heading_metadata() -> Result<()> {
    let root = TempDir::new("heading-collection");
    write_text(
        root.path(),
        "manual.md",
        "# Receiving Manual\n\n## Receipt Reversal\n\nUse the returns screen to reverse a posted receipt.\n\n## Inspection Failure\n\nWhen an inspection fails, isolate the lot. SPEC-900 applies.\n",
    );
    let loaded = load_directory(root.path(), Some("phase11-heading-test"), &[])?;
    let (state, _) = AppState::load_directory(
        loaded.corpus,
        loaded.fingerprint,
        1,
        DirectoryChunkConfig {
            strategy: ChunkingStrategy::Heading,
            max_tokens: 64,
            overlap: 16,
        },
    )?;

    let (status, info) = request(state.clone(), "GET", "/api/info", "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(info["collection_name"], "phase11-heading-test");
    assert_eq!(
        info["chunking"],
        serde_json::json!({
            "strategy": "heading",
            "max_tokens": 64,
            "overlap": 16
        })
    );

    let (status, semantic) = request(
        state.clone(),
        "POST",
        "/api/search/semantic",
        r#"{"query":"reverse a posted receipt","top_k":5}"#,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let result = semantic["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|result| result["relative_path"] == "manual.md")
        .expect("manual result");
    assert_eq!(
        result["passage_metadata"]["section_heading"],
        "Receipt Reversal"
    );
    assert_eq!(
        result["passage_metadata"]["heading_path"],
        serde_json::json!(["Receiving Manual", "Receipt Reversal"])
    );
    assert_eq!(result["passage_metadata"]["chunking_strategy"], "heading");
    assert!(result["passage_metadata"]["line_start"].is_number());
    assert!(result["passage_metadata"]["line_end"].is_number());
    assert!(result["passage_metadata"]["token_count"].is_number());

    let (status, hybrid) = request(
        state.clone(),
        "POST",
        "/api/search/hybrid",
        r#"{"query":"SPEC-900","top_k":5}"#,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(hybrid["identifier"]["mode"], "identifier_only");
    assert_eq!(hybrid["identifier"]["found"], true);
    assert_eq!(
        hybrid["results"][0]["passage_metadata"]["section_heading"],
        "Inspection Failure"
    );
    assert_eq!(
        hybrid["results"][0]["passage_metadata"]["heading_path"],
        serde_json::json!(["Receiving Manual", "Inspection Failure"])
    );
    Ok(())
}

#[tokio::test]
async fn configured_tail_and_context_are_exposed_through_the_api() -> Result<()> {
    let root = TempDir::new("configured-context");
    write_text(
        root.path(),
        "manual.md",
        "# Larkspur Runbook\n\n## Installation — PMP-101\n\nStop the target service and replace the data directory. Start the replacement server with the restored files and open the login page. Run the smoke query and compare the row count with the backup manifest. The service owner must approve the restore before the port is reopened to users. Keep the previous data directory in a protected location until the replacement has passed the smoke check. Record the restore window, the backup timestamp, and the row count in the incident record. If the restore fails, keep the logs and escalate to the database owner. The real restore is complete only after the service owner signs the incident record.\n\nRecord PMP-101 and verify the login page.\n\n## Natural section\n\nCall the shift lead.\n",
    );
    let loaded = load_directory(root.path(), Some("phase13-api-test"), &[])?;
    let config = DirectoryPassageConfig {
        chunking: DirectoryChunkConfig {
            strategy: ChunkingStrategy::Heading,
            max_tokens: 128,
            overlap: 0,
        },
        tail_balancing: TailBalancingConfig {
            enabled: true,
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
    };
    let (state, _) =
        AppState::load_directory_configured(loaded.corpus, loaded.fingerprint, 1, config)?;
    let (status, info) = request(state.clone(), "GET", "/api/info", "").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(info["tail_balancing"]["enabled"], true);
    assert_eq!(info["tail_balancing"]["minimum_tail_tokens"], 32);
    assert_eq!(
        info["context_enrichment"]["semantic"]["policy"],
        "heading-hierarchy"
    );
    assert_eq!(info["context_enrichment"]["semantic"]["max_tokens"], 48);
    assert_eq!(
        info["context_enrichment"]["bm25"]["policy"],
        "heading-hierarchy"
    );
    assert!(info["context_budget_policy"]
        .as_str()
        .is_some_and(|policy| policy.contains("preserve")));
    assert_eq!(info["context_statistics"]["tail_balanced_passages"], 2);
    assert!(info["context_statistics"]["semantic_context_passages"]
        .as_u64()
        .is_some_and(|count| count > 0));
    assert!(info["context_statistics"]["bm25_context_passages"]
        .as_u64()
        .is_some_and(|count| count > 0));
    assert!(info["passage_transform_version"]
        .as_str()
        .is_some_and(|version| version.starts_with("phase13-")));

    let (status, semantic) = request(
        state.clone(),
        "POST",
        "/api/search/semantic",
        r#"{"query":"verify the login page","top_k":5}"#,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let result = semantic["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|result| result["passage_metadata"]["section_heading"] == "Installation — PMP-101")
        .expect("installation result");
    let metadata = &result["passage_metadata"];
    assert_eq!(metadata["tail_balanced"], true);
    assert!(metadata["semantic_input"]
        .as_str()
        .is_some_and(|input| input.contains("Larkspur Runbook > Installation — PMP-101")));
    assert!(metadata["bm25_input"]
        .as_str()
        .is_some_and(|input| input.contains("Larkspur Runbook > Installation — PMP-101")));
    assert!(metadata["context"]["semantic_prefix"]
        .as_str()
        .is_some_and(|prefix| prefix.ends_with("\n\n")));
    assert!(metadata["context"]["semantic_prefix_tokens"]
        .as_u64()
        .is_some_and(|tokens| tokens > 0));
    assert!(metadata["context"]["bm25_terms"]
        .as_u64()
        .is_some_and(|terms| terms > 0));
    Ok(())
}
