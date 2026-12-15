//! Deterministic heading context for directory passage retrieval.
//!
//! The context is derived only from source metadata: the document title, the
//! current section heading and the parent heading hierarchy. No generative
//! model is used. Context is kept separate from the original passage text and
//! is applied independently to semantic and BM25 retrieval inputs.
use crate::{
    chunking::{MAX_PASSAGE_TOKENS, MODEL_MAX_TOKENS},
    Result,
};
use serde::{Deserialize, Serialize};
use std::{fmt, io, str::FromStr};
use tokenizers::Tokenizer;

pub const CONTEXT_BUDGET_POLICY: &str = "preserve the full source passage; cap the heading prefix; drop a separate document title first, then drop outermost heading levels; omit context if no level fits; semantic input must be <=254 content tokens and <=256 tokens including specials";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ContextPolicy {
    #[default]
    None,
    CurrentHeading,
    HeadingHierarchy,
    TitleAndHeadingHierarchy,
}

impl fmt::Display for ContextPolicy {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::None => "none",
            Self::CurrentHeading => "current-heading",
            Self::HeadingHierarchy => "heading-hierarchy",
            Self::TitleAndHeadingHierarchy => "title-and-heading-hierarchy",
        })
    }
}

impl FromStr for ContextPolicy {
    type Err = String;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "none" => Ok(Self::None),
            "current-heading" => Ok(Self::CurrentHeading),
            "heading-hierarchy" => Ok(Self::HeadingHierarchy),
            "title-and-heading-hierarchy" => Ok(Self::TitleAndHeadingHierarchy),
            _ => Err(
                "context policy must be 'none', 'current-heading', 'heading-hierarchy' or 'title-and-heading-hierarchy'"
                    .to_owned(),
            ),
        }
    }
}

