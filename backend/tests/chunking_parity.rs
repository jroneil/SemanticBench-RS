use semanticbench::{
    chunking::{chunk_document, ChunkingStrategy, DirectoryChunkConfig},
    source::load_directory,
    Embedder, Result,
};
use serde_json::{json, Value};
use std::path::PathBuf;

#[test]
fn optimized_chunking_matches_phase11_snapshot() -> Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../datasets/chunking/docs");
    let loaded = load_directory(&root, Some("larkspur-works-docs-v1"), &[])?;
    let model = Embedder::load()?;
    let tokenizer = model.tokenizer();
    let configurations = [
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
    ];
    let mut snapshots = Vec::new();
    for config in configurations {
        let mut documents = Vec::new();
        for document in &loaded.corpus.documents {
            let metadata = document
                .metadata
                .as_ref()
                .expect("directory document must have source metadata");
            let is_markdown = metadata.extension.eq_ignore_ascii_case("md");
            let chunks = chunk_document(&document.text, &tokenizer, is_markdown, config)?
                .into_iter()
                .enumerate()
                .map(|(index, chunk)| {
                    json!({
                        "index": index,
                        "text": chunk.text,
                        "start_byte": chunk.start_byte,
                        "end_byte": chunk.end_byte,
                        "token_count": chunk.token_count,
                        "section_heading": chunk.section_heading,
                        "heading_path": chunk.heading_path,
                        "line_start": chunk.line_start,
                        "line_end": chunk.line_end,
                        "strategy": chunk.strategy
                    })
                })
                .collect::<Vec<_>>();
            documents.push(json!({
                "document_id": document.id,
                "title": document.title,
                "chunks": chunks
            }));
        }
        snapshots.push(json!({
            "configuration": {
                "strategy": config.strategy,
                "max_tokens": config.max_tokens,
                "overlap": config.overlap
            },
            "documents": documents
        }));
    }
    let actual = json!({
        "dataset_id": loaded.corpus.dataset_id,
        "configurations": snapshots
    });
    let expected: Value =
        serde_json::from_str(include_str!("fixtures/phase11-chunking-snapshot.json"))?;
    assert_eq!(actual, expected);
    Ok(())
}
