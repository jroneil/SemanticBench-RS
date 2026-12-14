use semanticbench::{
    bm25::{Index, Parameters},
    search::load_corpus,
    Result,
};
use std::{env, io, path::PathBuf, time::Instant};
fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (corpus, fingerprint) =
        load_corpus(&root.join("../datasets/manufacturing/documents.json"))?;
    let path = root.join("indexes/manufacturing-bm25-v1.json");
    let params = Parameters::default();
    let cold = Instant::now();
    match args.first().map(String::as_str) {
        Some("build") | Some("rebuild") if args.len() == 1 => {
            if args[0] == "build" && path.exists() {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "index exists; use rebuild",
                )
                .into());
            }
            let index = Index::build(&corpus, fingerprint, params)?;
            let ms = cold.elapsed().as_secs_f64() * 1000.;
            index.save(&path)?;
            println!(
                "Indexed {} documents, {} passages; vocabulary: {}; k1={:.1}, b={:.2}",
                index.document_count,
                index.passages.len(),
                index.document_frequencies.len(),
                params.k1,
                params.b
            );
            println!(
                "Index creation: {ms:.2} ms; index size: {} bytes",
                std::fs::metadata(&path)?.len()
            );
        }
        Some("search") if args.len() == 2 || (args.len() == 4 && args[2] == "--top-k") => {
            let k = if args.len() == 4 { args[3].parse()? } else { 5 };
            let index = Index::load(&path, &corpus, &fingerprint, params)?;
            let load = cold.elapsed().as_secs_f64() * 1000.;
            let start = Instant::now();
            let hits = index.search(&args[1], k)?;
            let ms = start.elapsed().as_secs_f64() * 1000.;
            println!("Loaded {} documents, {} passages; vocabulary: {}; index size: {} bytes; k1={:.1}, b={:.2}",index.document_count,index.passages.len(),index.document_frequencies.len(),std::fs::metadata(&path)?.len(),params.k1,params.b);
            println!(
                "Index load and validation: {load:.2} ms; query: {}; search: {ms:.2} ms",
                args[1]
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
                "usage: bm25_search build|rebuild | search QUERY [--top-k N]",
            )
            .into())
        }
    }
    Ok(())
}
