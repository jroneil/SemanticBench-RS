use semanticbench::{
    api::{router, AppState},
    source::{self, SourceConfig},
    Result,
};
use std::{
    env,
    net::{IpAddr, SocketAddr},
    time::Instant,
};
#[tokio::main]
async fn main() -> Result<()> {
    let source = SourceConfig::from_env()?;
    let limit = env::var("SEMANTIC_CONCURRENCY")
        .unwrap_or_else(|_| "1".into())
        .parse::<usize>()?;
    let host = env::var("LISTEN_ADDRESS")
        .unwrap_or_else(|_| "127.0.0.1".into())
        .parse::<IpAddr>()?;
    let port = env::var("PORT")
        .unwrap_or_else(|_| "8080".into())
        .parse::<u16>()?;
    let (state, times) = match source {
        SourceConfig::Synthetic {
            dataset_path,
            semantic_index_path,
            bm25_index_path,
        } => AppState::load(&dataset_path, &semantic_index_path, &bm25_index_path, limit)?,
        SourceConfig::Directory {
            document_root,
            dataset_name,
            exclude,
            chunking,
        } => {
            let discovery = Instant::now();
            let loaded = source::load_directory(&document_root, dataset_name.as_deref(), &exclude)?;
            let discovery_ms = discovery.elapsed().as_secs_f64() * 1000.0;
            for warning in &loaded.warnings {
                eprintln!("warning: {warning}");
            }
            println!(
                "documents: discovered {} documents from {} candidate files in {:.2} ms; skipped empty {}, unsupported {}, hidden {}, excluded {}, symlinks {}",
                loaded.stats.documents,
                loaded.stats.candidate_files,
                discovery_ms,
                loaded.stats.skipped_empty,
                loaded.stats.skipped_unsupported,
                loaded.stats.skipped_hidden,
                loaded.stats.skipped_excluded,
                loaded.stats.skipped_symlinks
            );
            println!(
                "indexing: building semantic, BM25 and hybrid indexes in memory for {} documents",
                loaded.stats.documents
            );
            AppState::load_directory(loaded.corpus, loaded.fingerprint, limit, chunking)?
        }
    };
    let listener = tokio::net::TcpListener::bind(SocketAddr::new(host, port)).await?;
    println!(
        "source: {}; collection: {}; documents: {}; passages: {}",
        state.source_type(),
        state.collection_name(),
        state.document_count(),
        state.passage_count()
    );
    let (strategy, max_tokens, overlap) = state.chunking();
    println!("chunking: {strategy}; max tokens: {max_tokens}; overlap: {overlap}");
    if let Some(index_build_ms) = state.index_build_ms() {
        println!("index build: {index_build_ms:.2} ms");
    }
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