pub fn default_context_token_budget() -> usize {
    48
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChannelContextConfig {
    #[serde(default)]
    pub policy: ContextPolicy,
    #[serde(default = "default_context_token_budget")]
    pub max_tokens: usize,
}

impl Default for ChannelContextConfig {
    fn default() -> Self {
        Self {
            policy: ContextPolicy::None,
            max_tokens: default_context_token_budget(),
        }
    }
}

impl ChannelContextConfig {
    pub fn validate(&self) -> Result<()> {
        if self.max_tokens == 0 || self.max_tokens > MAX_PASSAGE_TOKENS {
            return Err(invalid("context token budget must be between 1 and 254"));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ContextEnrichmentConfig {
    #[serde(default)]
    pub semantic: ChannelContextConfig,
    #[serde(default)]
    pub bm25: ChannelContextConfig,
}

impl ContextEnrichmentConfig {
    pub fn validate(&self) -> Result<()> {
        self.semantic.validate()?;
        self.bm25.validate()
    }

    pub fn is_enabled(&self) -> bool {
        self.semantic.policy != ContextPolicy::None || self.bm25.policy != ContextPolicy::None
    }
}

/// Per-passage context diagnostics and the exact prefixes used for retrieval.
///
/// `PassageMetadata.semantic_input` and `.bm25_input` hold the complete
/// retrieval inputs when context was applied. The original source passage is
/// always `Passage.text`. These fields therefore keep the original passage,
/// the enriched inputs and the provenance distinct.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PassageContext {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semantic_prefix: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bm25_prefix: Option<String>,
    #[serde(default)]
    pub semantic_prefix_tokens: usize,
    #[serde(default)]
    pub bm25_prefix_tokens: usize,
    #[serde(default)]
    pub semantic_content_tokens: usize,
    #[serde(default)]
    pub semantic_input_tokens: usize,
    #[serde(default)]
    pub bm25_content_tokens: usize,
    #[serde(default)]
    pub bm25_terms: usize,
    #[serde(default)]
    pub semantic_truncated: bool,
    #[serde(default)]
    pub semantic_omitted: bool,
    #[serde(default)]
    pub bm25_truncated: bool,
    #[serde(default)]
    pub bm25_omitted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChannelKind {
    Semantic,
    Bm25,
}

#[derive(Clone, Debug)]
pub(crate) struct ChannelApplication {
    pub prefix: Option<String>,
    pub input: Option<String>,
    pub prefix_tokens: usize,
    pub content_tokens: usize,
    pub total_tokens: usize,
    pub attempted: bool,
    pub truncated: bool,
    pub omitted: bool,
}

fn invalid(message: impl Into<String>) -> Box<dyn std::error::Error + Send + Sync> {
    io::Error::new(io::ErrorKind::InvalidData, message.into()).into()
}

fn token_len(tokenizer: &Tokenizer, text: &str, special_tokens: bool) -> Result<usize> {
    Ok(tokenizer.encode(text, special_tokens)?.len())
}

fn normalize_segment(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn suffixes(segments: &[String]) -> Vec<Vec<String>> {
    (0..segments.len())
        .map(|start| segments[start..].to_vec())
        .filter(|candidate| !candidate.is_empty())
        .collect()
}

fn context_candidates(
    policy: ContextPolicy,
    title: &str,
    heading_path: &[String],
    section_heading: Option<&str>,
) -> Vec<Vec<String>> {
    let title = normalize_segment(title);
    let hierarchy: Vec<String> = heading_path
        .iter()
        .map(|heading| normalize_segment(heading))
        .filter(|heading| !heading.is_empty())
        .collect();
    let mut candidates = match policy {
        ContextPolicy::None => Vec::new(),
        ContextPolicy::CurrentHeading => section_heading
            .map(normalize_segment)
            .filter(|heading| !heading.is_empty())
            .or_else(|| hierarchy.last().cloned())
            .map(|heading| vec![vec![heading]])
            .unwrap_or_default(),
        ContextPolicy::HeadingHierarchy => suffixes(&hierarchy),
        ContextPolicy::TitleAndHeadingHierarchy => {
            if hierarchy.is_empty() {
                if title.is_empty() {
                    Vec::new()
                } else {
                    vec![vec![title]]
                }
            } else {
                let mut candidates = Vec::new();
                if !title.is_empty() && title != hierarchy[0] {
                    let mut full = Vec::with_capacity(hierarchy.len() + 1);
                    full.push(title);
                    full.extend(hierarchy.iter().cloned());
                    candidates.push(full);
                }
                candidates.extend(suffixes(&hierarchy));
                candidates
            }
        }
    };
    if candidates.len() > 1 {
        let mut unique = Vec::new();
        for candidate in candidates {
            if !unique.contains(&candidate) {
                unique.push(candidate);
            }
        }
        candidates = unique;
    }
    candidates
}

/// Apply heading context to one retrieval channel.
///
/// The source passage is never truncated. If no candidate prefix fits the
/// channel budget and the semantic model limits, the context is omitted and
/// the source passage is used unchanged. All limits are checked with the
/// untruncated tokenizer.
pub(crate) fn apply_context(
    tokenizer: &Tokenizer,
    config: &ChannelContextConfig,
    kind: ChannelKind,
    document_title: &str,
    heading_path: &[String],
    section_heading: Option<&str>,
    source_text: &str,
) -> Result<ChannelApplication> {
    let source_content = token_len(tokenizer, source_text, false)?;
    let source_total = token_len(tokenizer, source_text, true)?;
    if kind == ChannelKind::Semantic
        && (source_content > MAX_PASSAGE_TOKENS || source_total > MODEL_MAX_TOKENS)
    {
        return Err(invalid(format!(
            "source passage exceeds the model input budget: {source_content} content tokens, {source_total} total tokens"
        )));
    }
    if config.policy == ContextPolicy::None {
        return Ok(ChannelApplication {
            prefix: None,
            input: None,
            prefix_tokens: 0,
            content_tokens: source_content,
            total_tokens: source_total,
            attempted: false,
            truncated: false,
            omitted: false,
        });
    }
    let candidates =
        context_candidates(config.policy, document_title, heading_path, section_heading);
    let mut truncated = false;
    for segments in candidates {
        if segments.is_empty() {
            continue;
        }
        let prefix = format!("{}\n\n", segments.join(" > "));
        let prefix_tokens = token_len(tokenizer, &prefix, false)?;
        if prefix_tokens > config.max_tokens {
            truncated = true;
            continue;
        }
        let input = format!("{prefix}{source_text}");
        let content_tokens = token_len(tokenizer, &input, false)?;
        let total_tokens = token_len(tokenizer, &input, true)?;
        let fits = match kind {
            ChannelKind::Semantic => {
                content_tokens <= MAX_PASSAGE_TOKENS && total_tokens <= MODEL_MAX_TOKENS
            }
            ChannelKind::Bm25 => true,
        };
        if !fits {
            truncated = true;
            continue;
        }
        return Ok(ChannelApplication {
            prefix: Some(prefix),
            input: Some(input),
            prefix_tokens,
            content_tokens,
            total_tokens,
            attempted: true,
            truncated,
            omitted: false,
        });
    }
    Ok(ChannelApplication {
        prefix: None,
        input: None,
        prefix_tokens: 0,
        content_tokens: source_content,
        total_tokens: source_total,
        attempted: true,
        truncated,
        omitted: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Embedder;
    use tokenizers::TruncationParams;

    fn tokenizer(model: &Embedder) -> Result<Tokenizer> {
        let mut tokenizer = model.tokenizer();
        tokenizer.with_padding(None);
        tokenizer.with_truncation(None::<TruncationParams>)?;
        Ok(tokenizer)
    }

    #[test]
    fn candidates_drop_title_then_outermost_headings() {
        let hierarchy = vec!["Guide".to_owned(), "Parent".to_owned(), "Child".to_owned()];
        assert_eq!(
            context_candidates(
                ContextPolicy::TitleAndHeadingHierarchy,
                "Guide",
                &hierarchy,
                Some("Child"),
            ),
            vec![
                hierarchy.clone(),
                vec!["Parent".to_owned(), "Child".to_owned()],
                vec!["Child".to_owned()]
            ]
        );
        assert_eq!(
            context_candidates(
                ContextPolicy::TitleAndHeadingHierarchy,
                "External Title",
                &hierarchy,
                Some("Child"),
            ),
            vec![
                vec![
                    "External Title".to_owned(),
                    "Guide".to_owned(),
                    "Parent".to_owned(),
                    "Child".to_owned()
                ],
                hierarchy.clone(),
                vec!["Parent".to_owned(), "Child".to_owned()],
                vec!["Child".to_owned()]
            ]
        );
        assert_eq!(
            context_candidates(
                ContextPolicy::CurrentHeading,
                "Guide",
                &hierarchy,
                Some("Child"),
            ),
            vec![vec!["Child".to_owned()]]
        );
        assert!(
            context_candidates(ContextPolicy::HeadingHierarchy, "Guide", &[], None,).is_empty()
        );
    }

    #[test]
    fn disabled_context_does_not_attempt_enrichment() -> Result<()> {
        let model = Embedder::load()?;
        let tokenizer = tokenizer(&model)?;
        let application = apply_context(
            &tokenizer,
            &ChannelContextConfig::default(),
            ChannelKind::Semantic,
            "Guide",
            &["Guide".to_owned(), "Procedure".to_owned()],
            Some("Procedure"),
            "Close the valve.",
        )?;
        assert!(!application.attempted);
        assert!(!application.truncated);
        assert!(!application.omitted);
        assert!(application.prefix.is_none());
        assert!(application.input.is_none());
        assert_eq!(application.prefix_tokens, 0);
        assert_eq!(
            application.content_tokens,
            tokenizer.encode("Close the valve.", false)?.len()
        );
        Ok(())
    }

    #[test]
    fn context_is_omitted_rather_than_truncating_a_near_limit_source() -> Result<()> {
        let model = Embedder::load()?;
        let tokenizer = tokenizer(&model)?;
        let mut source = String::new();
        for _ in 0..253 {
            source.push_str("alpha ");
        }
        let source_content = tokenizer.encode(source.as_str(), false)?.len();
        let source_total = tokenizer.encode(source.as_str(), true)?.len();
        assert!(source_content <= MAX_PASSAGE_TOKENS);
        assert!(source_total <= MODEL_MAX_TOKENS);
        let application = apply_context(
            &tokenizer,
            &ChannelContextConfig {
                policy: ContextPolicy::HeadingHierarchy,
                max_tokens: 48,
            },
            ChannelKind::Semantic,
            "Guide",
            &["Guide".to_owned(), "Long section".to_owned()],
            Some("Long section"),
            &source,
        )?;
        assert!(application.attempted);
        assert!(application.omitted);
        assert!(application.truncated);
        assert!(application.prefix.is_none());
        assert!(application.input.is_none());
        assert_eq!(application.content_tokens, source_content);
        assert_eq!(application.total_tokens, source_total);
        Ok(())
    }

    #[test]
    fn context_is_shortened_before_it_is_omitted() -> Result<()> {
        let model = Embedder::load()?;
        let tokenizer = tokenizer(&model)?;
        let application = apply_context(
            &tokenizer,
            &ChannelContextConfig {
                policy: ContextPolicy::TitleAndHeadingHierarchy,
                max_tokens: 3,
            },
            ChannelKind::Semantic,
            "A very long document title that consumes many tokens",
            &[
                "A very long document title that consumes many tokens".to_owned(),
                "Another long parent heading".to_owned(),
                "Child".to_owned(),
            ],
            Some("Child"),
            "Close the valve.",
        )?;
        assert!(application.attempted);
        assert!(application.truncated);
        assert!(!application.omitted);
        assert_eq!(application.prefix.as_deref(), Some("Child\n\n"));
        assert!(application.prefix_tokens <= 3);
        assert!(application.prefix_tokens > 0);
        Ok(())
    }

    #[test]
    fn unicode_repeated_headings_and_empty_segments_are_deterministic() -> Result<()> {
        let model = Embedder::load()?;
        let tokenizer = tokenizer(&model)?;
        let heading_path = vec![
            "Überprüfung".to_owned(),
            String::new(),
            "Ventil — 20 °C".to_owned(),
            "Überprüfung".to_owned(),
        ];
        let config = ChannelContextConfig {
            policy: ContextPolicy::HeadingHierarchy,
            max_tokens: 48,
        };
        let first = apply_context(
            &tokenizer,
            &config,
            ChannelKind::Semantic,
            "Handbuch",
            &heading_path,
            Some("Überprüfung"),
            "Ventil bei 20 °C schließen.",
        )?;
        let second = apply_context(
            &tokenizer,
            &config,
            ChannelKind::Semantic,
            "Handbuch",
            &heading_path,
            Some("Überprüfung"),
            "Ventil bei 20 °C schließen.",
        )?;
        assert_eq!(first.prefix, second.prefix);
        assert_eq!(first.input, second.input);
        let prefix = first.prefix.as_deref().expect("context prefix");
        assert_eq!(prefix, "Überprüfung > Ventil — 20 °C > Überprüfung\n\n");
        assert!(first
            .input
            .as_deref()
            .expect("input")
            .ends_with("Ventil bei 20 °C schließen."));
        assert!(!first.truncated);
        assert!(!first.omitted);
        Ok(())
    }

    #[test]
    fn bm25_context_is_not_subject_to_the_embedding_limit() -> Result<()> {
        let model = Embedder::load()?;
        let tokenizer = tokenizer(&model)?;
        let mut source = String::new();
        for _ in 0..252 {
            source.push_str("alpha ");
        }
        let application = apply_context(
            &tokenizer,
            &ChannelContextConfig {
                policy: ContextPolicy::CurrentHeading,
                max_tokens: 48,
            },
            ChannelKind::Bm25,
            "Guide",
            &["Guide".to_owned(), "Section".to_owned()],
            Some("Section"),
            &source,
        )?;
        assert!(application.prefix.is_some());
        assert!(application.input.is_some());
        assert!(!application.omitted);
        Ok(())
    }
}
