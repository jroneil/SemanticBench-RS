//! Baseline and current directory indexing profile.
//!
//! Measures the Phase 11/Phase 12 directory pipeline without modifying the
//! document source. The JSON output is used as raw evidence for the Phase 12
//! benchmark. It never prints the source root path.
use semanticbench::{
    bm25,
    chunking::{chunk_document_profiled, ChunkingProfile, ChunkingStrategy, DirectoryChunkConfig},
    hybrid::HybridIndex,
    search::{ChunkConfig, Corpus, Passage, PassageMetadata},
    source::load_directory,
    Embedder, Result, MODEL, REVISION,
};
use serde_json::{json, Value};
use std::{env, fs, path::PathBuf, time::Instant};

fn main() -> Result<()> {
    let mut root = PathBuf::from("datasets/chunking/docs");
    let mut dataset_name = "larkspur-works-docs-v1".to_owned();
    let mut chunk_only = false;
    let mut args = env::args().skip(1);
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--chunk-only" => chunk_only = true,
            "--root" => {
                root = PathBuf::from(args.next().ok_or("--root requires a directory argument")?);
            }
            "--dataset" => {
                dataset_name = args.next().ok_or("--dataset requires a name argument")?;
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }

    let session_start = Instant::now();
    let loaded = load_directory(&root, Some(&dataset_name), &[])?;
    let source_ms = loaded.timings.total_ms;
    let model_start = Instant::now();
    let model = Embedder::load()?;
    let model_ms = model_start.elapsed().as_secs_f64() * 1000.0;
    let mut configurations = Vec::new();
    let tokenizer = model.tokenizer();

    for (strategy, label) in [
        (ChunkingStrategy::Fixed, "fixed-128-0"),
        (ChunkingStrategy::Heading, "heading-128-0"),
    ] {
        let config = DirectoryChunkConfig {
            strategy,
            max_tokens: 128,
            overlap: 0,
        };
        let mut documents_chunked = 0usize;
        let mut passages: Vec<Passage> = Vec::new();
        let mut profile = ChunkingProfile::default();
        let wall_start = Instant::now();
        for document in &loaded.corpus.documents {
            let metadata = document
                .metadata
                .as_ref()
                .expect("directory document must have source metadata");
            let is_markdown = metadata.extension.eq_ignore_ascii_case("md");
            let (chunks, document_profile) =
                chunk_document_profiled(&document.text, &tokenizer, is_markdown, config)?;
            add_profile(&mut profile, &document_profile);
            documents_chunked += 1;
            for (ordinal, chunk) in chunks.into_iter().enumerate() {
                passages.push(Passage {
                    document_id: document.id.clone(),
                    title: document.title.clone(),
                    passage_id: format!("{}:{ordinal}", document.id),
                    ordinal,
                    text: chunk.text,
                    embedding: Vec::new(),
                    metadata: Some(PassageMetadata {
                        relative_path: metadata.relative_path.clone(),
                        section_heading: chunk.section_heading,
                        heading_path: chunk.heading_path,
                        line_start: chunk.line_start,
                        line_end: chunk.line_end,
                        token_count: chunk.token_count,
                        chunking_strategy: chunk.strategy,
                        semantic_input: None,
                        bm25_input: None,
                        context: None,
                        tail_balanced: chunk.tail_balanced,
                    }),
                });
            }
        }
        let chunking_wall_ms = wall_start.elapsed().as_secs_f64() * 1000.0;
        let passage_count = passages.len();
        let passage_tokens: usize = passages
            .iter()
            .filter_map(|passage| passage.metadata.as_ref())
            .map(|metadata| metadata.token_count)
            .sum();
        let mut result = json!({
            "id": label,
            "configuration": {
                "strategy": strategy,
                "max_tokens": config.max_tokens,
                "overlap": config.overlap
            },
            "documents_chunked": documents_chunked,
            "passages": passage_count,
            "passage_tokens": passage_tokens,
            "chunking": {
                "wall_ms": chunking_wall_ms,
                "profile_total_ms": profile.total_ms,
                "parse_ms": profile.parse_ms,
                "line_starts_ms": profile.line_starts_ms,
                "tokenization_ms": profile.tokenization_ms,
                "span_generation_ms": profile.span_generation_ms,
                "pack_ms": profile.pack_ms,
                "overlap_ms": profile.overlap_ms,
                "assembly_ms": profile.assembly_ms,
                "tokenizer_calls": profile.tokenizer_calls,
                "tokenized_bytes": profile.tokenized_bytes,
                "fits_checks": profile.fits_checks,
                "fits_bytes": profile.fits_bytes,
                "sections": profile.sections,
                "pieces": profile.pieces,
                "chunks": profile.chunks,
                "heading_path_clones": profile.heading_path_clones
            }
        });
        if !chunk_only {
            let embedding_start = Instant::now();
            for batch in passages.chunks_mut(8) {
                let texts: Vec<&str> = batch.iter().map(|passage| passage.text.as_str()).collect();
                let embeddings = model.embed_batch(&texts)?;
                for (passage, embedding) in batch.iter_mut().zip(embeddings) {
                    passage.embedding = embedding;
                }
            }
            let embedding_ms = embedding_start.elapsed().as_secs_f64() * 1000.0;

            let assembly_start = Instant::now();
            let semantic = semantic_index(&loaded.corpus, &loaded.fingerprint, config, passages);
            let semantic_assembly_ms = assembly_start.elapsed().as_secs_f64() * 1000.0;

            let bm25_start = Instant::now();
            let bm25 = bm25::Index::build_from_passages(
                &loaded.corpus.dataset_id,
                &loaded.fingerprint,
                loaded.corpus.documents.len(),
                &semantic.passages,
                bm25::Parameters::default(),
            )?;
            let bm25_ms = bm25_start.elapsed().as_secs_f64() * 1000.0;

            let hybrid_start = Instant::now();
            let _hybrid = HybridIndex::build(&semantic);
            let hybrid_ms = hybrid_start.elapsed().as_secs_f64() * 1000.0;
            let total_ms = model_ms
                + source_ms
                + chunking_wall_ms
                + embedding_ms
                + semantic_assembly_ms
                + bm25_ms
                + hybrid_ms;
            let object = result.as_object_mut().expect("configuration JSON object");
            object.insert("embedding_ms".into(), json!(embedding_ms));
            object.insert("semantic_assembly_ms".into(), json!(semantic_assembly_ms));
            object.insert("bm25_ms".into(), json!(bm25_ms));
            object.insert("hybrid_ms".into(), json!(hybrid_ms));
            object.insert(
                "estimated_total_from_process_start_ms".into(),
                json!(total_ms),
            );
            object.insert("peak_rss_kb".into(), json!(peak_rss_kb()));
            object.insert(
                "bm25_vocabulary".into(),
                json!(bm25.document_frequencies.len()),
            );
        } else {
            result
                .as_object_mut()
                .expect("configuration JSON object")
                .insert("peak_rss_kb".into(), json!(peak_rss_kb()));
        }
        configurations.push(result);
    }

    let report = json!({
        "tool": "profile_chunking",
        "package_version": env!("CARGO_PKG_VERSION"),
        "platform": format!("{}-{}", env::consts::OS, env::consts::ARCH),
        "model": {
            "id": MODEL,
            "revision": REVISION,
            "dimensions": 384
        },
        "dataset": {
            "id": loaded.corpus.dataset_id,
            "documents": loaded.corpus.documents.len(),
            "source_bytes": loaded.source_bytes,
            "fingerprint": loaded.fingerprint,
            "source_timings": loaded.timings
        },
        "chunk_only": chunk_only,
        "model_load_ms": model_ms,
        "source_load_ms": source_ms,
        "process_elapsed_ms": session_start.elapsed().as_secs_f64() * 1000.0,
        "available_parallelism": std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0),
        "configurations": configurations
    });
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

