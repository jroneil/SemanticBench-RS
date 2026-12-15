use semanticbench::{
    bm25,
    chunking::{
        chunk_document, chunk_document_with_passage_config, Chunk, ChunkingStrategy,
        DirectoryChunkConfig, DirectoryPassageConfig, TailBalancingConfig, MODEL_MAX_TOKENS,
    },
    hybrid,
    search::{Corpus, Document, DocumentMetadata, Index as SemanticIndex},
    Embedder, Result,
};
use tokenizers::{Tokenizer, TruncationParams};

fn prepared_tokenizer(model: &Embedder) -> Tokenizer {
    let mut tokenizer = model.tokenizer();
    tokenizer.with_padding(None);
    tokenizer
        .with_truncation(None::<TruncationParams>)
        .expect("disable truncation");
    tokenizer
}

fn line_for_byte(text: &str, byte: usize) -> usize {
    let prefix = &text.as_bytes()[..byte.min(text.len())];
    prefix
        .iter()
        .filter(|character| **character == b'\n')
        .count()
        + 1
}

fn assert_chunk_limits(chunks: &[Chunk], tokenizer: &Tokenizer, max_tokens: usize) -> Result<()> {
    for chunk in chunks {
        assert!(chunk.token_count <= max_tokens, "{}", chunk.token_count);
        assert_eq!(
            tokenizer.encode(chunk.text.as_str(), false)?.len(),
            chunk.token_count
        );
        assert!(
            tokenizer.encode(chunk.text.as_str(), true)?.len() <= MODEL_MAX_TOKENS,
            "special-token limit exceeded"
        );
        assert!(!chunk.text.trim().is_empty());
        if chunk.section_heading.is_some() {
            assert_eq!(chunk.heading_path.last(), chunk.section_heading.as_ref());
        } else {
            assert!(chunk.heading_path.is_empty());
        }
    }
    Ok(())
}

fn assert_locations(text: &str, chunks: &[Chunk]) {
    for chunk in chunks {
        assert_eq!(chunk.line_start, line_for_byte(text, chunk.start_byte));
        assert_eq!(
            chunk.line_end,
            line_for_byte(text, chunk.end_byte.saturating_sub(1))
        );
        assert_eq!(chunk.text, text[chunk.start_byte..chunk.end_byte]);
    }
}

fn config(strategy: ChunkingStrategy, max_tokens: usize, overlap: usize) -> DirectoryChunkConfig {
    DirectoryChunkConfig {
        strategy,
        max_tokens,
        overlap,
    }
}

#[test]
fn heading_chunks_preserve_structure_hierarchy_and_locations() -> Result<()> {
    let model = Embedder::load()?;
    let tokenizer = prepared_tokenizer(&model);
    let text = "\
# Field Manual

Intro paragraph.

## Receiving — Überprüfung

Receiving paragraph.

### Reversing a Receipt

- Step one
- Step two

| Field | Value |
| --- | --- |
| RCV-101 | receipt |

```text
# not a heading
reverse RCV-101
```

## Empty Section

### Child of Empty

Child body.

## Stock Counts

Tail paragraph.
";
    let chunks = chunk_document(
        text,
        &tokenizer,
        true,
        config(ChunkingStrategy::Heading, 128, 0),
    )?;
    assert_eq!(chunks.len(), 5);
    assert_eq!(chunks[0].section_heading.as_deref(), Some("Field Manual"));
    assert_eq!(chunks[0].heading_path, vec!["Field Manual".to_owned()]);
    assert_eq!(
        chunks[1].heading_path,
        vec![
            "Field Manual".to_owned(),
            "Receiving — Überprüfung".to_owned()
        ]
    );
    assert_eq!(
        chunks[2].heading_path,
        vec![
            "Field Manual".to_owned(),
            "Receiving — Überprüfung".to_owned(),
            "Reversing a Receipt".to_owned()
        ]
    );
    assert_eq!(
        chunks[3].heading_path,
        vec![
            "Field Manual".to_owned(),
            "Empty Section".to_owned(),
            "Child of Empty".to_owned()
        ]
    );
    assert_eq!(
        chunks[4].heading_path,
        vec!["Field Manual".to_owned(), "Stock Counts".to_owned()]
    );
    assert!(chunks
        .iter()
        .all(|chunk| chunk.section_heading.as_deref() != Some("Empty Section")));
    assert_eq!(chunks[3].section_heading.as_deref(), Some("Child of Empty"));
    assert!(chunks[3]
        .heading_path
        .iter()
        .any(|part| part == "Empty Section"));
    let child = &chunks[2];
    assert!(child.text.contains("- Step one"));
    assert!(child.text.contains("| RCV-101 | receipt |"));
    assert!(child.text.contains("```text"));
    assert!(child.text.contains("# not a heading"));
    assert!(child.text.contains("reverse RCV-101"));
    assert!(chunks
        .iter()
        .all(|chunk| chunk.strategy == ChunkingStrategy::Heading));
    assert_chunk_limits(&chunks, &tokenizer, 128)?;
    assert_locations(text, &chunks);
    Ok(())
}

