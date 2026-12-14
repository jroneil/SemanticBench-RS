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
