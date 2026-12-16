# Chapter 7: Axum REST API

> **Historical scope.** This chapter belongs to the Chapters 01–08 build sequence. The current checkout includes Phases 09–14. No `chapter-07` tag exists in this checkout. The historical Chapter 07 implementation revision is `d8d4fe402c5a44ef679a3e168a29ed69e69e9bdd` (`chapt7`); later Phase 10 directory changes in this checkout are not part of that historical state. For the current integrated application, see the [tutorial index](README.md) and the [Phase 14C reconciliation report](../docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md).

## Objectives and prerequisites

Expose the existing local semantic and BM25 searches through HTTP without loading the model or rebuilding indexes on every request. Complete Chapters 1–6, have Rust/Cargo and `curl`, and cache the pinned model and Cargo dependencies. [Axum](https://docs.rs/axum/0.8.9/axum/) routes HTTP requests to handlers; [Tokio](https://docs.rs/tokio/1.54.2/tokio/) supplies the asynchronous runtime and TCP listener. The manifest pins Axum 0.8.9 and Tokio 1.54.2; Tower 0.5.3 and http-body-util 0.1.3 support tests. `Cargo.lock` records the complete dependency set.

## A first Axum server

This complete [simple_api.rs](../backend/examples/simple_api.rs) has no model or index. A router maps methods and paths to handlers; `Json` deserializes the echo request and serializes replies. The shared `Arc<AtomicUsize>` state counts calls safely, and Tokio runs the listener.

```rust
use axum::{
    extract::State,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};
#[derive(Clone)]
struct App {
    requests: Arc<AtomicUsize>,
}
#[derive(Deserialize)]
struct Message {
    message: String,
}
#[derive(Serialize)]
struct Reply {
    message: String,
    count: usize,
}
async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({"status":"ok"}))
}
async fn echo(State(app): State<App>, Json(input): Json<Message>) -> Json<Reply> {
    let count = app.requests.fetch_add(1, Ordering::Relaxed) + 1;
    Json(Reply {
        message: input.message,
        count,
    })
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let state = App {
        requests: Arc::new(AtomicUsize::new(0)),
    };
    let app = Router::new()
        .route("/health", get(health))
        .route("/echo", post(echo))
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8081").await?;
    println!("Listening on {}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
```

Run it in one terminal, then issue requests from another:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example simple_api
curl -sS http://127.0.0.1:8081/health
curl -sS -X POST http://127.0.0.1:8081/echo -H 'Content-Type: application/json' -d '{"message":"hello"}'
```

Actual output from the two requests was `{"status":"ok"}` and `{"message":"hello","count":1}`. Stop the example with Ctrl-C.

## Application design

```mermaid
flowchart LR
 C[HTTP client] --> A[Axum router and validation]
 A --> B[BM25 blocking worker]
 A --> G[Bounded semantic permits]
 G --> W[Blocking worker and model mutex]
 W --> S[Semantic index]
 B --> K[BM25 index]
 A --> D[Source documents]
```

At startup [AppState::load](../backend/src/api/mod.rs) reads the corpus, loads the pinned CPU model and validates both persisted indexes against the source and configuration. It also checks that both indexes contain the same document IDs, passage IDs and text. The state is held in an `Arc` and cloned cheaply into handlers. BM25 uses only its in-memory index; it never invokes the model. Requests do not rebuild indexes or reload model files.

CPU work runs in `spawn_blocking`, keeping long synchronous inference off Tokio's async workers. The model is behind a standard mutex: the Rust types compile as safely shareable through the mutex, and inference is serialized rather than assuming simultaneous access is safe. A semaphore limits accepted semantic jobs, including jobs waiting on that mutex. A full limit returns HTTP 503 rather than building an unlimited queue. The owned permit moves into the blocking task so it is held until work actually ends, even if the HTTP future is dropped. A configured limit greater than one allows multiple accepted jobs but the single model mutex still permits only one inference at a time. BM25 jobs do not acquire this semaphore or mutex. [Tokio's documentation](https://docs.rs/tokio/1.54.2/tokio/task/fn.spawn_blocking.html) explains why CPU work needs a separate concurrency bound.

## JSON contracts and endpoints

These are the actual request and response types from [api/mod.rs](../backend/src/api/mod.rs):

```rust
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
```

`timings` are milliseconds. Semantic `query_processing_ms` includes the untruncated token-limit check; `query_embedding_ms` is model inference and `ranking_ms` is the linear scan. BM25 `query_processing_ms` is lexical tokenization, `query_embedding_ms` is `null`, and `ranking_ms` is scoring and sorting. `total_ms` measures the server-side search operation including scheduling and result construction; it does not include HTTP parsing, serialization or client transport. The compare response contains both complete responses and a separate total. Scores are labeled `cosine similarity` or `BM25 relevance score`, not probabilities or comparable scales.

| Endpoint | Behavior |
|---|---|
| `GET /api/health` | Status and readiness flags; startup requires all components. |
| `GET /api/info` | Version, model revision, dataset, counts, methods and index versions. |
| `POST /api/search/semantic` | Ranked semantic passages. |
| `POST /api/search/bm25` | Ranked keyword passages; no model call. |
| `POST /api/search/compare` | Separate semantic and BM25 results and timings. |
| `GET /api/documents` | Document IDs and titles. |
| `GET /api/documents/{id}` | Original source document; unknown IDs return 404. |

Search requests require `query` and integer `top_k` between 1 and 50. JSON bodies are limited to 8,192 bytes and queries to 2,048 UTF-8 bytes. Semantic queries are independently checked without truncation against 256 model tokens including special tokens. These modest limits bound this tutorial's work and inputs. Empty queries, malformed JSON, extra fields and invalid values return 400; oversized bodies return 413; unknown endpoints or documents return 404; unsupported methods return 405; capacity exhaustion or a component failure returns 503. Error bodies have the form `{"error":"..."}` and omit internal paths and stack traces.

## Start the complete server

The entry point is [main.rs](../backend/src/main.rs). It reads simple environment variables and uses Ctrl-C for graceful shutdown. The complete source is:

```rust
use semanticbench::{
    api::{router, AppState},
    Result,
};
use std::{
    env,
    net::{IpAddr, SocketAddr},
    path::PathBuf,
};
#[tokio::main]
async fn main() -> Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let get_path =
        |key: &str, default: PathBuf| env::var_os(key).map(PathBuf::from).unwrap_or(default);
    let corpus = get_path(
        "DATASET_PATH",
        root.join("../datasets/manufacturing/documents.json"),
    );
    let sem = get_path(
        "SEMANTIC_INDEX_PATH",
        root.join("indexes/manufacturing-v1.json"),
    );
    let bm = get_path(
        "BM25_INDEX_PATH",
        root.join("indexes/manufacturing-bm25-v1.json"),
    );
    let limit = env::var("SEMANTIC_CONCURRENCY")
        .unwrap_or_else(|_| "1".into())
        .parse::<usize>()?;
    let host = env::var("LISTEN_ADDRESS")
        .unwrap_or_else(|_| "127.0.0.1".into())
        .parse::<IpAddr>()?;
    let port = env::var("PORT")
        .unwrap_or_else(|_| "8080".into())
        .parse::<u16>()?;
    let (state, times) = AppState::load(&corpus, &sem, &bm, limit)?;
    let listener = tokio::net::TcpListener::bind(SocketAddr::new(host, port)).await?;
    println!(
        "startup: model {:.2} ms; indexes {:.2} ms; total {:.2} ms; listening {}",
        times.model_ms,
        times.indexes_ms,
        times.total_ms,
        listener.local_addr()?
    );
    axum::serve(listener, router(state))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
```

Build both indexes once before starting. `build` refuses to overwrite an existing file; use `rebuild` to replace a stale index deliberately.

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example semantic_search -- build
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example bm25_search -- build
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

The server defaults to `127.0.0.1:8080`. Set `LISTEN_ADDRESS`, `PORT`, `DATASET_PATH`, `SEMANTIC_INDEX_PATH`, `BM25_INDEX_PATH`, and `SEMANTIC_CONCURRENCY` (1–64; default 1) to override defaults. Startup fails if an index is missing, stale, incompatible or covers different passage text. After caching dependencies, model and indexes, the commands work offline. In the recorded run port 8080 was occupied, so `PORT=18080` was used. The tutorial API is an educational local demonstration with synthetic documents.

## HTTP walkthrough

The following requests use the default port; set `PORT=18080` and replace the port below if 8080 is occupied:

```sh
curl -sS http://127.0.0.1:8080/api/health
curl -sS http://127.0.0.1:8080/api/info
curl -sS http://127.0.0.1:8080/api/documents
curl -sS http://127.0.0.1:8080/api/documents/CAL-002
curl -sS -X POST http://127.0.0.1:8080/api/search/semantic -H 'Content-Type: application/json' -d '{"query":"vendor sent us bad parts","top_k":2}'
curl -sS -X POST http://127.0.0.1:8080/api/search/bm25 -H 'Content-Type: application/json' -d '{"query":"vendor sent us bad parts","top_k":2}'
curl -sS -X POST http://127.0.0.1:8080/api/search/compare -H 'Content-Type: application/json' -d '{"query":"vendor sent us bad parts","top_k":2}'
```

Actual health and information responses from the offline server were:

```json
{"bm25_ready":true,"model_ready":true,"semantic_ready":true,"status":"ok"}
{"bm25_parameters":{"b":0.75,"k1":1.2},"dataset_id":"synthetic-manufacturing-v1","dimensions":384,"document_count":48,"index_format_versions":{"bm25":1,"semantic":1},"methods":["semantic","bm25"],"model":"sentence-transformers/all-MiniLM-L6-v2","passage_count":48,"revision":"1110a243fdf4706b3f48f1d95db1a4f5529b4d41","version":"0.1.0"}
```

`GET /api/documents` returned 48 entries. The actual individual document response was:

```json
{"id":"CAL-002","title":"Calibration Failure Procedure","text":"If a measuring device fails a calibration check, isolate the instrument and document the as-found readings. Arrange adjustment and repeat verification before release."}
```

The first recorded semantic search response was:

```json
{
  "query": "vendor sent us bad parts",
  "method": "semantic",
  "top_k": 2,
  "returned_count": 2,
  "score_meaning": "cosine similarity",
  "results": [
    {
      "rank": 1,
      "document_id": "NCR-004",
      "passage_id": "NCR-004:0",
      "title": "Rework Authorization",
      "passage_text": "Obtain approved rework instructions before correcting a defective part. Reinspect against the original acceptance criteria.",
      "score": 0.5114675760269165
    },
    {
      "rank": 2,
      "document_id": "QIN-002",
      "passage_id": "QIN-002:0",
      "title": "Final Visual Inspection",
      "passage_text": "Check finished housings for cracks, sharp edges and surface damage before packing. Segregate suspect parts for quality review.",
      "score": 0.5094122290611267
    }
  ],
  "timings": {
    "query_processing_ms": 9.47767,
    "query_embedding_ms": 43.10451,
    "ranking_ms": 0.067781,
    "total_ms": 52.850178
  }
}
```

In the comparison, semantic ranked NCR-004 then QIN-002; BM25 ranked MNT-004 then QIN-002. The full actual JSON responses, including the separate scores and timings for three repeated calls per method, are saved in [chapter-07-observations.json](../benchmarks/chapter-07-observations.json). The same server process handled all calls; its startup log appeared once and the handlers reuse state. Stop the server with Ctrl-C; graceful shutdown completed successfully in the recorded run.

## Troubleshooting

- **Connection refused or `Backend unavailable`.** Confirm the Rust server is running on `127.0.0.1:8080`, check `GET /api/health`, and make sure the frontend's `BACKEND_URL` points at that port. Restart Next.js after changing it; see [RUN-AND-TEST](../docs/RUN-AND-TEST.md#c-running-the-application).
- **A relative dataset or index path fails.** Start the backend from the repository root (or supply resolved paths); the compiled defaults are resolved from the backend manifest, while environment values are resolved from the process working directory.
- **The backend exits because an index or model is missing.** Build the synthetic indexes with the documented examples and set the cached `HF_HOME`/offline configuration; use [RUN-AND-TEST](../docs/RUN-AND-TEST.md#b-first-time-setup).
- **A request returns 400.** Check the JSON body, the `query` byte limit, `top_k` range and that only `query`/`top_k` are present. `SearchRequest` rejects unknown fields.
- **A request returns 413 or 405.** The body exceeds 8192 bytes, or the HTTP method is not supported by that route. The exact [API reference](../docs/API.md) lists the routes and limits.

## Verification and preliminary observations

```sh
HF_HOME="$PWD/reference-python/.cache/huggingface" HF_HUB_OFFLINE=1 cargo test --release --manifest-path backend/Cargo.toml --locked --offline
cargo fmt --manifest-path backend/Cargo.toml --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings
```

[API tests](../backend/tests/api.rs) check JSON contracts, both searches and comparison against the existing direct search components, input errors, missing and incompatible indexes, documents, and concurrent requests exceeding the inference limit. They require the actual pinned model and both indexes; missing artifacts fail rather than being skipped. Existing embedding, parity, semantic and BM25 tests remain in the full suite.

On Ubuntu 26.04.1 x86_64 with Rust 1.100.0 and a release build, one startup recorded model load **139.56 ms**, index validation **220.41 ms**, and application state load **360.13 ms**. These exclude process startup and socket binding. Three sequential semantic calls recorded server search totals of 42.72–52.85 ms and localhost client elapsed times of 46.36–58.54 ms; BM25 server totals were 0.037–0.061 ms and client elapsed times were 0.96–1.07 ms. The result file contains query processing, embedding, ranking and individual HTTP times. Resident state avoids repeating model and index loading for each request; these small samples and different timing scopes do not constitute a controlled comparison with Chapters 5–6. Formal benchmarks remain Chapter 9.

If startup reports a missing or stale index, build or rebuild it with the matching corpus and cache. If a port is occupied, set `PORT` to an available one. If a semantic request gets 503, capacity is busy; retry after the current inference finishes. Relevance remains limited by the synthetic corpus and retrieval methods. Chapter 8 will build a small interface; no frontend changes are made here.

Phase 09 later adds `/api/search/hybrid`, `/api/search/compare-all` and additional identifier fields in hybrid results; see [the Phase 09 guide](../docs/09-identifier-aware-hybrid-retrieval.md). Phase 10 adds collection/source fields to `/api/info`, optional source metadata to directory documents and `relative_path` to document/search responses; see [the Phase 10 guide](../docs/10-configurable-document-directory.md). The semantic and BM25 endpoint behavior described here is unchanged.

## Chapter navigation

**Previous:** [Chapter 6 — BM25 keyword search](06-bm25-keyword-search.md) · **Tutorial index:** [tutorial/README.md](README.md) · **Next:** [Chapter 8 — Next.js search interface](08-nextjs-search-interface.md)
