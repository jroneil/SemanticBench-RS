//! Compute deterministic hashes of complete chunking output.
//!
//! This lets the Phase 12 optimization verify output parity on large private
//! collections without publishing their document text. The hash covers every
//! observable field of every chunk plus document identity and ordering.
use semanticbench::{
    chunking::{chunk_document, ChunkingStrategy, DirectoryChunkConfig},
    source::load_directory,
    Embedder, Result,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

fn main() -> Result<()> {
    let mut root = PathBuf::from("datasets/chunking/docs");
    let mut dataset = "larkspur-works-docs-v1".to_owned();
    let mut requested: Option<DirectoryChunkConfig> = None;
    let mut args = std::env::args().skip(1);
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--root" => root = PathBuf::from(args.next().ok_or("--root needs a path")?),
            "--dataset" => dataset = args.next().ok_or("--dataset needs a name")?,
            "--strategy" => {
                let name = args.next().ok_or("--strategy needs fixed or heading")?;
                let strategy = name
                    .parse::<ChunkingStrategy>()
                    .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
                requested = Some(DirectoryChunkConfig {
                    strategy,
                    max_tokens: 128,
                    overlap: 0,
                });
            }
            "--tokens" => {
                let tokens = args
                    .next()
                    .ok_or("--tokens needs a number")?
                    .parse::<usize>()?;
                let strategy = requested
                    .map(|c| c.strategy)
                    .unwrap_or(ChunkingStrategy::Heading);
                requested = Some(DirectoryChunkConfig {
                    strategy,
                    max_tokens: tokens,
                    overlap: 0,
                });
            }
            "--overlap" => {
                let overlap = args
                    .next()
                    .ok_or("--overlap needs a number")?
                    .parse::<usize>()?;
                let strategy = requested
                    .map(|c| c.strategy)
                    .unwrap_or(ChunkingStrategy::Heading);
                let tokens = requested.map(|c| c.max_tokens).unwrap_or(128);
                requested = Some(DirectoryChunkConfig {
                    strategy,
                    max_tokens: tokens,
                    overlap,
                });
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }
    let loaded = load_directory(&root, Some(&dataset), &[])?;
    let model = Embedder::load()?;
    let tokenizer = model.tokenizer();
    let configurations = match requested {
        Some(config) => vec![config],
        None => vec![
            DirectoryChunkConfig {
                strategy: ChunkingStrategy::Fixed,
                max_tokens: 128,
                overlap: 0,
            },
            DirectoryChunkConfig {
                strategy: ChunkingStrategy::Fixed,
                max_tokens: 128,
                overlap: 16,
            },
            DirectoryChunkConfig {
                strategy: ChunkingStrategy::Heading,
                max_tokens: 128,
                overlap: 0,
            },
            DirectoryChunkConfig {
                strategy: ChunkingStrategy::Heading,
                max_tokens: 128,
                overlap: 16,
            },
            DirectoryChunkConfig {
                strategy: ChunkingStrategy::Heading,
                max_tokens: 254,
                overlap: 32,
            },
        ],
    };
    let mut results = Vec::new();
    for config in configurations {
        let mut hasher = Sha256::new();
        feed(&mut hasher, b"semanticbench-chunk-output-v1");
        feed(&mut hasher, loaded.corpus.dataset_id.as_bytes());
        feed(&mut hasher, strategy_name(config.strategy).as_bytes());
        feed(&mut hasher, &config.max_tokens.to_le_bytes());
        feed(&mut hasher, &config.overlap.to_le_bytes());
        let mut passages = 0usize;
        for document in &loaded.corpus.documents {
            let metadata = document
                .metadata
                .as_ref()
                .expect("directory document must have metadata");
            let is_markdown = metadata.extension.eq_ignore_ascii_case("md");
            feed(&mut hasher, document.id.as_bytes());
            feed(&mut hasher, document.title.as_bytes());
            for (index, chunk) in chunk_document(&document.text, &tokenizer, is_markdown, config)?
                .into_iter()
                .enumerate()
            {
                passages += 1;
                feed(&mut hasher, &index.to_le_bytes());
                feed(&mut hasher, chunk.text.as_bytes());
                feed(&mut hasher, &chunk.start_byte.to_le_bytes());
                feed(&mut hasher, &chunk.end_byte.to_le_bytes());
                feed(&mut hasher, &chunk.token_count.to_le_bytes());
                match &chunk.section_heading {
                    Some(value) => {
                        feed(&mut hasher, &[1]);
                        feed(&mut hasher, value.as_bytes());
                    }
                    None => feed(&mut hasher, &[0]),
                }
                feed(
                    &mut hasher,
                    &(chunk.heading_path.len() as u64).to_le_bytes(),
                );
                for heading in &chunk.heading_path {
                    feed(&mut hasher, heading.as_bytes());
                }
                feed(&mut hasher, &chunk.line_start.to_le_bytes());
                feed(&mut hasher, &chunk.line_end.to_le_bytes());
                feed(&mut hasher, strategy_name(chunk.strategy).as_bytes());
            }
        }
        results.push(json!({
            "id": format!("{}-{}-{}", strategy_name(config.strategy), config.max_tokens, config.overlap),
            "strategy": config.strategy,
            "max_tokens": config.max_tokens,
            "overlap": config.overlap,
            "documents": loaded.corpus.documents.len(),
            "passages": passages,
            "sha256": format!("{:x}", hasher.finalize())
        }));
    }
    let report = json!({
        "dataset": loaded.corpus.dataset_id,
        "documents": loaded.corpus.documents.len(),
        "source_bytes": loaded.source_bytes,
        "configurations": results
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&Value::Object(report.as_object().unwrap().clone()))?
    );
    Ok(())
}

fn strategy_name(strategy: ChunkingStrategy) -> &'static str {
    match strategy {
        ChunkingStrategy::Fixed => "fixed",
        ChunkingStrategy::Heading => "heading",
    }
}

fn feed(hasher: &mut Sha256, bytes: &[u8]) {
    hasher.update((bytes.len() as u64).to_le_bytes());
    hasher.update(bytes);
}
