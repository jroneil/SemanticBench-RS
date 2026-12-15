//! Small exact semantic index for the synthetic tutorial corpus.
use crate::{
    bm25,
    chunking::{
        chunk_document_with_passage_config, fixed_token_spans, ChunkingStrategy,
        DirectoryChunkConfig, DirectoryPassageConfig,
    },
    context::{apply_context, ChannelKind, PassageContext},
    Embedder, Result, MODEL, REVISION,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fs, io, path::Path, time::Instant};
use tokenizers::{Tokenizer, TruncationParams};

fn invalid(message: &str) -> Box<dyn std::error::Error + Send + Sync> {
    io::Error::new(io::ErrorKind::InvalidData, message.to_owned()).into()
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentMetadata {
    pub filename: String,
    pub relative_path: String,
    pub extension: String,
    pub size_bytes: usize,
    pub content_hash: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    pub id: String,
    pub title: String,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<DocumentMetadata>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Corpus {
    pub dataset_id: String,
    pub documents: Vec<Document>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkConfig {
    pub max_tokens: usize,
    pub overlap: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Passage {
    pub document_id: String,
    pub title: String,
    pub passage_id: String,
    pub ordinal: usize,
    pub text: String,
    pub embedding: Vec<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<PassageMetadata>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PassageMetadata {
    pub relative_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section_heading: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub heading_path: Vec<String>,
    pub line_start: usize,
    pub line_end: usize,
    pub token_count: usize,
    pub chunking_strategy: ChunkingStrategy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semantic_input: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bm25_input: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<PassageContext>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub tail_balanced: bool,
}

fn is_false(value: &bool) -> bool {
    !*value
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Index {
    pub format_version: u32,
    pub dataset_id: String,
    pub fingerprint: String,
    pub model: String,
    pub revision: String,
    pub dimensions: usize,
    pub chunking: ChunkConfig,
    pub document_count: usize,
    pub passages: Vec<Passage>,
}
#[derive(Debug)]
pub struct Hit<'a> {
    pub passage: &'a Passage,
    pub score: f32,
}

pub(crate) fn embed_passages_with_progress<F>(
    model: &Embedder,
    passages: &mut [Passage],
    mut progress: F,
) -> Result<()>
where
    F: FnMut(usize, usize),
{
    let total = passages.len();
    let mut completed = 0;
    for batch in passages.chunks_mut(8) {
        let inputs: Vec<&str> = batch
            .iter()
            .map(|passage| {
                passage
                    .metadata
                    .as_ref()
                    .and_then(|metadata| metadata.semantic_input.as_deref())
                    .unwrap_or(passage.text.as_str())
            })
            .collect();
        let embeddings = model.embed_batch(&inputs)?;
        for (passage, embedding) in batch.iter_mut().zip(embeddings) {
            passage.embedding = embedding;
        }
        completed += batch.len();
        progress(completed, total);
    }
    Ok(())
}

/// Embed only passages whose embedding is empty. Incremental indexing uses
/// this to preserve validated reused embeddings while generating embeddings
/// for added, modified or non-reusable renamed passages.
pub(crate) fn embed_passages_missing_with_progress<F>(
    model: &Embedder,
    passages: &mut [Passage],
    mut progress: F,
) -> Result<()>
where
    F: FnMut(usize, usize),
{
    let indices: Vec<usize> = passages
        .iter()
        .enumerate()
        .filter(|(_, passage)| passage.embedding.is_empty())
        .map(|(index, _)| index)
        .collect();
    let total = indices.len();
    let mut completed = 0usize;
    for batch in indices.chunks(8) {
        let inputs: Vec<&str> = batch
            .iter()
            .map(|index| {
                let passage = &passages[*index];
                passage
                    .metadata
                    .as_ref()
                    .and_then(|metadata| metadata.semantic_input.as_deref())
                    .unwrap_or(passage.text.as_str())
            })
            .collect();
        let embeddings = model.embed_batch(&inputs)?;
        for (index, embedding) in batch.iter().zip(embeddings) {
            passages[*index].embedding = embedding;
        }
        completed += batch.len();
        progress(completed, total);
    }
    Ok(())
}

fn embed_passages(model: &Embedder, passages: &mut [Passage]) -> Result<()> {
    embed_passages_with_progress(model, passages, |_, _| {})
}

pub fn load_corpus(path: &Path) -> Result<(Corpus, String)> {
    let bytes = fs::read(path)?;
    let corpus: Corpus = serde_json::from_slice(&bytes)?;
    validate_corpus(&corpus)?;
    // FNV-1a is a stable change detector, not a cryptographic integrity check.
    let mut hash = 0xcbf29ce484222325u64;
    for byte in &bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    Ok((corpus, format!("fnv1a64:{hash:016x}")))
}
pub fn validate_corpus(c: &Corpus) -> Result<()> {
    let mut ids = HashSet::new();
    if c.dataset_id.trim().is_empty() || c.documents.is_empty() {
        return Err(invalid("empty dataset identity or corpus"));
    }
    for d in &c.documents {
        if d.id.trim().is_empty() || d.title.trim().is_empty() || d.text.trim().is_empty() {
            return Err(invalid("document ID, title and text must be nonempty"));
        }
        if !ids.insert(&d.id) {
            return Err(invalid("duplicate document ID"));
        }
        if let Some(metadata) = &d.metadata {
            if metadata.filename.trim().is_empty()
                || metadata.relative_path.trim().is_empty()
                || metadata.extension.trim().is_empty()
                || metadata.content_hash.trim().is_empty()
            {
                return Err(invalid("document metadata fields must be nonempty"));
            }
            if metadata.relative_path.starts_with('/')
                || metadata
                    .relative_path
                    .split('/')
                    .any(|part| part.is_empty() || part == "." || part == "..")
            {
                return Err(invalid(
                    "document metadata relative path must be normalized and relative",
                ));
            }
        }
    }
    Ok(())
}
pub fn chunk(text: &str, tokenizer: &Tokenizer, config: ChunkConfig) -> Result<Vec<String>> {
    Ok(
        fixed_token_spans(text, tokenizer, config.max_tokens, config.overlap)?
            .into_iter()
            .map(|span| text[span.start_byte..span.end_byte].to_owned())
            .collect(),
    )
}
impl Index {
    pub fn build(
        model: &Embedder,
        corpus: &Corpus,
        fingerprint: String,
        config: ChunkConfig,
    ) -> Result<Self> {
        validate_corpus(corpus)?;
        let tokenizer = model.tokenizer();
        let mut passages = Vec::new();
        for d in &corpus.documents {
            for (ordinal, text) in chunk(&d.text, &tokenizer, config)?.into_iter().enumerate() {
                passages.push(Passage {
                    document_id: d.id.clone(),
                    title: d.title.clone(),
                    passage_id: format!("{}:{ordinal}", d.id),
                    ordinal,
                    text,
                    embedding: Vec::new(),
                    metadata: None,
                });
            }
        }
        embed_passages(model, &mut passages)?;
        Ok(Self {
            format_version: 1,
            dataset_id: corpus.dataset_id.clone(),
            fingerprint,
            model: MODEL.into(),
            revision: REVISION.into(),
            dimensions: 384,
            chunking: config,
            document_count: corpus.documents.len(),
            passages,
        })
    }

    pub fn build_directory(
        model: &Embedder,
        corpus: &Corpus,
        fingerprint: String,
        config: DirectoryChunkConfig,
    ) -> Result<Self> {
        Self::build_directory_with_config(
            model,
            corpus,
            fingerprint,
            DirectoryPassageConfig {
                chunking: config,
                ..DirectoryPassageConfig::default()
            },
            1,
        )
    }

    /// Build a directory index with Phase 13 tail balancing and retrieval
    /// context. The semantic format version is 2 because passage metadata can
    /// now carry separate retrieval inputs and context diagnostics.
    pub fn build_directory_configured(
        model: &Embedder,
        corpus: &Corpus,
        fingerprint: String,
        config: DirectoryPassageConfig,
    ) -> Result<Self> {
        Self::build_directory_with_config(model, corpus, fingerprint, config, 2)
    }

    fn build_directory_with_config(
        model: &Embedder,
        corpus: &Corpus,
        fingerprint: String,
        config: DirectoryPassageConfig,
        format_version: u32,
    ) -> Result<Self> {
        let tokenizer = model.tokenizer();
        let mut passages =
            directory_passages_with_progress_configured(corpus, &config, &tokenizer, |_, _, _| {})?;
        embed_passages(model, &mut passages)?;
        directory_index_from_passages_with_format(
            corpus,
            fingerprint,
            config.chunking,
            passages,
            format_version,
        )
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent().filter(|x| !x.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, serde_json::to_vec(self)?)?;
        Ok(())
    }
    pub fn load(
        path: &Path,
        corpus: &Corpus,
        fingerprint: &str,
        config: ChunkConfig,
        tokenizer: &Tokenizer,
    ) -> Result<Self> {
        let index: Self = serde_json::from_slice(&fs::read(path)?)?;
        index.validate(corpus, fingerprint, config, tokenizer)?;
        Ok(index)
    }
    pub fn validate(
        &self,
        corpus: &Corpus,
        fingerprint: &str,
        config: ChunkConfig,
        tokenizer: &Tokenizer,
    ) -> Result<()> {
        validate_corpus(corpus)?;
        if self.format_version != 1
            || self.dataset_id != corpus.dataset_id
            || self.fingerprint != fingerprint
            || self.model != MODEL
            || self.revision != REVISION
            || self.dimensions != 384
            || self.chunking != config
            || self.document_count != corpus.documents.len()
        {
            return Err(invalid("stale or incompatible index; rebuild it"));
        }
        let mut expected = Vec::new();
        for d in &corpus.documents {
            for (ordinal, text) in chunk(&d.text, tokenizer, config)?.into_iter().enumerate() {
                expected.push((d, ordinal, text));
            }
        }
        if self.passages.len() != expected.len() {
            return Err(invalid("malformed index passage count"));
        }
        for (p, (d, i, text)) in self.passages.iter().zip(expected) {
            let norm = p.embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
            if p.document_id != d.id
                || p.title != d.title
                || p.ordinal != i
                || p.passage_id != format!("{}:{i}", d.id)
                || p.text != text
                || p.embedding.len() != 384
                || p.embedding.iter().any(|x| !x.is_finite())
                || (norm - 1.).abs() > 1e-5
            {
                return Err(invalid("malformed index passage or embedding"));
            }
        }
        Ok(())
    }
    pub fn rank<'a>(&'a self, query: &[f32], top_k: usize) -> Result<Vec<Hit<'a>>> {
        if self.passages.is_empty() {
            return Err(invalid("empty index"));
        }
        if query.len() != 384
            || query.iter().any(|x| !x.is_finite())
            || (query.iter().map(|x| x * x).sum::<f32>().sqrt() - 1.).abs() > 1e-5
        {
            return Err(invalid(
                "query embedding must be a finite normalized 384-vector",
            ));
        }
        let mut hits: Vec<Hit<'_>> = self
            .passages
            .iter()
            .map(|p| Hit {
                passage: p,
                score: p.embedding.iter().zip(query).map(|(a, b)| a * b).sum(),
            })
            .collect();
        hits.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| a.passage.document_id.cmp(&b.passage.document_id))
                .then_with(|| a.passage.ordinal.cmp(&b.passage.ordinal))
        });
        hits.truncate(top_k);
        Ok(hits)
    }
    pub fn search<'a>(
        &'a self,
        model: &Embedder,
        query: &str,
        top_k: usize,
    ) -> Result<Vec<Hit<'a>>> {
        if query.trim().is_empty() {
            return Err(invalid("query cannot be empty"));
        }
        // Reject long queries instead of silently truncating them.
        let mut tokenizer = model.tokenizer();
        tokenizer.with_truncation(None::<TruncationParams>)?;
        tokenizer.with_padding(None);
        if tokenizer.encode(query, true)?.len() > 256 {
            return Err(invalid("query exceeds 256 tokens"));
        }
        self.rank(&model.embed(query)?, top_k)
    }
}