fn add_profile(total: &mut ChunkingProfile, part: &ChunkingProfile) {
    total.total_ms += part.total_ms;
    total.parse_ms += part.parse_ms;
    total.line_starts_ms += part.line_starts_ms;
    total.tokenization_ms += part.tokenization_ms;
    total.span_generation_ms += part.span_generation_ms;
    total.pack_ms += part.pack_ms;
    total.overlap_ms += part.overlap_ms;
    total.assembly_ms += part.assembly_ms;
    total.tokenizer_calls += part.tokenizer_calls;
    total.tokenized_bytes += part.tokenized_bytes;
    total.fits_checks += part.fits_checks;
    total.fits_bytes += part.fits_bytes;
    total.sections += part.sections;
    total.pieces += part.pieces;
    total.chunks += part.chunks;
    total.heading_path_clones += part.heading_path_clones;
}

fn semantic_index(
    corpus: &Corpus,
    fingerprint: &str,
    config: DirectoryChunkConfig,
    passages: Vec<Passage>,
) -> semanticbench::search::Index {
    semanticbench::search::Index {
        format_version: 1,
        dataset_id: corpus.dataset_id.clone(),
        fingerprint: fingerprint.to_owned(),
        model: MODEL.into(),
        revision: REVISION.into(),
        dimensions: 384,
        chunking: ChunkConfig {
            max_tokens: config.max_tokens,
            overlap: config.overlap,
        },
        document_count: corpus.documents.len(),
        passages,
    }
}

fn peak_rss_kb() -> Value {
    let Ok(status) = fs::read_to_string("/proc/self/status") else {
        return Value::Null;
    };
    let field = |name: &str| {
        status
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|value| value.parse::<u64>().ok())
    };
    json!({
        "vm_hwm_kb": field("VmHWM:"),
        "vm_rss_kb": field("VmRSS:")
    })
}