#[test]
fn oversized_sections_and_long_paragraphs_keep_all_content() -> Result<()> {
    let model = Embedder::load()?;
    let tokenizer = prepared_tokenizer(&model);
    let text = format!(
        "# Long Section\n\n{}\n\n## Next\n\nTail.",
        "Long paragraph sentence. ".repeat(80)
    );
    let chunks = chunk_document(
        &text,
        &tokenizer,
        true,
        config(ChunkingStrategy::Heading, 32, 0),
    )?;
    assert!(chunks.len() > 2);
    assert_chunk_limits(&chunks, &tokenizer, 32)?;
    assert_locations(&text, &chunks);
    let title_chunks = chunks
        .iter()
        .filter(|chunk| chunk.section_heading.as_deref() == Some("Long Section"))
        .collect::<Vec<_>>();
    assert!(title_chunks.len() > 1);
    assert!(title_chunks[0].text.starts_with("# Long Section"));
    let combined = title_chunks
        .iter()
        .map(|chunk| chunk.text.as_str())
        .collect::<String>();
    assert_eq!(combined.matches("Long paragraph sentence.").count(), 80);
    let next = chunks
        .iter()
        .find(|chunk| chunk.section_heading.as_deref() == Some("Next"))
        .expect("next section");
    assert!(next.text.contains("Tail."));
    Ok(())
}

#[test]
fn plain_text_fallback_preserves_unicode_and_identifiers() -> Result<()> {
    let model = Embedder::load()?;
    let tokenizer = prepared_tokenizer(&model);
    let text = "Café calibration — 温度 check.\n\n# Not a Markdown heading\n\nSPEC-900 must stay intact in this paragraph.\n\nFinal paragraph.\n";
    let chunks = chunk_document(
        text,
        &tokenizer,
        false,
        config(ChunkingStrategy::Heading, 64, 0),
    )?;
    assert!(!chunks.is_empty());
    assert!(chunks
        .iter()
        .all(|chunk| chunk.section_heading.is_none() && chunk.heading_path.is_empty()));
    let combined = chunks
        .iter()
        .map(|chunk| chunk.text.as_str())
        .collect::<String>();
    assert!(combined.contains("Café calibration — 温度 check."));
    assert!(combined.contains("# Not a Markdown heading"));
    assert!(combined.contains("SPEC-900"));
    assert_chunk_limits(&chunks, &tokenizer, 64)?;
    assert_locations(text, &chunks);
    Ok(())
}

#[test]
fn overlap_is_deterministic_and_does_not_cross_headings() -> Result<()> {
    let model = Embedder::load()?;
    let tokenizer = prepared_tokenizer(&model);
    let text = format!(
        "# First Section\n\n{}\n\nEND-101 final token.\n\n## Second Section\n\n{}",
        "alpha beta gamma delta epsilon. ".repeat(40),
        "zeta eta theta iota kappa. ".repeat(40)
    );
    for strategy in [ChunkingStrategy::Fixed, ChunkingStrategy::Heading] {
        let chunks = chunk_document(&text, &tokenizer, true, config(strategy, 32, 16))?;
        let again = chunk_document(&text, &tokenizer, true, config(strategy, 32, 16))?;
        assert_eq!(chunks, again);
        assert_chunk_limits(&chunks, &tokenizer, 32)?;
        assert_locations(&text, &chunks);
    }
    let heading_chunks = chunk_document(
        &text,
        &tokenizer,
        true,
        config(ChunkingStrategy::Heading, 32, 16),
    )?;
    let mut saw_overlap = false;
    for pair in heading_chunks.windows(2) {
        assert!(
            pair[0].line_start <= pair[1].line_start,
            "chunk order must be deterministic"
        );
        if pair[0].heading_path == pair[1].heading_path {
            if pair[1].start_byte < pair[0].end_byte {
                saw_overlap = true;
            }
        } else {
            assert!(
                pair[1].start_byte >= pair[0].end_byte,
                "heading overlap must not cross sections"
            );
        }
    }
    assert!(saw_overlap, "expected overlap inside a long section");
    let first_section = heading_chunks
        .iter()
        .filter(|chunk| chunk.section_heading.as_deref() == Some("First Section"))
        .map(|chunk| chunk.text.as_str())
        .collect::<String>();
    assert!(first_section.contains("alpha beta gamma"));
    assert!(first_section.contains("END-101"));
    let second_section = heading_chunks
        .iter()
        .filter(|chunk| chunk.section_heading.as_deref() == Some("Second Section"))
        .map(|chunk| chunk.text.as_str())
        .collect::<String>();
    assert!(second_section.contains("zeta eta theta"));
    assert!(!second_section.contains("END-101"));
    assert!(!first_section.contains("zeta eta theta"));
    for chunk in &heading_chunks {
        if chunk.section_heading.as_deref() == Some("Second Section") {
            assert!(!chunk.text.contains("END-101"));
        }
    }
    Ok(())
}

