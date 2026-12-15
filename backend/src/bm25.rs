//! Model-independent, exact BM25 keyword retrieval over document text.
use crate::{search::Corpus, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::Path,
};

fn invalid(s: &str) -> Box<dyn std::error::Error + Send + Sync> {
    io::Error::new(io::ErrorKind::InvalidData, s.to_owned()).into()
}
pub const TOKENIZER: &str = "unicode-alphanumeric-lowercase-internal-ascii-hyphen-v1";
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Parameters {
    pub k1: f64,
    pub b: f64,
}
impl Default for Parameters {
    fn default() -> Self {
        Self { k1: 1.2, b: 0.75 }
    }
}
impl Parameters {
    pub fn validate(self) -> Result<()> {
        if !self.k1.is_finite()
            || self.k1 < 0.0
            || !self.b.is_finite()
            || !(0.0..=1.0).contains(&self.b)
        {
            return Err(invalid("BM25 requires finite k1 >= 0 and 0 <= b <= 1"));
        }
        Ok(())
    }
}
/// Lowercase Unicode alphanumeric runs; preserve ASCII hyphens only between alphanumerics.
pub fn tokenize(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut word = String::new();
    for (i, c) in chars.iter().copied().enumerate() {
        if c.is_alphanumeric() {
            word.extend(c.to_lowercase());
        } else if c == '-'
            && i > 0
            && i + 1 < chars.len()
            && chars[i - 1].is_alphanumeric()
            && chars[i + 1].is_alphanumeric()
        {
            word.push(c);
        } else if !word.is_empty() {
            out.push(std::mem::take(&mut word));
        }
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Passage {
    pub document_id: String,
    pub title: String,
    pub passage_id: String,
    pub ordinal: usize,
    pub text: String,
    pub length: usize,
    pub frequencies: BTreeMap<String, usize>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Posting {
    pub passage: usize,
    pub frequency: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Index {
    pub format_version: u32,
    pub dataset_id: String,
    pub fingerprint: String,
    pub tokenizer: String,
    pub parameters: Parameters,
    pub document_count: usize,
    pub passages: Vec<Passage>,
    pub document_frequencies: BTreeMap<String, usize>,
    pub inverted_index: BTreeMap<String, Vec<Posting>>,
    pub average_length: f64,
}

/// Compact on-disk form of the BM25 index.
///
/// Passage text, IDs, titles and provenance live in the shared directory
/// passage store. This form stores only the per-passage lengths, postings and
/// compatibility metadata needed to rebuild the BM25 index.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct PersistedIndex {
    pub format_version: u32,
    pub tokenizer: String,
    pub parameters: Parameters,
    pub document_count: usize,
    pub lengths: Vec<usize>,
    pub average_length: f64,
    pub inverted_index: BTreeMap<String, Vec<Posting>>,
}
#[derive(Debug)]
pub struct Hit<'a> {
    pub passage: &'a Passage,
    pub score: f64,
}
impl Index {
    /// Build the historical one-passage-per-document index used by the synthetic corpus.
    pub fn build(corpus: &Corpus, fingerprint: String, parameters: Parameters) -> Result<Self> {
        crate::search::validate_corpus(corpus)?;
        Self::assemble(
            corpus.dataset_id.clone(),
            fingerprint,
            parameters,
            corpus.documents.len(),
            false,
            corpus.documents.iter().map(|d| {
                (
                    d.id.clone(),
                    d.title.clone(),
                    format!("{}:0", d.id),
                    0,
                    d.text.clone(),
                )
            }),
        )
    }

    /// Build BM25 over the exact passage units produced by the semantic index.
    pub fn build_from_passages(
        dataset_id: &str,
        fingerprint: &str,
        document_count: usize,
        passages: &[crate::search::Passage],
        parameters: Parameters,
    ) -> Result<Self> {
        if passages.is_empty() {
            return Err(invalid("empty document collection"));
        }
        let mut index = Self::assemble(
            dataset_id.to_owned(),
            fingerprint.to_owned(),
            parameters,
            document_count,
            true,
            passages.iter().map(|p| {
                (
                    p.document_id.clone(),
                    p.title.clone(),
                    p.passage_id.clone(),
                    p.ordinal,
                    p.metadata
                        .as_ref()
                        .and_then(|metadata| metadata.bm25_input.clone())
                        .unwrap_or_else(|| p.text.clone()),
                )
            }),
        )?;
        for (bm25_passage, semantic_passage) in index.passages.iter_mut().zip(passages) {
            bm25_passage.text = semantic_passage.text.clone();
        }
        Ok(index)
    }

    /// Convert this index to the compact persisted representation.
    pub fn persisted(&self) -> PersistedIndex {
        PersistedIndex {
            format_version: self.format_version,
            tokenizer: self.tokenizer.clone(),
            parameters: self.parameters,
            document_count: self.document_count,
            lengths: self.passages.iter().map(|passage| passage.length).collect(),
            average_length: self.average_length,
            inverted_index: self.inverted_index.clone(),
        }
    }

    /// Rebuild a validated BM25 index from its compact representation and the
    /// shared passage catalog.
    pub fn from_persisted(
        persisted: PersistedIndex,
        dataset_id: String,
        fingerprint: String,
        document_count: usize,
        shared_passages: &[crate::search::Passage],
    ) -> Result<Self> {
        if persisted.format_version != 1
            || persisted.tokenizer != TOKENIZER
            || persisted.document_count != document_count
            || persisted.lengths.len() != shared_passages.len()
        {
            return Err(invalid("stale or incompatible BM25 index"));
        }
        persisted.parameters.validate()?;
        if shared_passages.is_empty() {
            return Err(invalid("empty document collection"));
        }
        let mut frequencies: Vec<BTreeMap<String, usize>> =
            vec![BTreeMap::new(); shared_passages.len()];
        let mut document_frequencies = BTreeMap::new();
        for (term, postings) in &persisted.inverted_index {
            if term.is_empty() || postings.is_empty() {
                return Err(invalid("malformed BM25 posting list"));
            }
            document_frequencies.insert(term.clone(), postings.len());
            for posting in postings {
                if posting.passage >= shared_passages.len() || posting.frequency == 0 {
                    return Err(invalid("invalid BM25 posting"));
                }
                if frequencies[posting.passage]
                    .insert(term.clone(), posting.frequency)
                    .is_some()
                {
                    return Err(invalid("duplicate BM25 posting"));
                }
            }
        }
        for (passage_index, length) in persisted.lengths.iter().enumerate() {
            let total: usize = frequencies[passage_index].values().sum();
            if total != *length {
                return Err(invalid(
                    "BM25 passage length does not match posting frequencies",
                ));
            }
        }
        let total_length: usize = persisted.lengths.iter().sum();
        let average_length = total_length as f64 / shared_passages.len() as f64;
        if average_length <= 0.0
            || !persisted.average_length.is_finite()
            || (average_length - persisted.average_length).abs() > 1e-9
        {
            return Err(invalid("malformed BM25 average passage length"));
        }
        let passages = shared_passages
            .iter()
            .enumerate()
            .map(|(index, passage)| Passage {
                document_id: passage.document_id.clone(),
                title: passage.title.clone(),
                passage_id: passage.passage_id.clone(),
                ordinal: passage.ordinal,
                text: passage.text.clone(),
                length: persisted.lengths[index],
                frequencies: frequencies[index].clone(),
            })
            .collect();
        Ok(Self {
            format_version: 1,
            dataset_id,
            fingerprint,
            tokenizer: TOKENIZER.into(),
            parameters: persisted.parameters,
            document_count,
            passages,
            document_frequencies,
            inverted_index: persisted.inverted_index,
            average_length: persisted.average_length,
        })
    }

    fn assemble(
        dataset_id: String,
        fingerprint: String,
        parameters: Parameters,
        document_count: usize,
        allow_empty: bool,
        inputs: impl IntoIterator<Item = (String, String, String, usize, String)>,
    ) -> Result<Self> {
        parameters.validate()?;
        let mut passages = Vec::new();
        let mut postings: BTreeMap<String, Vec<Posting>> = BTreeMap::new();
        for (i, (document_id, title, passage_id, ordinal, text)) in inputs.into_iter().enumerate() {
            let words = tokenize(&text);
            if words.is_empty() && !allow_empty {
                return Err(invalid("document has no searchable terms"));
            }
            let mut frequencies = BTreeMap::new();
            for word in &words {
                *frequencies.entry(word.clone()).or_insert(0) += 1;
            }
            for (term, &frequency) in &frequencies {
                postings.entry(term.clone()).or_default().push(Posting {
                    passage: i,
                    frequency,
                });
            }
            passages.push(Passage {
                document_id,
                title,
                passage_id,
                ordinal,
                text,
                length: words.len(),
                frequencies,
            });
        }
        let document_frequencies = postings
            .iter()
            .map(|(term, p)| (term.clone(), p.len()))
            .collect();
        let average_length =
            passages.iter().map(|p| p.length).sum::<usize>() as f64 / passages.len() as f64;
        if average_length <= 0.0 {
            return Err(invalid("document has no searchable terms"));
        }
        Ok(Self {
            format_version: 1,
            dataset_id,
            fingerprint,
            tokenizer: TOKENIZER.into(),
            parameters,
            document_count,
            passages,
            document_frequencies,
            inverted_index: postings,
            average_length,
        })
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(p) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(p)?;
        }
        fs::write(path, serde_json::to_vec(self)?)?;
        Ok(())
    }
    pub fn load(
        path: &Path,
        corpus: &Corpus,
        fingerprint: &str,
        parameters: Parameters,
    ) -> Result<Self> {
        let index: Self = serde_json::from_slice(&fs::read(path)?)?;
        let expected = Self::build(corpus, fingerprint.to_owned(), parameters)?;
        if index != expected {
            return Err(invalid(
                "stale, malformed, or incompatible BM25 index; rebuild it",
            ));
        }
        Ok(index)
    }
    pub fn search<'a>(&'a self, query: &str, k: usize) -> Result<Vec<Hit<'a>>> {
        self.search_terms(tokenize(query).into_iter().collect(), k)
    }

    /// Rank pre-tokenized distinct query terms, preserving the normal BM25 scoring.
    pub fn search_terms<'a>(&'a self, terms: BTreeSet<String>, k: usize) -> Result<Vec<Hit<'a>>> {
        self.parameters.validate()?;
        if self.passages.is_empty()
            || !self.average_length.is_finite()
            || self.average_length <= 0.0
        {
            return Err(invalid("empty or invalid BM25 index"));
        }
        if terms.is_empty() {
            return Err(invalid("query has no searchable terms"));
        }
        let mut scores = vec![0.0; self.passages.len()];
        for term in terms {
            if let Some(postings) = self.inverted_index.get(&term) {
                let df = *self
                    .document_frequencies
                    .get(&term)
                    .ok_or_else(|| invalid("missing document frequency"))?;
                let idf =
                    (1.0 + (self.passages.len() as f64 - df as f64 + 0.5) / (df as f64 + 0.5)).ln();
                for posting in postings {
                    let p = self
                        .passages
                        .get(posting.passage)
                        .ok_or_else(|| invalid("invalid posting"))?;
                    let tf = posting.frequency as f64;
                    let denom = tf
                        + self.parameters.k1
                            * (1.0 - self.parameters.b
                                + self.parameters.b * p.length as f64 / self.average_length);
                    scores[posting.passage] += idf * tf * (self.parameters.k1 + 1.0) / denom;
                }
            }
        }
        let mut hits: Vec<_> = self
            .passages
            .iter()
            .zip(scores)
            .filter(|(_, s)| *s > 0.0)
            .map(|(passage, score)| Hit { passage, score })
            .collect();
        hits.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| a.passage.document_id.cmp(&b.passage.document_id))
                .then_with(|| a.passage.ordinal.cmp(&b.passage.ordinal))
        });
        hits.truncate(k);
        Ok(hits)
    }
}
