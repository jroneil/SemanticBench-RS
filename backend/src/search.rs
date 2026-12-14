//! Small exact semantic index for the synthetic tutorial corpus.
use crate::{Embedder, Result, MODEL, REVISION};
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
    if config.max_tokens == 0 || config.max_tokens > 254 || config.overlap >= config.max_tokens {
        return Err(invalid(
            "chunk size must be 1..=254 and overlap smaller than chunk size",
        ));
    }
    if text.trim().is_empty() {
        return Err(invalid("empty document text"));
    }
    let mut tok = tokenizer.clone();
    tok.with_padding(None);
    tok.with_truncation(None::<TruncationParams>)?;
    let encoding = tok.encode(text, false)?;
    let offsets = encoding.get_offsets();
    if offsets.is_empty() {
        return Err(invalid("document contains no tokens"));
    }
    let mut result = Vec::new();
    let mut start = 0usize;
    let mut start_byte = 0usize;
    while start < offsets.len() {
        let mut end = (start + config.max_tokens).min(offsets.len());
        // Prefer ending after a sentence or paragraph when there is a useful boundary.
        if end < offsets.len() {
            for i in ((start + 1)..=end).rev() {
                let boundary = offsets[i].0;
                if text[..boundary].trim_end().ends_with(['.', '!', '?'])
                    || text[..boundary].ends_with("\n\n")
                {
                    end = i;
                    break;
                }
            }
        }
        // Retokenizing a split word can change the token count. Reduce the
        // boundary in token space rather than emitting an oversized passage
        // or silently truncating it.
        let passage = loop {
            let end_byte = if end == offsets.len() {
                text.len()
            } else {
                offsets[end].0
            };
            if end_byte <= start_byte
                || !text.is_char_boundary(start_byte)
                || !text.is_char_boundary(end_byte)
            {
                return Err(invalid("token offsets cannot form a valid passage"));
            }
            let candidate = &text[start_byte..end_byte];
            if tok.encode(candidate, true)?.len() <= 256
                && tok.encode(candidate, false)?.len() <= config.max_tokens
            {
                break candidate;
            }
            if end <= start + 1 {
                return Err(invalid("passage exceeds token budget after retokenization"));
            }
            end -= 1;
        };
        result.push(passage.to_owned());
        if end == offsets.len() {
            break;
        }
        let next = end.saturating_sub(config.overlap).max(start + 1);
        start = next;
        start_byte = offsets[next].0;
    }
    Ok(result)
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
                });
            }
        }
        for batch in passages.chunks_mut(8) {
            let inputs: Vec<&str> = batch.iter().map(|p| p.text.as_str()).collect();
            let embeddings = model.embed_batch(&inputs)?;
            for (passage, embedding) in batch.iter_mut().zip(embeddings) {
                passage.embedding = embedding;
            }
        }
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
