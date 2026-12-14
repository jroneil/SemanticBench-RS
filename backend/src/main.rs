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