/// Generate directory passages for one document with the configured chunker.
///
/// The caller provides a prepared context tokenizer and has already validated
/// the corpus and passage configuration. This helper is shared by complete
/// builds and incremental updates so their passage metadata, ordering and
/// identifiers cannot drift.
pub(crate) fn directory_passages_for_document(
    document: &Document,
    config: &DirectoryPassageConfig,
    tokenizer: &Tokenizer,
    context_tokenizer: &Tokenizer,
) -> Result<Vec<Passage>> {
    let Some(metadata) = &document.metadata else {
        return Err(invalid(
            "directory document is missing required source metadata",
        ));
    };
    let is_markdown = metadata.extension.eq_ignore_ascii_case("md");
    let mut passages = Vec::new();
    for (ordinal, chunk) in
        chunk_document_with_passage_config(&document.text, tokenizer, is_markdown, *config)?
            .into_iter()
            .enumerate()
    {
        let semantic_application = apply_context(
            context_tokenizer,
            &config.context_enrichment.semantic,
            ChannelKind::Semantic,
            &document.title,
            &chunk.heading_path,
            chunk.section_heading.as_deref(),
            &chunk.text,
        )?;
        let bm25_application = apply_context(
            context_tokenizer,
            &config.context_enrichment.bm25,
            ChannelKind::Bm25,
            &document.title,
            &chunk.heading_path,
            chunk.section_heading.as_deref(),
            &chunk.text,
        )?;
        let bm25_terms = bm25::tokenize(
            bm25_application
                .input
                .as_deref()
                .unwrap_or(chunk.text.as_str()),
        )
        .len();
        let context = if semantic_application.attempted || bm25_application.attempted {
            Some(PassageContext {
                semantic_prefix: semantic_application.prefix.clone(),
                bm25_prefix: bm25_application.prefix.clone(),
                semantic_prefix_tokens: semantic_application.prefix_tokens,
                bm25_prefix_tokens: bm25_application.prefix_tokens,
                semantic_content_tokens: semantic_application.content_tokens,
                semantic_input_tokens: semantic_application.total_tokens,
                bm25_content_tokens: bm25_application.content_tokens,
                bm25_terms,
                semantic_truncated: semantic_application.truncated,
                semantic_omitted: semantic_application.omitted,
                bm25_truncated: bm25_application.truncated,
                bm25_omitted: bm25_application.omitted,
            })
        } else {
            None
        };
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
                semantic_input: semantic_application.input,
                bm25_input: bm25_application.input,
                context,
                tail_balanced: chunk.tail_balanced,
            }),
        });
    }
    Ok(passages)
}

