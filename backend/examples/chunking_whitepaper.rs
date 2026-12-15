//! Print actual chunk boundaries for the Phase 11A white paper illustrations.
//!
//! Usage:
//!   cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
//!     --example chunking_whitepaper -- datasets/chunking/docs/operations/receiving.md
//!
//! The example uses the same `chunk_document` implementation as the directory
//! indexer and the five configurations used by `evaluate_chunking`.
use semanticbench::{
    chunking::{chunk_document, ChunkingStrategy, DirectoryChunkConfig},
    Embedder, Result,
};
use serde::Serialize;
use std::{env, fs};

#[derive(Clone, Copy)]
struct Experiment {
    id: &'static str,
    strategy: ChunkingStrategy,
    requested_max_tokens: usize,
    max_tokens: usize,
    overlap: usize,
    note: Option<&'static str>,
}

const EXPERIMENTS: [Experiment; 5] = [
    Experiment {
        id: "fixed-128-0",
        strategy: ChunkingStrategy::Fixed,
        requested_max_tokens: 128,
        max_tokens: 128,
        overlap: 0,
        note: None,
    },
    Experiment {
        id: "fixed-128-16",
        strategy: ChunkingStrategy::Fixed,
        requested_max_tokens: 128,
        max_tokens: 128,
        overlap: 16,
        note: None,
    },
    Experiment {
        id: "heading-128-0",
        strategy: ChunkingStrategy::Heading,
        requested_max_tokens: 128,
        max_tokens: 128,
        overlap: 0,
        note: None,
    },
    Experiment {
        id: "heading-128-16",
        strategy: ChunkingStrategy::Heading,
        requested_max_tokens: 128,
        max_tokens: 128,
        overlap: 16,
        note: None,
    },
    Experiment {
        id: "heading-254-32",
        strategy: ChunkingStrategy::Heading,
        requested_max_tokens: 256,
        max_tokens: 254,
        overlap: 32,
        note: Some(
            "Requested 256-token target reduced to 254 content tokens because the model input limit is 256 tokens including two special tokens.",
        ),
    },
];

#[derive(Serialize)]
struct Report {
    source: String,
    source_lines: usize,
    description: &'static str,
    configurations: Vec<ConfigurationChunks>,
}

#[derive(Serialize)]
struct ConfigurationChunks {
    id: &'static str,
    strategy: String,
    requested_max_tokens: usize,
    max_tokens: usize,
    overlap: usize,
    note: Option<&'static str>,
    chunks: Vec<ChunkRecord>,
}

#[derive(Serialize)]
struct ChunkRecord {
    index: usize,
    start_byte: usize,
    end_byte: usize,
    token_count: usize,
    line_start: usize,
    line_end: usize,
    section_heading: Option<String>,
    heading_path: Vec<String>,
    text: String,
}

fn main() -> Result<()> {
    let source = env::args()
        .nth(1)
        .unwrap_or_else(|| "datasets/chunking/docs/operations/receiving.md".to_owned());
    let text = fs::read_to_string(&source)?;
    let model = Embedder::load()?;
    let tokenizer = model.tokenizer();
    let mut configurations = Vec::with_capacity(EXPERIMENTS.len());
    for experiment in EXPERIMENTS {
        let config = DirectoryChunkConfig {
            strategy: experiment.strategy,
            max_tokens: experiment.max_tokens,
            overlap: experiment.overlap,
        };
        let chunks = chunk_document(&text, &tokenizer, true, config)?
            .into_iter()
            .enumerate()
            .map(|(index, chunk)| ChunkRecord {
                index,
                start_byte: chunk.start_byte,
                end_byte: chunk.end_byte,
                token_count: chunk.token_count,
                line_start: chunk.line_start,
                line_end: chunk.line_end,
                section_heading: chunk.section_heading,
                heading_path: chunk.heading_path,
                text: chunk.text,
            })
            .collect();
        configurations.push(ConfigurationChunks {
            id: experiment.id,
            strategy: experiment.strategy.to_string(),
            requested_max_tokens: experiment.requested_max_tokens,
            max_tokens: experiment.max_tokens,
            overlap: experiment.overlap,
            note: experiment.note,
            chunks,
        });
    }
    let report = Report {
        source,
        source_lines: text.lines().count(),
        description: "Actual chunk outputs for the Phase 11A white paper. Not a benchmark run.",
        configurations,
    };
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
