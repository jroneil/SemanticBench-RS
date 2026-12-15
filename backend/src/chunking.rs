//! Deterministic document chunking for directory sources.
//!
//! Synthetic indexes keep using the historical token chunker in `search`.
//! Directory documents can use that same fixed-token chunker or a
//! heading-aware structural chunker. Both paths enforce the model token limit
//! without silently truncating content.
use crate::{context::ContextEnrichmentConfig, Result};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, fmt, io, str::FromStr, time::Instant};
use tokenizers::{Tokenizer, TruncationParams};

pub const MODEL_MAX_TOKENS: usize = 256;
pub const MAX_PASSAGE_TOKENS: usize = 254;
pub const DEFAULT_CHUNK_TOKENS: usize = 128;
pub const DEFAULT_CHUNK_OVERLAP: usize = 0;
pub const DEFAULT_TAIL_MINIMUM_TOKENS: usize = 32;
/// The observable boundary algorithm introduced in Phase 11.
///
/// Phase 12 optimizations must preserve this version's output. Any later
/// change to passage boundaries, text or provenance must bump the version.
pub const CHUNKING_ALGORITHM_VERSION: &str = "phase11-heading-aware-v1";
/// Version of the optional tail-balancing and contextual-input implementation.
///
/// The base Phase 11 chunk-boundary algorithm remains
/// `CHUNKING_ALGORITHM_VERSION`; this version identifies the optional
/// post-chunking transforms.
pub const PASSAGE_TRANSFORM_VERSION: &str = "phase13-tail-balancing-context-v1";

fn invalid(message: impl Into<String>) -> Box<dyn std::error::Error + Send + Sync> {
    io::Error::new(io::ErrorKind::InvalidData, message.into()).into()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ChunkingStrategy {
    Fixed,
    #[default]
    Heading,
}

impl fmt::Display for ChunkingStrategy {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Fixed => "fixed",
            Self::Heading => "heading",
        })
    }
}

impl FromStr for ChunkingStrategy {
    type Err = String;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "fixed" => Ok(Self::Fixed),
            "heading" => Ok(Self::Heading),
            _ => Err("chunk strategy must be 'fixed' or 'heading'".to_owned()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectoryChunkConfig {
    pub strategy: ChunkingStrategy,
    pub max_tokens: usize,
    pub overlap: usize,
}

impl Default for DirectoryChunkConfig {
    fn default() -> Self {
        Self {
            strategy: ChunkingStrategy::default(),
            max_tokens: DEFAULT_CHUNK_TOKENS,
            overlap: DEFAULT_CHUNK_OVERLAP,
        }
    }
}

impl DirectoryChunkConfig {
    pub fn validate(&self) -> Result<()> {
        validate_limits(self.max_tokens, self.overlap)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TailBalancingConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_minimum_tail_tokens")]
    pub minimum_tail_tokens: usize,
}

pub fn default_minimum_tail_tokens() -> usize {
    DEFAULT_TAIL_MINIMUM_TOKENS
}

impl Default for TailBalancingConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            minimum_tail_tokens: default_minimum_tail_tokens(),
        }
    }
}