/// Generate directory passages with the configured chunker.
///
/// The callback receives `(documents_processed, total_documents, passages)`.
/// Chunking and passage wrapping for one document are atomic with respect to
/// the callback; the callback is never invoked for a partial document.
pub(crate) fn directory_passages_with_progress_configured<F>(
    corpus: &Corpus,
    config: &DirectoryPassageConfig,
    tokenizer: &Tokenizer,
    mut progress: F,
) -> Result<Vec<Passage>>
where
    F: FnMut(usize, usize, usize),
{
    validate_corpus(corpus)?;
    config.validate()?;
    let context_tokenizer = crate::chunking::prepared_tokenizer(tokenizer)?;
    let mut passages = Vec::new();
    let total_documents = corpus.documents.len();
    for (processed, document) in corpus.documents.iter().enumerate() {
        let document_passages =
            directory_passages_for_document(document, config, tokenizer, &context_tokenizer)?;
        passages.extend(document_passages);
        progress(processed + 1, total_documents, passages.len());
    }
    if passages.is_empty() {
        return Err(invalid("directory chunking produced no passages"));
    }
    Ok(passages)
}

/// Assemble the semantic index from already-generated and embedded passages.
pub(crate) fn directory_index_from_passages_with_format(
    corpus: &Corpus,
    fingerprint: String,
    config: DirectoryChunkConfig,
    passages: Vec<Passage>,
    format_version: u32,
) -> Result<Index> {
    Ok(Index {
        format_version,
        dataset_id: corpus.dataset_id.clone(),
        fingerprint,
        model: MODEL.into(),
        revision: REVISION.into(),
        dimensions: 384,
        chunking: ChunkConfig {
            max_tokens: config.max_tokens,
            overlap: config.overlap,
        },
        document_count: corpus.documents.len(),
        passages,
    })
}

/// Report one query's embedding and linear-ranking times separately.
pub fn timed_search<'a>(
    index: &'a Index,
    model: &Embedder,
    query: &str,
    k: usize,
) -> Result<(Vec<Hit<'a>>, f64, f64)> {
    if query.trim().is_empty() {
        return Err(invalid("query cannot be empty"));
    }
    let mut tokenizer = model.tokenizer();
    tokenizer.with_truncation(None::<TruncationParams>)?;
    tokenizer.with_padding(None);
    if tokenizer.encode(query, true)?.len() > 256 {
        return Err(invalid("query exceeds 256 tokens"));
    }
    let start = Instant::now();
    let vector = model.embed(query)?;
    let embed_ms = start.elapsed().as_secs_f64() * 1000.;
    let start = Instant::now();
    let hits = index.rank(&vector, k)?;
    let rank_ms = start.elapsed().as_secs_f64() * 1000.;
    Ok((hits, embed_ms, rank_ms))
}