#[test]
fn invalid_chunking_configuration_is_rejected() -> Result<()> {
    let model = Embedder::load()?;
    let tokenizer = prepared_tokenizer(&model);
    let text = "# Title\n\nBody.";
    for invalid in [
        config(ChunkingStrategy::Heading, 0, 0),
        config(ChunkingStrategy::Heading, 255, 0),
        config(ChunkingStrategy::Fixed, 32, 32),
        config(ChunkingStrategy::Fixed, 32, 40),
    ] {
        assert!(invalid.validate().is_err());
        assert!(chunk_document(text, &tokenizer, true, invalid).is_err());
    }
    assert!("unknown".parse::<ChunkingStrategy>().is_err());
    assert_eq!(
        DirectoryChunkConfig::default().strategy,
        ChunkingStrategy::Heading
    );
    assert_eq!(DirectoryChunkConfig::default().max_tokens, 128);
    assert_eq!(DirectoryChunkConfig::default().overlap, 0);
    Ok(())
}

#[test]
fn directory_index_alignment_and_hybrid_compatibility() -> Result<()> {
    let model = Embedder::load()?;
    let text = format!(
        "# Receiving\n\n## Reversing\n\nUse RCV-101 to reverse a posted receipt. {}",
        "Policy text. ".repeat(20)
    );
    let corpus = Corpus {
        dataset_id: "chunking-test".into(),
        documents: vec![Document {
            id: "doc-receiving".into(),
            title: "Receiving".into(),
            text: text.clone(),
            metadata: Some(DocumentMetadata {
                filename: "receiving.md".into(),
                relative_path: "receiving.md".into(),
                extension: "md".into(),
                size_bytes: text.len(),
                content_hash: "fnv1a64:test".into(),
            }),
        }],
    };
    let config = config(ChunkingStrategy::Heading, 32, 8);
    let semantic =
        SemanticIndex::build_directory(&model, &corpus, "test-fingerprint".into(), config)?;
    let semantic_again =
        SemanticIndex::build_directory(&model, &corpus, "test-fingerprint".into(), config)?;
    assert_eq!(
        semantic
            .passages
            .iter()
            .map(|passage| passage.passage_id.clone())
            .collect::<Vec<_>>(),
        semantic_again
            .passages
            .iter()
            .map(|passage| passage.passage_id.clone())
            .collect::<Vec<_>>()
    );
    assert!(semantic.passages.len() > 1);
    assert!(semantic
        .passages
        .iter()
        .all(|passage| passage.metadata.as_ref().is_some_and(|metadata| {
            metadata.chunking_strategy == ChunkingStrategy::Heading
                && metadata.relative_path == "receiving.md"
        })));
    let bm25 = bm25::Index::build_from_passages(
        &corpus.dataset_id,
        "test-fingerprint",
        corpus.documents.len(),
        &semantic.passages,
        bm25::Parameters::default(),
    )?;
    assert_eq!(semantic.passages.len(), bm25.passages.len());
    for (semantic_passage, lexical_passage) in semantic.passages.iter().zip(&bm25.passages) {
        assert_eq!(semantic_passage.passage_id, lexical_passage.passage_id);
        assert_eq!(semantic_passage.document_id, lexical_passage.document_id);
        assert_eq!(semantic_passage.text, lexical_passage.text);
    }
    let hybrid_index = hybrid::HybridIndex::build(&semantic);
    let outcome = hybrid::search(&semantic, &bm25, &hybrid_index, &model, "RCV-101", 3)?;
    assert_eq!(outcome.identifier.mode, "identifier_only");
    assert_eq!(outcome.identifier.found, Some(true));
    assert_eq!(outcome.results[0].document_id, "doc-receiving");
    assert_eq!(
        outcome.results[0].relative_path.as_deref(),
        Some("receiving.md")
    );
    let metadata = outcome.results[0]
        .passage_metadata
        .as_ref()
        .expect("passage metadata");
    assert_eq!(metadata.section_heading.as_deref(), Some("Reversing"));
    assert_eq!(
        metadata.heading_path,
        vec!["Receiving".to_owned(), "Reversing".to_owned()]
    );
    assert!(metadata.token_count <= 32);
    Ok(())
}