impl TailBalancingConfig {
    pub fn validate(&self, max_tokens: usize) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }
        if self.minimum_tail_tokens == 0 || self.minimum_tail_tokens > max_tokens {
            return Err(invalid(
                "minimum tail tokens must be between 1 and the chunk token budget",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct DirectoryPassageConfig {
    #[serde(default)]
    pub chunking: DirectoryChunkConfig,
    #[serde(default)]
    pub tail_balancing: TailBalancingConfig,
    #[serde(default)]
    pub context_enrichment: ContextEnrichmentConfig,
}

impl DirectoryPassageConfig {
    pub fn validate(&self) -> Result<()> {
        self.chunking.validate()?;
        if self.tail_balancing.enabled && self.chunking.strategy != ChunkingStrategy::Heading {
            return Err(invalid(
                "tail balancing requires the heading-aware chunking strategy",
            ));
        }
        self.tail_balancing.validate(self.chunking.max_tokens)?;
        self.context_enrichment.validate()
    }
}

fn validate_limits(max_tokens: usize, overlap: usize) -> Result<()> {
    if max_tokens == 0 || max_tokens > MAX_PASSAGE_TOKENS || overlap >= max_tokens {
        return Err(invalid(
            "chunk size must be 1..=254 and overlap smaller than chunk size",
        ));
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixedChunkSpan {
    pub start_byte: usize,
    pub end_byte: usize,
    pub token_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub text: String,
    pub start_byte: usize,
    pub end_byte: usize,
    pub token_count: usize,
    pub section_heading: Option<String>,
    pub heading_path: Vec<String>,
    pub line_start: usize,
    pub line_end: usize,
    pub strategy: ChunkingStrategy,
    pub tail_balanced: bool,
}

/// Optional timing and counter diagnostics for chunking benchmarks.
///
/// The production `chunk_document` path runs with diagnostics disabled. The
/// counters and timings are active only in `chunk_document_profiled`.
#[derive(Clone, Debug, Default, Serialize)]
pub struct ChunkingProfile {
    pub total_ms: f64,
    pub parse_ms: f64,
    pub line_starts_ms: f64,
    pub tokenization_ms: f64,
    pub span_generation_ms: f64,
    pub pack_ms: f64,
    pub tail_balance_ms: f64,
    pub overlap_ms: f64,
    pub assembly_ms: f64,
    pub tokenizer_calls: usize,
    pub tokenized_bytes: usize,
    pub fits_checks: usize,
    pub fits_bytes: usize,
    pub sections: usize,
    pub pieces: usize,
    pub chunks: usize,
    pub heading_path_clones: usize,
    pub tail_balanced_sections: usize,
    pub tail_tokens_moved: usize,
    pub tail_paragraph_boundaries: usize,
    pub tail_sentence_boundaries: usize,
    pub tail_fallbacks: usize,
    #[serde(skip)]
    active: bool,
}

impl ChunkingProfile {
    fn enabled() -> Self {
        Self {
            active: true,
            ..Self::default()
        }
    }

    fn record_encode(&mut self, text: &str, elapsed: std::time::Duration) {
        if self.active {
            self.tokenizer_calls += 1;
            self.tokenized_bytes += text.len();
            self.tokenization_ms += elapsed.as_secs_f64() * 1000.0;
        }
    }
}

pub(crate) fn prepared_tokenizer(tokenizer: &Tokenizer) -> Result<Tokenizer> {
    let mut tokenizer = tokenizer.clone();
    tokenizer.with_padding(None);
    tokenizer.with_truncation(None::<TruncationParams>)?;
    Ok(tokenizer)
}

fn encode(
    tokenizer: &Tokenizer,
    text: &str,
    add_special_tokens: bool,
    profile: &mut ChunkingProfile,
) -> Result<tokenizers::Encoding> {
    let start = profile.active.then(Instant::now);
    let encoding = tokenizer.encode(text, add_special_tokens)?;
    if let Some(start) = start {
        profile.record_encode(text, start.elapsed());
    }
    Ok(encoding)
}

fn encode_offsets(
    tokenizer: &Tokenizer,
    text: &str,
    profile: &mut ChunkingProfile,
) -> Result<Vec<(usize, usize)>> {
    let encoding = encode(tokenizer, text, false, profile)?;
    let offsets = encoding.get_offsets();
    if offsets.is_empty() {
        return Err(invalid("document contains no tokens"));
    }
    Ok(offsets.to_vec())
}

fn token_counts(
    tokenizer: &Tokenizer,
    text: &str,
    profile: &mut ChunkingProfile,
) -> Result<(usize, usize)> {
    let no_special = encode(tokenizer, text, false, profile)?.len();
    let with_special = encode(tokenizer, text, true, profile)?.len();
    Ok((no_special, with_special))
}

fn fits(
    tokenizer: &Tokenizer,
    text: &str,
    max_tokens: usize,
    profile: &mut ChunkingProfile,
) -> Result<bool> {
    if profile.active {
        profile.fits_checks += 1;
        profile.fits_bytes += text.len();
    }
    let (no_special, with_special) = token_counts(tokenizer, text, profile)?;
    Ok(with_special <= MODEL_MAX_TOKENS && no_special <= max_tokens)
}

fn span_end_for_start(
    text: &str,
    tokenizer: &Tokenizer,
    offsets: &[(usize, usize)],
    start: usize,
    max_tokens: usize,
    profile: &mut ChunkingProfile,
) -> Result<(usize, usize, usize)> {
    let start_byte = offsets[start].0;
    let mut end = (start + max_tokens).min(offsets.len());
    // Prefer ending after a sentence or paragraph when there is a useful boundary.
    if end < offsets.len() {
        for index in ((start + 1)..=end).rev() {
            let boundary = offsets[index].0;
            if text[..boundary].trim_end().ends_with(['.', '!', '?'])
                || text[..boundary].ends_with("\n\n")
            {
                end = index;
                break;
            }
        }
    }
    // Retokenizing a split word can change the token count. Reduce the
    // boundary in token space rather than emitting an oversized passage
    // or silently truncating it.
    loop {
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
        let (no_special, with_special) = token_counts(tokenizer, candidate, profile)?;
        if with_special <= MODEL_MAX_TOKENS && no_special <= max_tokens {
            return Ok((end, end_byte, no_special));
        }
        if end <= start + 1 {
            return Err(invalid("passage exceeds token budget after retokenization"));
        }
        end -= 1;
    }
}

fn fixed_token_spans_prepared(
    text: &str,
    tokenizer: &Tokenizer,
    max_tokens: usize,
    overlap: usize,
    profile: &mut ChunkingProfile,
) -> Result<Vec<FixedChunkSpan>> {
    validate_limits(max_tokens, overlap)?;
    if text.trim().is_empty() {
        return Err(invalid("empty document text"));
    }
    let offsets = encode_offsets(tokenizer, text, profile)?;
    let mut result = Vec::new();
    let mut start = 0usize;
    while start < offsets.len() {
        let start_byte = offsets[start].0;
        let (next_start, end_byte, token_count) =
            span_end_for_start(text, tokenizer, &offsets, start, max_tokens, profile)?;
        result.push(FixedChunkSpan {
            start_byte,
            end_byte,
            token_count,
        });
        if next_start == offsets.len() {
            break;
        }
        start = next_start.saturating_sub(overlap).max(start + 1);
    }
    Ok(result)
}

pub fn fixed_token_spans(
    text: &str,
    tokenizer: &Tokenizer,
    max_tokens: usize,
    overlap: usize,
) -> Result<Vec<FixedChunkSpan>> {
    validate_limits(max_tokens, overlap)?;
    let tokenizer = prepared_tokenizer(tokenizer)?;
    fixed_token_spans_prepared(
        text,
        &tokenizer,
        max_tokens,
        overlap,
        &mut ChunkingProfile::default(),
    )
}

fn first_fixed_span_prepared(
    text: &str,
    tokenizer: &Tokenizer,
    max_tokens: usize,
    profile: &mut ChunkingProfile,
) -> Result<FixedChunkSpan> {
    if text.trim().is_empty() {
        return Err(invalid("empty document text"));
    }
    let offsets = bounded_token_offsets(tokenizer, text, max_tokens, profile)?;
    let (_, end_byte, token_count) =
        span_end_for_start(text, tokenizer, &offsets, 0, max_tokens, profile)?;
    Ok(FixedChunkSpan {
        start_byte: 0,
        end_byte,
        token_count,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BlockKind {
    Heading { level: usize },
    Paragraph,
    List,
    Table,
    CodeBlock,
    BlockQuote,
    Rule,
    Other,
}

#[derive(Clone, Debug)]
struct Block {
    kind: BlockKind,
    start_byte: usize,
    end_byte: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct HeadingInfo {
    level: usize,
    title: String,
}

#[derive(Clone, Debug)]
struct Section {
    heading: Option<HeadingInfo>,
    heading_path: Vec<String>,
    blocks: Vec<Block>,
    start_byte: usize,
    end_byte: usize,
}

#[derive(Clone, Debug, Default)]
struct ParsedDocument {
    sections: Vec<Section>,
}

fn heading_level(level: HeadingLevel) -> usize {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn block_kind(tag: &Tag<'_>) -> BlockKind {
    match tag {
        Tag::Heading { level, .. } => BlockKind::Heading {
            level: heading_level(*level),
        },
        Tag::Paragraph => BlockKind::Paragraph,
        Tag::List(_) => BlockKind::List,
        Tag::Table(_) => BlockKind::Table,
        Tag::CodeBlock(_) => BlockKind::CodeBlock,
        Tag::BlockQuote(_) => BlockKind::BlockQuote,
        Tag::HtmlBlock => BlockKind::Other,
        Tag::FootnoteDefinition(_) => BlockKind::Other,
        Tag::DefinitionList => BlockKind::Other,
        Tag::DefinitionListTitle => BlockKind::Other,
        Tag::DefinitionListDefinition => BlockKind::Other,
        Tag::TableHead => BlockKind::Other,
        Tag::TableRow => BlockKind::Other,
        Tag::TableCell => BlockKind::Other,
        Tag::Superscript | Tag::Subscript => BlockKind::Other,
        Tag::Emphasis
        | Tag::Strong
        | Tag::Strikethrough
        | Tag::Link { .. }
        | Tag::Image { .. }
        | Tag::MetadataBlock(_) => BlockKind::Other,
        Tag::Item => BlockKind::Other,
    }
}

fn normalize_heading(text: &str) -> String {
    let title = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() {
        "Untitled section".to_owned()
    } else {
        title
    }
}

fn sections_from_blocks_and_titles(
    blocks: Vec<Block>,
    titles: &std::collections::HashMap<usize, String>,
) -> Vec<Section> {
    let mut sections = Vec::new();
    let mut current: Option<Section> = None;
    let mut stack: Vec<HeadingInfo> = Vec::new();
    for block in blocks {
        if let BlockKind::Heading { level } = block.kind {
            if let Some(section) = current.take() {
                if !section.blocks.is_empty() {
                    sections.push(section);
                }
            }
            while stack.last().is_some_and(|heading| heading.level >= level) {
                stack.pop();
            }
            let title = titles
                .get(&block.start_byte)
                .cloned()
                .unwrap_or_else(|| "Untitled section".to_owned());
            stack.push(HeadingInfo {
                level,
                title: title.clone(),
            });
            let heading_path = stack.iter().map(|heading| heading.title.clone()).collect();
            let start_byte = block.start_byte;
            let end_byte = block.end_byte;
            current = Some(Section {
                heading: Some(HeadingInfo { level, title }),
                heading_path,
                blocks: vec![block],
                start_byte,
                end_byte,
            });
            continue;
        }
        let section = current.get_or_insert_with(|| Section {
            heading: None,
            heading_path: Vec::new(),
            blocks: Vec::new(),
            start_byte: block.start_byte,
            end_byte: block.end_byte,
        });
        if section.blocks.is_empty() {
            section.start_byte = block.start_byte;
        }
        section.end_byte = block.end_byte;
        section.blocks.push(block);
    }
    if let Some(section) = current {
        if !section.blocks.is_empty() {
            sections.push(section);
        }
    }
    sections
}

fn parse_markdown(text: &str) -> ParsedDocument {
    let bom_offset = if text.starts_with('\u{feff}') {
        '\u{feff}'.len_utf8()
    } else {
        0
    };
    let source = &text[bom_offset..];
    let options =
        Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH;
    let mut depth = 0usize;
    let mut blocks = Vec::new();
    let mut titles = std::collections::HashMap::new();
    let mut current_heading: Option<(usize, String)> = None;
    for (event, range) in Parser::new_ext(source, options).into_offset_iter() {
        match &event {
            Event::Start(tag) => {
                if depth == 0 {
                    let kind = block_kind(tag);
                    let start_byte = range.start + bom_offset;
                    let end_byte = range.end + bom_offset;
                    if matches!(tag, Tag::Heading { .. }) {
                        current_heading = Some((blocks.len(), String::new()));
                    }
                    blocks.push(Block {
                        kind,
                        start_byte,
                        end_byte,
                    });
                }
                depth += 1;
            }
            Event::End(tag_end) => {
                depth = depth.saturating_sub(1);
                if depth == 0 && matches!(tag_end, TagEnd::Heading(_)) {
                    if let Some((block_index, title)) = current_heading.take() {
                        if let Some(block) = blocks.get_mut(block_index) {
                            let heading = normalize_heading(&title);
                            titles.insert(block.start_byte, heading);
                        }
                    }
                }
            }
            Event::Rule if depth == 0 => {
                blocks.push(Block {
                    kind: BlockKind::Rule,
                    start_byte: range.start + bom_offset,
                    end_byte: range.end + bom_offset,
                });
            }
            _ => {}
        }
        if let Some((_, title)) = &mut current_heading {
            match &event {
                Event::Text(text) => title.push_str(text),
                Event::Code(text) => title.push_str(text),
                Event::InlineMath(text) | Event::DisplayMath(text) => title.push_str(text),
                Event::SoftBreak | Event::HardBreak => title.push(' '),
                _ => {}
            }
        }
    }
    let sections = sections_from_blocks_and_titles(blocks, &titles);
    ParsedDocument { sections }
}

fn parse_plain_text(text: &str) -> ParsedDocument {
    let mut blocks = Vec::new();
    let mut block_start = None;
    let mut block_end = 0usize;
    let mut line_start = 0usize;
    for line in text.split_inclusive('\n') {
        let content_end = line.strip_suffix('\n').map_or(line.len(), str::len);
        let line_end = line_start + line.len();
        if line[..content_end].trim().is_empty() {
            if let Some(start) = block_start.take() {
                blocks.push(Block {
                    kind: BlockKind::Paragraph,
                    start_byte: start,
                    end_byte: block_end,
                });
            }
        } else {
            if block_start.is_none() {
                block_start = Some(line_start);
            }
            block_end = line_end;
        }
        line_start = line_end;
    }
    if let Some(start) = block_start {
        blocks.push(Block {
            kind: BlockKind::Paragraph,
            start_byte: start,
            end_byte: block_end,
        });
    }
    ParsedDocument {
        sections: sections_from_blocks_and_titles(blocks, &std::collections::HashMap::new()),
    }
}

fn section_heading_and_path(section: &Section) -> (Option<String>, Vec<String>) {
    (
        section
            .heading
            .as_ref()
            .map(|heading| heading.title.clone()),
        section.heading_path.clone(),
    )
}

fn section_is_empty(section: &Section) -> bool {
    section.heading.is_some() && section.blocks.len() == 1
}

#[derive(Clone, Debug)]
struct Piece {
    start_byte: usize,
    end_byte: usize,
}

fn section_pieces(section: &Section) -> Vec<Piece> {
    let mut pieces = section
        .blocks
        .iter()
        .map(|block| Piece {
            start_byte: block.start_byte,
            end_byte: block.end_byte,
        })
        .collect::<Vec<_>>();
    if section.heading.is_some() && pieces.len() > 1 {
        let heading = pieces.remove(0);
        let first_body = pieces.remove(0);
        pieces.insert(
            0,
            Piece {
                start_byte: heading.start_byte,
                end_byte: first_body.end_byte,
            },
        );
    }
    pieces
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WindowFit {
    tokens: usize,
    fits: bool,
}

fn next_char_boundary(text: &str, mut index: usize) -> usize {
    index = index.min(text.len());
    while index < text.len() && !text.is_char_boundary(index) {
        index += 1;
    }
    index
}

fn whitespace_cut(text: &str, start: usize) -> usize {
    for (offset, character) in text[start..].char_indices() {
        if character.is_whitespace() {
            return start + offset + character.len_utf8();
        }
    }
    text.len()
}

/// Tokenize only the prefix needed to know whether a window fits.
///
/// BERT tokenization is word-local for this pinned tokenizer. The prefix is
/// cut after whitespace, so every token returned is identical to the
/// corresponding token in the full text. The result contains at least
/// `limit + 1` offsets when the full text is longer than the limit, or every
/// offset when the full text fits.
fn bounded_token_offsets(
    tokenizer: &Tokenizer,
    text: &str,
    limit: usize,
    profile: &mut ChunkingProfile,
) -> Result<Vec<(usize, usize)>> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let mut target = ((limit + 1).saturating_mul(8)).max(512);
    loop {
        let capped = target.min(text.len());
        let boundary = next_char_boundary(text, capped);
        let cut = if boundary >= text.len() {
            text.len()
        } else {
            whitespace_cut(text, boundary)
        };
        let encoding = encode(tokenizer, &text[..cut], false, profile)?;
        let offsets = encoding.get_offsets();
        if offsets.len() > limit {
            let mut offsets = offsets.to_vec();
            offsets.truncate(limit + 1);
            return Ok(offsets);
        }
        if cut >= text.len() {
            return Ok(offsets.to_vec());
        }
        target = target.saturating_mul(2).max(cut.saturating_add(1));
    }
}

fn section_offsets_if_any(
    tokenizer: &Tokenizer,
    text: &str,
    profile: &mut ChunkingProfile,
) -> Result<Option<Vec<(usize, usize)>>> {
    let encoding = encode(tokenizer, text, false, profile)?;
    let offsets = encoding.get_offsets();
    if offsets.is_empty() {
        Ok(None)
    } else {
        Ok(Some(offsets.to_vec()))
    }
}

/// Try to count a section window using the section tokenization.
///
/// The fast path is used only when both boundaries are adjacent to whitespace
/// or a document edge and align with token boundaries in the section. Those
/// conditions make the BERT word-boundary tokenization of the window agree
/// with the corresponding range of the section tokens. Anything else falls
/// back to the exact per-window encoder so the historical boundary behavior is
/// preserved.
fn fast_window_fit(
    text: &str,
    section: &Section,
    section_text: &str,
    offsets: &[(usize, usize)],
    start_byte: usize,
    end_byte: usize,
    budget: usize,
) -> Option<WindowFit> {
    if start_byte >= end_byte
        || start_byte < section.start_byte
        || end_byte > section.end_byte
        || !text.is_char_boundary(start_byte)
        || !text.is_char_boundary(end_byte)
    {
        return None;
    }
    if start_byte > 0 && !text[..start_byte].chars().next_back()?.is_whitespace() {
        return None;
    }
    if end_byte < text.len() && !text[end_byte..].chars().next()?.is_whitespace() {
        return None;
    }
    let start = start_byte - section.start_byte;
    let end = end_byte - section.start_byte;
    if end > section_text.len() {
        return None;
    }
    let first = offsets.partition_point(|(token_start, _)| *token_start < start);
    if first >= offsets.len() || offsets[first].0 != start {
        return None;
    }
    let last = offsets.partition_point(|(token_start, _)| *token_start < end);
    if last == 0 || offsets[last - 1].1 > end {
        return None;
    }
    if first > last {
        return None;
    }
    let tokens = last - first;
    Some(WindowFit {
        tokens,
        fits: tokens <= budget,
    })
}

#[allow(clippy::too_many_arguments)]
fn window_fit(
    text: &str,
    tokenizer: &Tokenizer,
    section: &Section,
    section_text: &str,
    offsets: Option<&[(usize, usize)]>,
    start_byte: usize,
    end_byte: usize,
    budget: usize,
    profile: &mut ChunkingProfile,
) -> Result<WindowFit> {
    if let Some(offsets) = offsets {
        if let Some(fit) = fast_window_fit(
            text,
            section,
            section_text,
            offsets,
            start_byte,
            end_byte,
            budget,
        ) {
            return Ok(fit);
        }
    }
    let offsets = bounded_token_offsets(tokenizer, &text[start_byte..end_byte], budget, profile)?;
    let tokens = offsets.len();
    Ok(WindowFit {
        tokens,
        fits: tokens <= budget,
    })
}

fn pack_section(
    text: &str,
    tokenizer: &Tokenizer,
    section: &Section,
    first_budget: usize,
    later_budget: usize,
    profile: &mut ChunkingProfile,
) -> Result<Vec<FixedChunkSpan>> {
    let pieces = section_pieces(section);
    if profile.active {
        profile.pieces += pieces.len();
    }
    if pieces.is_empty() {
        return Ok(Vec::new());
    }
    let section_text = &text[section.start_byte..section.end_byte];
    let offsets = section_offsets_if_any(tokenizer, section_text, profile)?;
    let mut queue = VecDeque::from(pieces);
    let mut result = Vec::new();
    let mut current: Option<(usize, usize, usize, usize)> = None;
    while let Some(mut piece) = queue.pop_front() {
        if piece.start_byte >= piece.end_byte {
            continue;
        }
        if let Some((start_byte, end_byte, budget, token_count)) = current {
            let fit = window_fit(
                text,
                tokenizer,
                section,
                section_text,
                offsets.as_deref(),
                start_byte,
                piece.end_byte,
                budget,
                profile,
            )?;
            if fit.fits {
                current = Some((start_byte, piece.end_byte, budget, fit.tokens));
                continue;
            }
            result.push(FixedChunkSpan {
                start_byte,
                end_byte,
                token_count,
            });
            current = None;
            queue.push_front(piece);
            continue;
        }
        let budget = if result.is_empty() {
            first_budget
        } else {
            later_budget
        };
        let fit = window_fit(
            text,
            tokenizer,
            section,
            section_text,
            offsets.as_deref(),
            piece.start_byte,
            piece.end_byte,
            budget,
            profile,
        )?;
        if fit.fits {
            current = Some((piece.start_byte, piece.end_byte, budget, fit.tokens));
            continue;
        }
        let piece_text = &text[piece.start_byte..piece.end_byte];
        let first = first_fixed_span_prepared(piece_text, tokenizer, budget, profile)?;
        let prefix_end = piece.start_byte + first.end_byte;
        if prefix_end <= piece.start_byte {
            return Err(invalid("could not split an oversized section"));
        }
        result.push(FixedChunkSpan {
            start_byte: piece.start_byte,
            end_byte: prefix_end,
            token_count: first.token_count,
        });
        if prefix_end < piece.end_byte {
            piece.start_byte = prefix_end;
            queue.push_front(piece);
        }
    }
    if let Some((start_byte, end_byte, _, token_count)) = current {
        result.push(FixedChunkSpan {
            start_byte,
            end_byte,
            token_count,
        });
    }
    Ok(result)
}

fn boundary_kind(before: &str) -> u8 {
    let trimmed = before.trim_end();
    if trimmed.len() < before.len() {
        let whitespace = &before[trimmed.len()..];
        if whitespace.matches('\n').count() >= 2 {
            return 0;
        }
    }
    if trimmed.ends_with(['.', '!', '?']) {
        return 1;
    }
    if trimmed.ends_with([':', ';']) {
        return 2;
    }
    3
}

/// Redistribute tokens between the last two spans of a section.
///
/// The source text is preserved exactly: only the boundary between the final
/// two spans moves. Both resulting spans must remain at or above the configured
/// minimum tail threshold and at or below the chunk and model limits. A
/// paragraph or sentence boundary is preferred when one is available close to
/// the balanced target.
fn balance_tail_spans(
    text: &str,
    tokenizer: &Tokenizer,
    section: &Section,
    spans: Vec<FixedChunkSpan>,
    config: &TailBalancingConfig,
    max_tokens: usize,
    profile: &mut ChunkingProfile,
) -> Result<(Vec<FixedChunkSpan>, bool)> {
    if !config.enabled || spans.len() < 2 {
        return Ok((spans, false));
    }
    let last = spans[spans.len() - 1].clone();
    if last.token_count >= config.minimum_tail_tokens {
        return Ok((spans, false));
    }
    let previous = spans[spans.len() - 2].clone();
    if previous.end_byte > last.start_byte || previous.start_byte >= last.start_byte {
        return Ok((spans, false));
    }
    let pair_total = previous.token_count + last.token_count;
    if pair_total < config.minimum_tail_tokens.saturating_mul(2) {
        return Ok((spans, false));
    }
    let section_text = &text[section.start_byte..section.end_byte];
    let offsets = encode_offsets(tokenizer, section_text, profile)?;
    if offsets.is_empty() {
        return Ok((spans, false));
    }
    let previous_start = previous.start_byte - section.start_byte;
    let last_start = last.start_byte - section.start_byte;
    let last_end = last.end_byte - section.start_byte;
    let end_index = offsets.partition_point(|(start, _)| *start < last_end);
    if end_index == 0 {
        return Ok((spans, false));
    }
    let previous_first = first_token_index_at_or_after(&offsets, previous_start);
    let last_first = first_token_index_at_or_after(&offsets, last_start);
    if previous_first >= last_first || last_first >= end_index {
        return Ok((spans, false));
    }
    let target_tail = pair_total.div_ceil(2);
    let target_index = end_index.saturating_sub(target_tail);
    let lower = previous_first.saturating_add(1);
    let upper = last_first.saturating_sub(1);
    if lower > upper {
        return Ok((spans, false));
    }
    let center = target_index.clamp(lower, upper);
    let window = 8usize;
    let candidate_start = center.saturating_sub(window).max(lower);
    let candidate_end = center.saturating_add(window).min(upper);
    let mut candidates = Vec::new();
    for (index, offset) in offsets
        .iter()
        .enumerate()
        .skip(candidate_start)
        .take(candidate_end - candidate_start + 1)
    {
        let approximate_tail = end_index.saturating_sub(index);
        let approximate_previous = index.saturating_sub(previous_first);
        if approximate_tail < config.minimum_tail_tokens
            || approximate_tail > max_tokens
            || approximate_previous < config.minimum_tail_tokens
            || approximate_previous > max_tokens
            || approximate_tail <= last.token_count
        {
            continue;
        }
        let boundary = offset.0;
        let kind = boundary_kind(&section_text[..boundary]);
        candidates.push((index, kind, index.abs_diff(target_index)));
    }
    candidates.sort_by_key(|(_, kind, distance)| (*kind, *distance));
    for (index, kind, _) in candidates {
        let boundary = offsets[index].0;
        if boundary <= previous_start || boundary >= last_start {
            continue;
        }
        let boundary_byte = section.start_byte + boundary;
        let previous_text = &text[previous.start_byte..boundary_byte];
        let last_text = &text[boundary_byte..last.end_byte];
        let (previous_tokens, previous_with_special) =
            token_counts(tokenizer, previous_text, profile)?;
        let (last_tokens, last_with_special) = token_counts(tokenizer, last_text, profile)?;
        if previous_with_special > MODEL_MAX_TOKENS
            || last_with_special > MODEL_MAX_TOKENS
            || previous_tokens > max_tokens
            || last_tokens > max_tokens
            || previous_tokens < config.minimum_tail_tokens
            || last_tokens < config.minimum_tail_tokens
            || last_tokens <= last.token_count
        {
            continue;
        }
        let mut balanced = spans;
        let last_index = balanced.len() - 1;
        balanced[last_index - 1].end_byte = boundary_byte;
        balanced[last_index - 1].token_count = previous_tokens;
        balanced[last_index].start_byte = boundary_byte;
        balanced[last_index].token_count = last_tokens;
        if profile.active {
            profile.tail_balanced_sections += 1;
            profile.tail_tokens_moved += last_tokens.saturating_sub(last.token_count);
            match kind {
                0 => profile.tail_paragraph_boundaries += 1,
                1 => profile.tail_sentence_boundaries += 1,
                _ => {}
            }
        }
        return Ok((balanced, true));
    }
    if profile.active {
        profile.tail_fallbacks += 1;
    }
    Ok((spans, false))
}

fn first_token_index_at_or_after(offsets: &[(usize, usize)], relative_start: usize) -> usize {
    offsets.partition_point(|(start, _)| *start < relative_start)
}

fn apply_overlap_within_section(
    text: &str,
    tokenizer: &Tokenizer,
    section: &Section,
    overlap: usize,
    max_tokens: usize,
    spans: Vec<FixedChunkSpan>,
    profile: &mut ChunkingProfile,
) -> Result<Vec<FixedChunkSpan>> {
    if overlap == 0 || spans.len() <= 1 {
        return Ok(spans);
    }
    let section_text = &text[section.start_byte..section.end_byte];
    let offsets = encode_offsets(tokenizer, section_text, profile)?;
    let mut result = Vec::with_capacity(spans.len());
    for (index, span) in spans.into_iter().enumerate() {
        if index == 0 {
            result.push(span);
            continue;
        }
        let relative_start = span.start_byte - section.start_byte;
        let current_token = first_token_index_at_or_after(&offsets, relative_start);
        if current_token >= offsets.len() || current_token == 0 {
            result.push(span);
            continue;
        }
        let desired_token = current_token.saturating_sub(overlap);
        let mut chosen = None;
        for token in desired_token..=current_token {
            if token >= offsets.len() {
                break;
            }
            let new_start = section.start_byte + offsets[token].0;
            if new_start > span.start_byte {
                break;
            }
            if fits(
                tokenizer,
                &text[new_start..span.end_byte],
                max_tokens,
                profile,
            )? {
                let (token_count, _) =
                    token_counts(tokenizer, &text[new_start..span.end_byte], profile)?;
                chosen = Some(FixedChunkSpan {
                    start_byte: new_start,
                    end_byte: span.end_byte,
                    token_count,
                });
                break;
            }
        }
        result.push(chosen.unwrap_or(span));
    }
    Ok(result)
}

fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (index, byte) in text.bytes().enumerate() {
        if byte == b'\n' {
            starts.push(index + 1);
        }
    }
    starts
}

fn line_number(starts: &[usize], byte: usize, text_len: usize) -> usize {
    let limit = if text_len == 0 { 0 } else { text_len - 1 };
    let byte = byte.min(limit);
    starts.partition_point(|start| *start <= byte)
}

fn line_range(starts: &[usize], text_len: usize, start: usize, end: usize) -> (usize, usize) {
    let first = line_number(starts, start, text_len);
    let last = if end > start {
        line_number(starts, end - 1, text_len)
    } else {
        first
    };
    (first, last)
}

fn fixed_chunks(
    text: &str,
    tokenizer: &Tokenizer,
    is_markdown: bool,
    config: DirectoryChunkConfig,
    profile: &mut ChunkingProfile,
) -> Result<Vec<Chunk>> {
    let span_start = profile.active.then(Instant::now);
    let spans =
        fixed_token_spans_prepared(text, tokenizer, config.max_tokens, config.overlap, profile)?;
    if let Some(start) = span_start {
        profile.span_generation_ms += start.elapsed().as_secs_f64() * 1000.0;
    }
    let line_start = profile.active.then(Instant::now);
    let starts = line_starts(text);
    if let Some(start) = line_start {
        profile.line_starts_ms += start.elapsed().as_secs_f64() * 1000.0;
    }
    let parse_start = profile.active.then(Instant::now);
    let structure = if is_markdown {
        parse_markdown(text)
    } else {
        ParsedDocument::default()
    };
    if let Some(start) = parse_start {
        profile.parse_ms += start.elapsed().as_secs_f64() * 1000.0;
    }
    let mut chunks = Vec::with_capacity(spans.len());
    for span in spans {
        let assembly_start = profile.active.then(Instant::now);
        let (section_heading, heading_path) = if is_markdown {
            if profile.active {
                profile.heading_path_clones += 1;
            }
            section_at(&structure.sections, span.start_byte)
        } else {
            (None, Vec::new())
        };
        let (line_start, line_end) =
            line_range(&starts, text.len(), span.start_byte, span.end_byte);
        chunks.push(Chunk {
            text: text[span.start_byte..span.end_byte].to_owned(),
            start_byte: span.start_byte,
            end_byte: span.end_byte,
            token_count: span.token_count,
            section_heading,
            heading_path,
            line_start,
            line_end,
            strategy: ChunkingStrategy::Fixed,
            tail_balanced: false,
        });
        if let Some(start) = assembly_start {
            profile.assembly_ms += start.elapsed().as_secs_f64() * 1000.0;
        }
    }
    if profile.active {
        profile.chunks = chunks.len();
    }
    Ok(chunks)
}

fn section_at(sections: &[Section], start_byte: usize) -> (Option<String>, Vec<String>) {
    let index = sections.partition_point(|section| section.start_byte <= start_byte);
    if index == 0 {
        return (None, Vec::new());
    }
    section_heading_and_path(&sections[index - 1])
}

fn heading_chunks(
    text: &str,
    tokenizer: &Tokenizer,
    is_markdown: bool,
    config: DirectoryChunkConfig,
    tail_balancing: &TailBalancingConfig,
    profile: &mut ChunkingProfile,
) -> Result<Vec<Chunk>> {
    let parse_start = profile.active.then(Instant::now);
    let structure = if is_markdown {
        parse_markdown(text)
    } else {
        parse_plain_text(text)
    };
    if let Some(start) = parse_start {
        profile.parse_ms += start.elapsed().as_secs_f64() * 1000.0;
    }
    let line_start = profile.active.then(Instant::now);
    let starts = line_starts(text);
    if let Some(start) = line_start {
        profile.line_starts_ms += start.elapsed().as_secs_f64() * 1000.0;
    }
    let mut chunks = Vec::new();
    for section in &structure.sections {
        if section_is_empty(section) {
            continue;
        }
        if text[section.start_byte..section.end_byte].trim().is_empty() {
            continue;
        }
        if profile.active {
            profile.sections += 1;
        }
        let later_budget = config.max_tokens - config.overlap;
        let pack_start = profile.active.then(Instant::now);
        let spans = pack_section(
            text,
            tokenizer,
            section,
            config.max_tokens,
            later_budget,
            profile,
        )?;
        if let Some(start) = pack_start {
            profile.pack_ms += start.elapsed().as_secs_f64() * 1000.0;
        }
        let tail_start = profile.active.then(Instant::now);
        let (spans, tail_balanced) = balance_tail_spans(
            text,
            tokenizer,
            section,
            spans,
            tail_balancing,
            config.max_tokens,
            profile,
        )?;
        if let Some(start) = tail_start {
            profile.tail_balance_ms += start.elapsed().as_secs_f64() * 1000.0;
        }
        let span_count = spans.len();
        let overlap_start = profile.active.then(Instant::now);
        let spans = apply_overlap_within_section(
            text,
            tokenizer,
            section,
            config.overlap,
            config.max_tokens,
            spans,
            profile,
        )?;
        if let Some(start) = overlap_start {
            profile.overlap_ms += start.elapsed().as_secs_f64() * 1000.0;
        }
        for (index, span) in spans.into_iter().enumerate() {
            let assembly_start = profile.active.then(Instant::now);
            let (line_start, line_end) =
                line_range(&starts, text.len(), span.start_byte, span.end_byte);
            let (section_heading, heading_path) = section_heading_and_path(section);
            if profile.active {
                profile.heading_path_clones += 1;
            }
            chunks.push(Chunk {
                text: text[span.start_byte..span.end_byte].to_owned(),
                start_byte: span.start_byte,
                end_byte: span.end_byte,
                token_count: span.token_count,
                section_heading,
                heading_path,
                line_start,
                line_end,
                strategy: ChunkingStrategy::Heading,
                tail_balanced: tail_balanced && index + 2 >= span_count,
            });
            if let Some(start) = assembly_start {
                profile.assembly_ms += start.elapsed().as_secs_f64() * 1000.0;
            }
        }
    }
    if profile.active {
        profile.chunks = chunks.len();
    }
    Ok(chunks)
}

pub fn chunk_document(
    text: &str,
    tokenizer: &Tokenizer,
    is_markdown: bool,
    config: DirectoryChunkConfig,
) -> Result<Vec<Chunk>> {
    chunk_document_impl(
        text,
        tokenizer,
        is_markdown,
        DirectoryPassageConfig {
            chunking: config,
            ..DirectoryPassageConfig::default()
        },
        &mut ChunkingProfile::default(),
    )
}

/// Chunk a document and return diagnostic timings and tokenization counters.
///
/// The chunking algorithm is identical to `chunk_document`; only diagnostics
/// are enabled.
pub fn chunk_document_profiled(
    text: &str,
    tokenizer: &Tokenizer,
    is_markdown: bool,
    config: DirectoryChunkConfig,
) -> Result<(Vec<Chunk>, ChunkingProfile)> {
    let mut profile = ChunkingProfile::enabled();
    let start = Instant::now();
    let chunks = chunk_document_impl(
        text,
        tokenizer,
        is_markdown,
        DirectoryPassageConfig {
            chunking: config,
            ..DirectoryPassageConfig::default()
        },
        &mut profile,
    )?;
    profile.total_ms = start.elapsed().as_secs_f64() * 1000.0;
    Ok((chunks, profile))
}

/// Chunk with optional tail balancing. Context enrichment is applied later,
/// when the document title and passage metadata are available.
pub fn chunk_document_with_passage_config(
    text: &str,
    tokenizer: &Tokenizer,
    is_markdown: bool,
    config: DirectoryPassageConfig,
) -> Result<Vec<Chunk>> {
    chunk_document_impl(
        text,
        tokenizer,
        is_markdown,
        config,
        &mut ChunkingProfile::default(),
    )
}

/// Profiled variant of `chunk_document_with_passage_config`.
pub fn chunk_document_profiled_with_passage_config(
    text: &str,
    tokenizer: &Tokenizer,
    is_markdown: bool,
    config: DirectoryPassageConfig,
) -> Result<(Vec<Chunk>, ChunkingProfile)> {
    let mut profile = ChunkingProfile::enabled();
    let start = Instant::now();
    let chunks = chunk_document_impl(text, tokenizer, is_markdown, config, &mut profile)?;
    profile.total_ms = start.elapsed().as_secs_f64() * 1000.0;
    Ok((chunks, profile))
}

fn chunk_document_impl(
    text: &str,
    tokenizer: &Tokenizer,
    is_markdown: bool,
    config: DirectoryPassageConfig,
    profile: &mut ChunkingProfile,
) -> Result<Vec<Chunk>> {
    config.validate()?;
    if text.trim().is_empty() {
        return Err(invalid("empty document text"));
    }
    let tokenizer = prepared_tokenizer(tokenizer)?;
    match config.chunking.strategy {
        ChunkingStrategy::Fixed => {
            fixed_chunks(text, &tokenizer, is_markdown, config.chunking, profile)
        }
        ChunkingStrategy::Heading => heading_chunks(
            text,
            &tokenizer,
            is_markdown,
            config.chunking,
            &config.tail_balancing,
            profile,
        ),
    }
}

/// All heading paths in a Markdown document, including heading-only sections.
/// This is used to validate section-level evaluation labels.
pub fn markdown_heading_paths(text: &str) -> Vec<Vec<String>> {
    parse_markdown(text)
        .sections
        .into_iter()
        .filter(|section| section.heading.is_some())
        .map(|section| section.heading_path)
        .collect()
}
