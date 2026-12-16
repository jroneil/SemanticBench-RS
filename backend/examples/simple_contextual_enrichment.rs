//! Minimal deterministic contextual-enrichment example.
//!
//! It uses the existing public passage builder and tokenizer to show the
//! original source passage, heading hierarchy, semantic input, BM25 input,
//! context token budgets and source-grounded identifier evidence. It loads the
//! model tokenizer but never embeds a passage or query. The prefixes are
//! deterministic copies of source heading metadata, not generated text.
use semanticbench::{
    chunking::{
        ChunkingStrategy, DirectoryChunkConfig, DirectoryPassageConfig, TailBalancingConfig,
    },
    context::{ChannelContextConfig, ContextEnrichmentConfig, ContextPolicy},
    hybrid::{extract_identifiers, HybridIndex},
    search::{
        directory_passages_for_document, ChunkConfig, Document, DocumentMetadata,
        Index as SemanticIndex,
    },
    Embedder, Result, MODEL, REVISION,
};
use tokenizers::TruncationParams;

fn main() -> Result<()> {
    let model = Embedder::load()?;
    let tokenizer = model.tokenizer();
    let mut context_tokenizer = tokenizer.clone();
    context_tokenizer.with_padding(None);
    context_tokenizer.with_truncation(None::<TruncationParams>)?;

    // The identifier is in the parent heading. The heading-aware chunker emits
    // the child sections; the parent heading contributes provenance/context but
    // its identifier is not copied into the child source passage text.
    let text = "## Valve A isolation — VLV-310\n\n### Close the valve\n\nClose the isolation valve before servicing Pump A.\n\n### Inspection\n\nVerify the seal and record the result.";
    let document = Document {
        id: "doc-valve-a-isolation".into(),
        title: "Valve A isolation procedure".into(),
        text: text.into(),
        metadata: Some(DocumentMetadata {
            filename: "valve-a-isolation.md".into(),
            relative_path: "operations/valve-a-isolation.md".into(),
            extension: "md".into(),
            size_bytes: text.len(),
            content_hash: "example".into(),
        }),
    };
    let config = DirectoryPassageConfig {
        chunking: DirectoryChunkConfig {
            strategy: ChunkingStrategy::Heading,
            max_tokens: 128,
            overlap: 0,
        },
        tail_balancing: TailBalancingConfig::default(),
        context_enrichment: ContextEnrichmentConfig {
            semantic: ChannelContextConfig {
                policy: ContextPolicy::TitleAndHeadingHierarchy,
                max_tokens: 32,
            },
            bm25: ChannelContextConfig {
                policy: ContextPolicy::HeadingHierarchy,
                max_tokens: 16,
            },
        },
    };
    config.validate()?;
    let passages =
        directory_passages_for_document(&document, &config, &tokenizer, &context_tokenizer)?;

    println!("Context is deterministic heading metadata, not generative AI.");
    println!("The original source passage remains Passage.text. The semantic and BM25 inputs are separate.");
    println!("semantic policy: title-and-heading-hierarchy, budget 32 tokens");
    println!("BM25 policy: heading-hierarchy, budget 16 tokens");
    println!();

    let mut context_only_identifier = None;
    for passage in &passages {
        let metadata = passage.metadata.as_ref().expect("directory metadata");
        println!("passage: {}", passage.passage_id);
        println!("  original passage text: {:?}", passage.text);
        println!("  section heading: {:?}", metadata.section_heading);
        println!("  heading path: {:?}", metadata.heading_path);
        println!("  semantic input: {:?}", metadata.semantic_input);
        println!("  BM25 input: {:?}", metadata.bm25_input);
        if let Some(context) = &metadata.context {
            println!(
                "  budgets/diagnostics: semantic prefix={} tokens, semantic input={} tokens; bm25 prefix={} tokens, bm25 terms={}; semantic_omitted={}; bm25_omitted={}",
                context.semantic_prefix_tokens,
                context.semantic_input_tokens,
                context.bm25_prefix_tokens,
                context.bm25_terms,
                context.semantic_omitted,
                context.bm25_omitted,
            );
        }
        let source_ids = extract_identifiers(&passage.text);
        let semantic_ids = extract_identifiers(
            metadata
                .semantic_input
                .as_deref()
                .unwrap_or(passage.text.as_str()),
        );
        let bm25_ids = extract_identifiers(
            metadata
                .bm25_input
                .as_deref()
                .unwrap_or(passage.text.as_str()),
        );
        println!("  source identifiers: {source_ids:?}");
        println!("  semantic-input identifiers: {semantic_ids:?}");
        println!("  BM25-input identifiers: {bm25_ids:?}");
        if source_ids.is_empty() && !semantic_ids.is_empty() {
            context_only_identifier = Some(semantic_ids[0].clone());
        }
        println!();
    }

    let semantic = SemanticIndex {
        format_version: 1,
        dataset_id: "simple-contextual-enrichment".into(),
        fingerprint: "example".into(),
        model: MODEL.into(),
        revision: REVISION.into(),
        dimensions: 384,
        chunking: ChunkConfig {
            max_tokens: 128,
            overlap: 0,
        },
        document_count: 1,
        passages: passages.clone(),
    };
    let hybrid = HybridIndex::build(&semantic);
    let context_id = context_only_identifier.unwrap_or_else(|| "VLV-310".to_owned());
    println!("context-only identifier observed: {context_id}");
    println!(
        "exact hybrid source evidence contains {context_id}: {}",
        hybrid.contains_identifier(&context_id)
    );
    println!(
        "exact identifier match for {context_id}: {:?}",
        hybrid.identifier_matches(std::slice::from_ref(&context_id))
    );
    println!();
    println!("The exact identifier map reads document ID, title and original passage text only.");
    println!(
        "Heading context can help semantic/BM25 ranking, but it does not create an exact match."
    );
    println!(
        "The source passage is unchanged and no embedding inference was executed in this example."
    );

    Ok(())
}
