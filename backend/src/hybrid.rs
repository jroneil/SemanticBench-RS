//! Identifier-aware hybrid retrieval.
//!
//! Semantic and BM25 ranks are combined with reciprocal rank fusion (RRF).
//! Structured identifiers are a hard constraint: when a query contains an
//! identifier, only passages containing that exact identifier are eligible.
use crate::{bm25, search, Embedder};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fmt,
    time::Instant,
};
use tokenizers::TruncationParams;

pub const RRF_K: usize = 60;

#[derive(Debug)]
pub enum Error {
    EmptyQuery,
    QueryTooManyTokens,
    NoSearchableTerms,
    Search(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyQuery => f.write_str("query must not be empty"),
            Self::QueryTooManyTokens => f.write_str("semantic query exceeds 256 tokens"),
            Self::NoSearchableTerms => f.write_str("query has no searchable terms"),
            Self::Search(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for Error {}

fn failed(error: impl fmt::Display) -> Error {
    Error::Search(error.to_string())
}

fn millis(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

/// Extract identifier-shaped tokens from text.
///
/// An identifier is an ASCII alphanumeric token with at least two
/// hyphen-separated segments, beginning with a letter and containing at least
/// one digit. Extraction is case-insensitive and returns normalized uppercase
/// tokens in first-occurrence order without duplicates. Because matching is
/// token-based, `SPEC-48` does not match `SPEC-482` and `SPEC-482` does not
/// match `SPEC-4820`. Segments must be ASCII alphanumeric. Directly adjacent
/// Unicode alphanumeric characters join the same candidate, which then fails
/// validation: `éSPEC-482` and `SPEC-482é` are not recognized as identifiers.
pub fn extract_identifiers(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut current = String::new();
    let mut flush = |token: &mut String| {
        let candidate = token.trim_matches('-');
        if let Some(identifier) = valid_identifier(candidate) {
            found.push(identifier);
        }
        token.clear();
    };
    for character in text.chars() {
        if character.is_alphanumeric() {
            current.push(character.to_ascii_uppercase());
        } else if character == '-' {
            if current.is_empty() {
                continue;
            }
            if current.ends_with('-') {
                flush(&mut current);
            } else {
                current.push('-');
            }
        } else if !current.is_empty() {
            flush(&mut current);
        }
    }
    if !current.is_empty() {
        flush(&mut current);
    }
    let mut seen = BTreeSet::new();
    found
        .into_iter()
        .filter(|token| seen.insert(token.clone()))
        .collect()
}

fn valid_identifier(candidate: &str) -> Option<String> {
    if candidate.is_empty() {
        return None;
    }
    let segments: Vec<&str> = candidate.split('-').collect();
    if segments.len() < 2 || segments.iter().any(|segment| segment.is_empty()) {
        return None;
    }
    if !candidate
        .chars()
        .all(|character| character.is_ascii_alphanumeric() || character == '-')
    {
        return None;
    }
    if !segments[0]
        .chars()
        .next()
        .is_some_and(|character| character.is_ascii_alphabetic())
    {
        return None;
    }
    if !candidate
        .chars()
        .any(|character| character.is_ascii_digit())
    {
        return None;
    }
    Some(candidate.to_owned())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryAnalysis {
    pub identifiers: Vec<String>,
    pub residual_tokens: Vec<String>,
}

impl QueryAnalysis {
    pub fn mode(&self) -> &'static str {
        if self.identifiers.is_empty() {
            "none"
        } else if self.residual_tokens.is_empty() {
            "identifier_only"
        } else {
            "mixed"
        }
    }
}

/// Separate recognized identifier tokens from the remaining lexical query.
pub fn analyze_query(query: &str) -> QueryAnalysis {
    let identifiers = extract_identifiers(query);
    let identifier_tokens: BTreeSet<String> = identifiers
        .iter()
        .map(|identifier| identifier.to_ascii_lowercase())
        .collect();
    let residual_tokens = bm25::tokenize(query)
        .into_iter()
        .filter(|token| !identifier_tokens.contains(token))
        .collect();
    QueryAnalysis {
        identifiers,
        residual_tokens,
    }
}

/// In-memory identifier lookup over the semantic index's passage order.
#[derive(Clone, Debug)]
pub struct HybridIndex {
    identifier_postings: BTreeMap<String, Vec<usize>>,
    passage_index: HashMap<String, usize>,
}

impl HybridIndex {
    pub fn build(semantic: &search::Index) -> Self {
        let mut identifier_postings: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        let mut passage_index = HashMap::new();
        for (index, passage) in semantic.passages.iter().enumerate() {
            passage_index.insert(passage.passage_id.clone(), index);
            let mut identifiers = BTreeSet::new();
            identifiers.extend(extract_identifiers(&passage.document_id));
            identifiers.extend(extract_identifiers(&passage.title));
            identifiers.extend(extract_identifiers(&passage.text));
            for identifier in identifiers {
                identifier_postings
                    .entry(identifier)
                    .or_default()
                    .push(index);
            }
        }
        Self {
            identifier_postings,
            passage_index,
        }
    }

    pub fn contains_identifier(&self, identifier: &str) -> bool {
        self.identifier_postings.contains_key(identifier)
    }

    /// Passages containing every requested identifier, in passage order.
    pub fn identifier_matches(&self, identifiers: &[String]) -> Vec<usize> {
        let mut identifiers = identifiers.iter();
        let Some(first) = identifiers.next() else {
            return Vec::new();
        };
        let mut matches = self
            .identifier_postings
            .get(first)
            .cloned()
            .unwrap_or_default();
        for identifier in identifiers {
            let Some(postings) = self.identifier_postings.get(identifier) else {
                return Vec::new();
            };
            matches.retain(|index| postings.binary_search(index).is_ok());
            if matches.is_empty() {
                break;
            }
        }
        matches
    }

    pub fn passage_index(&self, passage_id: &str) -> Option<usize> {
        self.passage_index.get(passage_id).copied()
    }

    fn missing_message(&self, identifiers: &[String]) -> String {
        let missing: Vec<&str> = identifiers
            .iter()
            .filter(|identifier| !self.contains_identifier(identifier))
            .map(String::as_str)
            .collect();
        if missing.is_empty() {
            format!(
                "No passage contains all identifier constraints: {}.",
                identifiers.join(", ")
            )
        } else {
            format!(
                "No exact identifier match for {} in the indexed collection.",
                missing.join(", ")
            )
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Hit {
    pub rank: usize,
    pub document_id: String,
    pub passage_id: String,
    pub title: String,
    pub passage_text: String,
    pub score: f64,
    pub identifier_match: bool,
    pub semantic_rank: Option<usize>,
    pub bm25_rank: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relative_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passage_metadata: Option<search::PassageMetadata>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct IdentifierInfo {
    pub mode: &'static str,
    pub identifiers: Vec<String>,
    pub found: Option<bool>,
    pub message: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SearchTimings {
    pub query_processing_ms: f64,
    pub query_embedding_ms: Option<f64>,
    pub ranking_ms: f64,
}

#[derive(Clone, Debug)]
pub struct Outcome {
    pub results: Vec<Hit>,
    pub identifier: IdentifierInfo,
    pub timings: SearchTimings,
}

/// Run hybrid retrieval with an identifier constraint over semantic and BM25
/// ranks. Raw semantic and BM25 scores are never added together.
pub fn search(
    semantic: &search::Index,
    bm25: &bm25::Index,
    hybrid: &HybridIndex,
    model: &Embedder,
    query: &str,
    top_k: usize,
) -> Result<Outcome, Error> {
    let start = Instant::now();
    if query.trim().is_empty() {
        return Err(Error::EmptyQuery);
    }
    let analysis = analyze_query(query);
    let terms: BTreeSet<String> = bm25::tokenize(query).into_iter().collect();
    if terms.is_empty() {
        return Err(Error::NoSearchableTerms);
    }
    let mut tokenizer = model.tokenizer();
    tokenizer
        .with_truncation(None::<TruncationParams>)
        .map_err(failed)?;
    tokenizer.with_padding(None);
    if tokenizer.encode(query, true).map_err(failed)?.len() > 256 {
        return Err(Error::QueryTooManyTokens);
    }
    let query_processing_ms = millis(start);

    let matched = if analysis.identifiers.is_empty() {
        None
    } else {
        Some(hybrid.identifier_matches(&analysis.identifiers))
    };
    let found = matched.as_ref().map(|matches| !matches.is_empty());
    let message = if found == Some(false) {
        Some(hybrid.missing_message(&analysis.identifiers))
    } else {
        None
    };
    let identifier = IdentifierInfo {
        mode: analysis.mode(),
        identifiers: analysis.identifiers,
        found,
        message,
    };
    if matched.as_ref().is_some_and(Vec::is_empty) {
        return Ok(Outcome {
            results: Vec::new(),
            identifier,
            timings: SearchTimings {
                query_processing_ms,
                query_embedding_ms: None,
                ranking_ms: 0.0,
            },
        });
    }

    let embedding_start = Instant::now();
    let vector = model.embed(query).map_err(failed)?;
    let query_embedding_ms = millis(embedding_start);
    let ranking_start = Instant::now();
    let semantic_hits = semantic
        .rank(&vector, semantic.passages.len())
        .map_err(failed)?;
    let bm25_hits = bm25
        .search_terms(terms, bm25.passages.len())
        .map_err(failed)?;

    let count = semantic.passages.len();
    let mut scores = vec![0.0; count];
    let mut semantic_ranks: Vec<Option<usize>> = vec![None; count];
    let mut bm25_ranks: Vec<Option<usize>> = vec![None; count];
    for (position, hit) in semantic_hits.iter().enumerate() {
        let index = hybrid
            .passage_index(&hit.passage.passage_id)
            .ok_or_else(|| Error::Search("semantic passage absent from hybrid index".into()))?;
        let rank = position + 1;
        semantic_ranks[index] = Some(rank);
        scores[index] += 1.0 / (RRF_K as f64 + rank as f64);
    }
    for (position, hit) in bm25_hits.iter().enumerate() {
        let index = hybrid
            .passage_index(&hit.passage.passage_id)
            .ok_or_else(|| Error::Search("BM25 passage absent from hybrid index".into()))?;
        let rank = position + 1;
        bm25_ranks[index] = Some(rank);
        scores[index] += 1.0 / (RRF_K as f64 + rank as f64);
    }

    let mut candidates: Vec<usize> = match &matched {
        Some(matches) => matches.clone(),
        None => (0..count).collect(),
    };
    candidates.sort_by(|&left, &right| {
        scores[right]
            .total_cmp(&scores[left])
            .then_with(|| {
                semantic_ranks[left]
                    .unwrap_or(usize::MAX)
                    .cmp(&semantic_ranks[right].unwrap_or(usize::MAX))
            })
            .then_with(|| {
                bm25_ranks[left]
                    .unwrap_or(usize::MAX)
                    .cmp(&bm25_ranks[right].unwrap_or(usize::MAX))
            })
            .then_with(|| {
                semantic.passages[left]
                    .document_id
                    .cmp(&semantic.passages[right].document_id)
            })
            .then_with(|| {
                semantic.passages[left]
                    .ordinal
                    .cmp(&semantic.passages[right].ordinal)
            })
    });
    candidates.truncate(top_k);
    let identifier_match = !identifier.identifiers.is_empty();
    let results = candidates
        .into_iter()
        .enumerate()
        .map(|(position, index)| {
            let passage = &semantic.passages[index];
            Hit {
                rank: position + 1,
                document_id: passage.document_id.clone(),
                passage_id: passage.passage_id.clone(),
                title: passage.title.clone(),
                passage_text: passage.text.clone(),
                score: scores[index],
                identifier_match,
                semantic_rank: semantic_ranks[index],
                bm25_rank: bm25_ranks[index],
                relative_path: passage
                    .metadata
                    .as_ref()
                    .map(|metadata| metadata.relative_path.clone()),
                passage_metadata: passage.metadata.clone(),
            }
        })
        .collect();
    let ranking_ms = millis(ranking_start);
    Ok(Outcome {
        results,
        identifier,
        timings: SearchTimings {
            query_processing_ms,
            query_embedding_ms: Some(query_embedding_ms),
            ranking_ms,
        },
    })
}