#[test]
fn tail_balancing_redistributes_a_short_tail_and_preserves_source() -> Result<()> {
    let model = Embedder::load()?;
    let tokenizer = prepared_tokenizer(&model);
    let text = "\
# Runbook

## Real restore

Stop the target service and replace the data directory. Start the replacement
server with the restored files and open the login page. Run the smoke query
and compare the row count with the backup manifest. The service owner must
approve the restore before the port is reopened to users. Keep the previous
data directory in a protected location until the replacement has passed the
smoke check. Record the restore window, the backup timestamp, and the row count
in the incident record. If the restore fails, keep the logs and escalate to
the database owner. The real restore is complete only after the service owner
signs the incident record.

Verify the login page.

## Natural section

Call the security lead.

## Überprüfung

Prüfe Ventil A bei 20 °C und halte den Bereich frei.
";
    let chunking = config(ChunkingStrategy::Heading, 128, 0);
    let base = DirectoryPassageConfig {
        chunking,
        ..DirectoryPassageConfig::default()
    };
    let balanced = DirectoryPassageConfig {
        chunking,
        tail_balancing: TailBalancingConfig {
            enabled: true,
            minimum_tail_tokens: 32,
        },
        ..DirectoryPassageConfig::default()
    };
    let legacy = chunk_document(text, &tokenizer, true, chunking)?;
    let disabled = chunk_document_with_passage_config(text, &tokenizer, true, base)?;
    assert_eq!(disabled.len(), legacy.len());
    for (disabled, legacy) in disabled.iter().zip(&legacy) {
        assert_eq!(disabled.text, legacy.text);
        assert_eq!(disabled.start_byte, legacy.start_byte);
        assert_eq!(disabled.end_byte, legacy.end_byte);
        assert_eq!(disabled.token_count, legacy.token_count);
        assert_eq!(disabled.line_start, legacy.line_start);
        assert_eq!(disabled.line_end, legacy.line_end);
        assert_eq!(disabled.heading_path, legacy.heading_path);
        assert!(!disabled.tail_balanced);
    }
    let chunks = chunk_document_with_passage_config(text, &tokenizer, true, balanced)?;
    assert_chunk_limits(&chunks, &tokenizer, 128)?;
    assert_locations(text, &chunks);
    let restore: Vec<_> = chunks
        .iter()
        .filter(|chunk| {
            chunk
                .heading_path
                .last()
                .is_some_and(|heading| heading == "Real restore")
        })
        .collect();
    let restore_disabled: Vec<_> = disabled
        .iter()
        .filter(|chunk| {
            chunk
                .heading_path
                .last()
                .is_some_and(|heading| heading == "Real restore")
        })
        .collect();
    assert_eq!(restore.len(), 2);
    assert_eq!(restore_disabled.len(), 2);
    assert!(restore_disabled[1].token_count < 32);
    assert!(restore.iter().all(|chunk| chunk.tail_balanced));
    assert!(restore
        .iter()
        .all(|chunk| chunk.token_count >= 32 && chunk.token_count <= 128));
    assert_eq!(restore[0].heading_path, restore[1].heading_path);
    assert_eq!(
        format!("{}{}", restore[0].text, restore[1].text),
        text[restore[0].start_byte..restore[1].end_byte]
    );
    let natural: Vec<_> = chunks
        .iter()
        .filter(|chunk| {
            chunk
                .heading_path
                .last()
                .is_some_and(|heading| heading == "Natural section")
        })
        .collect();
    assert_eq!(natural.len(), 1);
    assert!(!natural[0].tail_balanced);
    assert!(natural[0].text.contains("Call the security lead."));
    let unicode: Vec<_> = chunks
        .iter()
        .filter(|chunk| {
            chunk
                .heading_path
                .last()
                .is_some_and(|heading| heading == "Überprüfung")
        })
        .collect();
    assert_eq!(unicode.len(), 1);
    assert!(unicode[0].text.contains("20 °C"));
    assert!(!unicode[0].tail_balanced);
    Ok(())
}
