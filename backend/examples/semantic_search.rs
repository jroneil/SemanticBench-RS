use semanticbench::{
    search::{load_corpus, timed_search, ChunkConfig, Index},
    Embedder, Result,
};
use std::{env, io, path::PathBuf, time::Instant};
fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let corpus_path = root.join("../datasets/manufacturing/documents.json");
    let index_path = root.join("indexes/manufacturing-v1.json");
    let config = ChunkConfig {
        max_tokens: 128,
        overlap: 16,
    };
    let (corpus, fingerprint) = load_corpus(&corpus_path)?;
    let start = Instant::now();
    let model = Embedder::load()?;
    println!(
        "Model load: {:.2} ms",
        start.elapsed().as_secs_f64() * 1000.
    );
    match args.first().map(String::as_str) {
        Some("build") | Some("rebuild") if args.len() == 1 => {
            if args[0] == "build" && index_path.exists() {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "index exists; use rebuild",
                )
                .into());
            }
            let start = Instant::now();
            let index = Index::build(&model, &corpus, fingerprint, config)?;
            let elapsed = start.elapsed().as_secs_f64() * 1000.;
            index.save(&index_path)?;
            println!(
                "Indexed {} documents, {} passages, {} dimensions",
                index.document_count,
                index.passages.len(),
                index.dimensions
            );
            println!(
                "Index creation: {:.2} ms; index size: {} bytes",
                elapsed,
                std::fs::metadata(&index_path)?.len()
            );
            println!("Index: {}", index_path.display());
        }
        Some("search") if args.len() == 2 || (args.len() == 4 && args[2] == "--top-k") => {
            let k = if args.len() == 4 {
                args[3].parse::<usize>()?
            } else {
                5
            };
            let index = Index::load(
                &index_path,
                &corpus,
                &fingerprint,
                config,
                &model.tokenizer(),
            )?;
            println!(
                "Loaded {} documents, {} passages, {} dimensions; index size: {} bytes",
                index.document_count,
                index.passages.len(),
                index.dimensions,
                std::fs::metadata(&index_path)?.len()
            );
            let (hits, embed_ms, rank_ms) = timed_search(&index, &model, &args[1], k)?;
            println!(
                "Query: {}\nQuery embedding: {:.2} ms; ranking: {:.2} ms",
                args[1], embed_ms, rank_ms
            );
            for (i, hit) in hits.iter().enumerate() {
                println!(
                    "{}. {} — {} [{}] {:.4}\n   {}",
                    i + 1,
                    hit.passage.document_id,
                    hit.passage.title,
                    hit.passage.passage_id,
                    hit.score,
                    hit.passage.text
                );
            }
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "usage: semantic_search build|rebuild | search QUERY [--top-k N]",
            )
            .into())
        }
    }
    Ok(())
}
