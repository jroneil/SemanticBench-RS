# Contextual Passage Enrichment and Tail Balancing

> **Phase 14 extension.** [Phase 14 — Incremental Document Indexing](14-incremental-document-indexing.md) builds on this schema-2 persistence and enrichment architecture. It adds schema-3 document catalogs, document-level change planning, safe reuse of unchanged compatible passages and embeddings, complete BM25 reconstruction and incremental lifecycle observability. This Phase 13 guide and its measurements remain preserved.

**Phase 13 — controlled experiments in deterministic heading context and
passage-boundary balancing.**

Status: implemented. The starting revision was `e1a8fc6`, the Phase 13
implementation commit is `0fa8a58`, and the sanitized private evidence and
documentation update were committed at `9b014aa`. The final clean public
benchmark artifact records `tested_git_revision: 9b014aa` and
`git_worktree_dirty: false` in
[`benchmarks/chapter-13-contextual-enrichment.json`](../benchmarks/chapter-13-contextual-enrichment.json).
The synthetic demonstration still uses the original fixed 128/16 configuration
with no tail balancing and no context enrichment.

A standalone research analysis of this phase is
[Paper 04: Beyond Token Boundaries](whitepapers/04-contextual-passage-enrichment.md)
(Phase 13A). It verifies the reported measurements, explains the semantic,
lexical and hybrid trade-offs and documents the negative real-world findings.

## 1. Learning objectives

After this chapter you should be able to:

1. Explain why a heading-aware chunker can leave a very short final passage and
   why that passage can have a high similarity score without containing enough
   procedural context.
2. Describe a deterministic tail-balancing algorithm that moves source tokens
   between the last two passages of one section without merging sections,
   truncating source text or inventing content.
3. Build separate semantic and BM25 retrieval inputs from the same passage and
   the same source heading metadata, while retaining the original passage as a
   distinct field.
4. Enforce the model's 254-content/256-total token budget with the real
   tokenizer and a deterministic drop order for context.
5. Explain how exact-identifier evidence differs from identifier text inherited
   through heading context.
6. Extend an index-compatibility identity so a cache produced under different
   tail or context settings is rejected.
7. Design and interpret controlled retrieval experiments with document and
   passage recall, MRR, procedural completeness, duplicate-document counts,
   identifier audits, context audits and measured costs.
8. Reproduce the Phase 13 public benchmark and the optional private acceptance
   without changing the baseline default.

## 2. Prerequisites

Read the Phase 11 and Phase 12 guides, or be comfortable with:

- local Candle inference and the pinned `all-MiniLM-L6-v2` model revision;
- directory loading, heading-aware chunking and persistent cache generations;
- document and passage recall, MRR and exact-identifier hybrid retrieval;
- the difference between an in-memory passage representation and the source
  document text.

The code examples assume a repository root, a cached model and the offline
environment:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
```

## 3. Research questions

The experiment asks, without assuming a favorable answer:

1. Do very short trailing passages reduce retrieval usefulness?
2. Can balanced passage boundaries improve procedural completeness?
3. Does parent-heading context improve semantic retrieval?
4. Does heading context improve or distort BM25 retrieval?
5. Does contextual enrichment improve hybrid retrieval?
6. Can contextual enrichment introduce misleading identifier matches?
7. Does combining tail balancing and contextual enrichment perform better than
   either technique alone?
8. What computational and storage costs are introduced?

The answers in this chapter are measurements from two public collections and
one optional private acceptance, not general claims about retrieval.

## 4. Why short tails and missing heading context matter

A token chunker cuts long source material into fixed-size windows. A final
window can contain only the last sentence, a warning, a short UI action or an
isolated identifier. A chunker also usually keeps a section's heading line in
the passage text but does not repeat every ancestor heading. Both choices can
change what a retrieval input "contains":

- The short final passage is an exact piece of source evidence, but it may not
  include the prerequisite, warning or sequence that makes it useful.
- The passage knows its nested heading path through metadata, but that path is
  not part of the passage text unless a later step adds it.
- A heading identifier can be inherited by every descendant of a heading-only
  parent even though no emitted passage body contains it.

The Phase 11 public baseline and the supplemental collection make these cases
visible. The historical Phase 11 heading 128/0 public baseline has 69 passages,
a minimum of 23 tokens and five passages shorter than 32 tokens. The Phase 13
supplemental baseline has 68 passages, a minimum of 6 tokens, one passage
shorter than 8 tokens, eight shorter than 16 and sixteen shorter than 32. The
shortest supplemental tail is the six-token final instruction `Verify the login
page.` in the Real restore section. A short passage is not automatically bad:
the same collections contain naturally short emergency-stop, quarantine and
emergency-access sections that are valid standalone answers.

A heading hierarchy also creates a trade-off. Adding a parent heading to a
passage can resolve identical bodies under different headings; it can also add
the same title, device name or process term to many passages. That is the reason
semantic and BM25 enrichment are configured independently.

## 5. The Phase 13 evaluation collection

The new collection is separate from `datasets/chunking/`; its documents and
labels are preserved under `datasets/contextual-enrichment/`.

- **Documents:** eight fictional Markdown files, 3,640 words.
- **Queries:** 33 authored queries in `queries.json`.
- **Label hash:** `0f7065a1bac0f3b2eae0b7ab976837f064bc26bba4ba00f8deb091427fc57e70`.
- **Categories:** `context_disambiguation`, `section_context`, `tail_procedure`,
  `naturally_short`, `heading_identifier`, `exact_identifier`,
  `mixed_identifier`, `nonexistent_identifier`, `repeated_terms`, `conceptual`,
  `difficult_negative` and `unrelated`.
- **Procedural annotations:** 15 queries have independently defined inclusive
  source line spans.

The collection deliberately contains:

| Feature | Example |
|---|---|
| Ambiguous instructions under different headings | `Reset the breaker after the guard is replaced.` under Before maintenance, After maintenance, Electrical lockout and Hydraulic lockout |
| Similar procedures for different equipment | Press A/B changeover, Valve A/B isolation and Pump A/B gasket inspection |
| Long procedures with short trailing passages | Real restore ends with a six-token login instruction; Pump A Installation ends with a 19-token completion record; the inspection hold register ends with a 30-token instruction |
| Naturally short but useful sections | Pump emergency stop, Press A emergency stop, Quarantine, Emergency access and Valve isolation checklist |
| Repeated terminology | `inspection`, `lockout`, `restore`, `pump`, `valve` and `press` across different sections |
| Nested heading hierarchies | Pump A seal replacement > Installation; Press A changeover > Changeover steps; Valve A isolation > Isolation procedure |
| Identifiers only in headings | `VLV-310` in the heading-only parent `Valve A isolation — VLV-310`; `IHR-730`, `LKT-810`, `HLD-460`, `CLR-620` and `PMP-410` in body-bearing headings |
| Identifiers only in body text | `AUTH-402`, `RCV-204`, `PMP-101` and `CAPA-701` |
| Identical body text under different headings | Press A/B changeover, Valve A/B isolation, Pump A/B gasket inspection and Before/After maintenance |
| Procedures whose meaning depends on the heading | the hydraulic/electrical and before/after maintenance instructions |
| Difficult negatives | `ZX-900`, a boiler-gasket query, a boiling-point query and an emergency-kit shelf-life query |

### 5.1 Labels and limitations

Labels were written before candidate rankings were examined. Document-level
relevance uses path-derived document IDs; passage-level relevance uses exact
heading paths, not historical passage IDs. Those choices keep relevance stable
when tail balancing changes where a boundary falls within a section.

The identifier expectation has four values:

- `present`: source-passage evidence exists and exact hybrid retrieval should
  find it;
- `absent`: the identifier is not in the collection;
- `heading_only`: the identifier occurs only in heading metadata that is not
  part of an emitted source passage. Source-grounded detection should report it
  absent, while context may carry it into retrieval inputs;
- `none`: the query is not an identifier query.

The collection is small, fictional and authored during this task. It was not
independently cross-annotated. Procedural completeness is an authored
source-span check, not a generative-model judgment and not an independently
validated ground truth. The A/B pairs, tail cases and repeated headings make
specific behaviors visible, but they do not estimate general retrieval quality.

## 6. The controlled configurations

All primary configurations start from the Phase 11 directory default:
heading-aware chunking, 128 content tokens and zero overlap. The model, source
documents, queries, algorithms, BM25 parameters and hybrid RRF configuration
are unchanged.

| Config | Tail balancing | Semantic context | BM25 context |
|---|---|---|---|
| A: Baseline | no | none | none |
| B: Tail only | yes, minimum 32 | none | none |
| C: Semantic context | no | heading hierarchy, budget 48 | none |
| D: BM25 context | no | none | heading hierarchy, budget 48 |
| E: Both contexts | no | heading hierarchy, budget 48 | heading hierarchy, budget 48 |
| F: Combined candidate | yes, minimum 32 | heading hierarchy, budget 48 | heading hierarchy, budget 48 |

The secondary comparison, kept separate and run on the supplemental collection,
uses `current-heading`, `heading-hierarchy` and
`title-and-heading-hierarchy` for both channels with tail balancing disabled.
For these Markdown files every document has an H1 title matching the first
heading, so the full hierarchy already includes the title; the title-plus
hierarchy result is therefore expected to be close to the full-hierarchy
result. The artifact records the actual measurements.

## 7. Implementation

### 7.0 Architecture at a glance

The optional transform sits between the existing chunker and the two retrieval
indexes. The original passage remains the first-class object; enrichment is a
separate input per channel.

```mermaid
flowchart LR
    A[Source Markdown / plain text] --> B[Directory loader<br/>source fingerprint]
    B --> C[Heading-aware chunker<br/>baseline 128/0]
    C --> D{Tail balancing enabled?}
    D -->|yes| E[Move boundary between<br/>the final two spans]
    D -->|no| F[Original spans]
    E --> G[Original passage text<br/>+ heading path + line range]
    F --> G
    G --> H{Semantic context?}
    H -->|yes| I[Semantic input = prefix + source]
    H -->|no| J[Semantic input falls back to source]
    G --> K{BM25 context?}
    K -->|yes| L[BM25 input = prefix + source]
    K -->|no| M[BM25 input falls back to source]
    I --> N[Candle MiniLM embeddings]
    J --> N
    L --> O[BM25 postings and lengths]
    M --> O
    N --> P[Hybrid RRF + exact identifier map<br/>source text / title / document ID only]
    O --> P
    P --> Q[Persistent generation<br/>schema 2]
    Q --> R[API /api/search and /api/info]
    R --> S[Frontend: original text<br/>and expandable retrieval context]
```

The compatibility object is the cache contract. A changed tail or context
setting must create a different SHA-256 index ID and therefore a different
cache entry.

```mermaid
flowchart TB
    S[Source fingerprint] --> K[IndexCompatibility]
    M[Model and tokenizer identity] --> K
    C[Chunking configuration<br/>and phase11-heading-aware-v1] --> K
    T[Tail enabled flag<br/>and minimum threshold] --> K
    X[Semantic and BM25<br/>context policies and budgets] --> K
    V[phase13 tail/context transform version<br/>schema 2 / semantic format 2] --> K
    B[BM25 parameters and tokenizer] --> K
    K --> H[SHA-256 index ID]
    H --> E[Cache entry generation]
    E --> D[Validate pointer, manifest, checksums,<br/>source, metadata, embeddings and BM25]
    D --> L[Load compatible index]
    D --> R[Reject / build a different entry]
```


### 7.1 Configuration

The base chunking type stays unchanged. A new `DirectoryPassageConfig` wraps it
with optional tail balancing and independent semantic/BM25 context settings:

```rust
pub struct DirectoryPassageConfig {
    pub chunking: DirectoryChunkConfig,
    pub tail_balancing: TailBalancingConfig,
    pub context_enrichment: ContextEnrichmentConfig,
}

pub struct TailBalancingConfig {
    pub enabled: bool,
    pub minimum_tail_tokens: usize,
}

pub struct ContextEnrichmentConfig {
    pub semantic: ChannelContextConfig,
    pub bm25: ChannelContextConfig,
}
```

The implementation keeps the Phase 11 `CHUNKING_ALGORITHM_VERSION`
(`phase11-heading-aware-v1`) and adds
`PASSAGE_TRANSFORM_VERSION` (`phase13-tail-balancing-context-v1`). The optional
transform is therefore not confused with the base chunk-boundary algorithm.

Environment settings are:

| Variable | Default | Meaning |
|---|---|---|
| `DOCUMENT_TAIL_BALANCING` | `false` | Enable tail balancing |
| `DOCUMENT_MINIMUM_TAIL_TOKENS` | `32` | Minimum tail threshold; must be between 1 and the chunk budget when enabled |
| `DOCUMENT_SEMANTIC_CONTEXT` | `none` | `none`, `current-heading`, `heading-hierarchy` or `title-and-heading-hierarchy` |
| `DOCUMENT_SEMANTIC_CONTEXT_TOKENS` | `48` | Semantic prefix budget |
| `DOCUMENT_BM25_CONTEXT` | `none` | Same policies, independently for BM25 |
| `DOCUMENT_BM25_CONTEXT_TOKENS` | `48` | BM25 prefix budget |

Tail balancing requires the heading-aware strategy. Invalid budgets, an
unknown policy, tail balancing with fixed chunking, or a threshold outside the
chunk budget fail startup rather than silently falling back.

### 7.2 Tail balancing

The algorithm works within one already-packed section and only on its final
two spans. It is deliberately small and deterministic:

1. Do nothing when the feature is disabled, the section has fewer than two
   spans, or the final span already meets the minimum threshold.
2. Do nothing when the final two spans together have fewer than twice the
   minimum threshold; the section is treated as naturally short rather than
   split into two more tiny passages.
3. Tokenize the section with the real untruncated tokenizer and find the last
   span's token start.
4. Target a balanced split of the pair. Search token boundaries near the
   balanced point, preferring paragraph then sentence boundaries.
5. Verify both resulting spans with the real tokenizer: both must remain at
   least the minimum, and both must fit the chunk content limit and the model's
   256-token total limit including specials.
6. Move only the boundary between those two spans. Source text, order, section
   membership and line provenance are preserved. The previous span and the new
   tail together cover the original pair, including any inter-piece whitespace
   that the base chunker had left between spans.

The core verification is:

```rust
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
```

Both affected `Chunk` values are marked `tail_balanced`. The number of passages
does not change. The algorithm does not merge sections, does not compare
tokens across section boundaries, and does not run a second pass over an
adjusted pair.

The supplemental Real restore section is a complete example:

| Version | Passage lengths | Source lines | Effect |
|---|---|---|---|
| Baseline | 128 and 6 | 20–30 and 32 | The final passage is only `Verify the login page.` |
| Tail-balanced | 67 and 67 | 20–26 and 26–32 | The final passage contains the closing completion record and the login verification |

The same minimum threshold also rebalances a 112/19 Pump A Installation pair
into 69/62 and a 119/30 inspection-hold-register pair into 70/79. The naturally
short Pump emergency stop section in the public supplemental collection remains
a single, unmodified passage. The implementation tests also include a one-line
`Call the shift lead.` fixture that remains single; that fixture is not part of
the supplemental dataset.

### 7.3 Deterministic context

`context.rs` derives a prefix from source metadata only:

- policy `current-heading`: the current section heading;
- policy `heading-hierarchy`: the complete H1/H2/H3 path;
- policy `title-and-heading-hierarchy`: the document title plus the full path,
  de-duplicated when the title is already the first heading.

The prefix format is:

```text
Segment One > Segment Two > Current Heading

```

and the enriched input is exactly `prefix + original source passage`. The
original source passage remains `Passage.text`. The full enriched strings are
stored separately in `PassageMetadata.semantic_input` and
`PassageMetadata.bm25_input`; the prefix and diagnostics are in
`PassageMetadata.context`.

A sample BM25 input for the supplemental Receipt reversal section is:

```text
Larkspur Receiving Operations > Receipt reversal

Open the receipt in the receiving screen and select **Reverse**. Enter the
reason and the original purchase order. Check that the reversal restores stock
and creates a credit note. Review the receipt lines before confirming. ...
```

The source text is not edited to add this line. The original passage still
appears as the original text in the API and the frontend; the enriched input is
shown only in the expandable retrieval-input view.

### 7.4 The token-budget policy

The model window is 256 tokens including two special tokens. The existing
content allowance is 254. The policy is:

> Preserve the full source passage; cap the heading prefix; drop a separate
> document title first, then drop outermost heading levels; omit context if no
> level fits; semantic input must be <=254 content tokens and <=256 tokens
> including specials.

The candidate list starts with the most context and progressively drops the
separate title, then the outermost heading, and so on. The first candidate that
fits the prefix budget and, for semantic input, the complete model window is
used. If no candidate fits, the source passage is used unchanged and the
channel records `omitted=true`. If a smaller candidate was selected,
`truncated=true`. Prefix segmentation uses ` > ` and the prefix ends with two
newlines.

The complete semantic input is counted with the actual model tokenizer with
special tokens enabled; the source alone is checked as well. This is the check
that prevents silent truncation. The BM25 channel is not subject to the
embedding window, but it still uses the same prefix budget. The unit tests
cover a 253-token source that fits alone but forces omission once context is
added, a long hierarchy that drops levels, Unicode headings, repeated headings,
empty heading segments and deterministic repeated calls.

The public 128/0, 48-token-budget experiment produced no truncation or omission:
every configured semantic and BM25 prefix fit. That is a measured property of
the selected budget, not a guarantee for larger passages, tiny budgets or
deeper heading paths.

### 7.5 Separate semantic and BM25 inputs

`search.rs` applies the two context applications independently and records
both:

```rust
let semantic_application = apply_context(
    &context_tokenizer,
    &config.context_enrichment.semantic,
    ChannelKind::Semantic,
    &document.title,
    &chunk.heading_path,
    chunk.section_heading.as_deref(),
    &chunk.text,
)?;
let bm25_application = apply_context(
    &context_tokenizer,
    &config.context_enrichment.bm25,
    ChannelKind::Bm25,
    &document.title,
    &chunk.heading_path,
    chunk.section_heading.as_deref(),
    &chunk.text,
)?;
```

Semantic embedding uses `semantic_input` when present, otherwise the original
passage. BM25 tokenizes and indexes `bm25_input` when present, but its stored
`Passage.text` is reset to the original text after assembly:

```rust
for (bm25_passage, semantic_passage) in index.passages.iter_mut().zip(passages) {
    bm25_passage.text = semantic_passage.text.clone();
}
```

That preserves the original text in semantic results, BM25 results, the hybrid
passage catalog and persisted files, while BM25 postings and lengths reflect
the enriched input. The hybrid result uses the semantic passage metadata, so
the UI can show both representations.

### 7.6 Exact identifiers stay source-grounded

The hybrid identifier map still reads document ID, title and original passage
text. It never reads `semantic_input` or `bm25_input`. This distinction matters
for a heading-only identifier such as `VLV-310`: the heading-only parent has no
emitted passage, so the child source text does not contain the ID. Heading
context carries it into the semantic and BM25 retrieval inputs; exact hybrid
retrieval still reports `found=false`. The supplemental evaluation records
both facts separately.

### 7.7 Persistence and compatibility

The directory schema and semantic format are now 2. The compatibility identity
includes:

- base chunking and `phase11-heading-aware-v1`;
- tail-balancing enabled flag and minimum threshold;
- semantic and BM25 context policies and budgets;
- `phase13-tail-balancing-context-v1`;
- model, tokenizer, source fingerprint, BM25 parameters and bundle format.

The index ID is the SHA-256 of that compatibility object, so changing tail
balancing or either context setting produces a different cache entry. The
persisted semantic index contains the separate enriched inputs and context
diagnostics; validation checks that the prefix and input preserve the source
passage, that token budgets are consistent, that the BM25 term count matches
its input, that tail-balanced flags are only set when enabled, and that the
configuration agrees with the manifest. The fresh-build and cache-only paths
compare passage text, metadata, embeddings, BM25 lengths/postings, index
identity and query results. The previous generation remains active if a
replacement fails, and the Phase 12 lock, checksum, pointer and stale/corrupt
handling guarantees are unchanged.

### 7.8 API and frontend

`/api/info` now exposes `tail_balancing`, `context_enrichment`,
`context_budget_policy`, `context_statistics` and
`passage_transform_version`. Search results carry `PassageMetadata`, including
the original fields plus the enriched inputs, context diagnostics and
`tail_balanced`.

The frontend keeps the original source passage as the primary card text. Source
headings are labelled separately; a tail-balanced badge appears when relevant.
An expandable **Retrieval context** view shows the semantic and BM25 prefixes,
token counts and full enriched retrieval inputs. The UI does not present that
context as original document text. The synthetic demonstration still uses no
enrichment and shows the same original fixed 128/16 interface.

## 8. Experimental methodology

### 8.1 Public collections and baseline reproduction

The harness loads both public collections with their own dataset names:

- Phase 11: `datasets/chunking/`, 10 documents and 29 labeled queries.
- Phase 13: `datasets/contextual-enrichment/`, eight documents and 33 labeled
  queries.

Both use the same model and retrieval code. The Phase 11 source fingerprint is
`sha256:e1314ab68ca09041f93a236c0f4bdee802d2b87c09b59c7174a2ebaf3bd9d05c`;
the supplemental fingerprint is
`sha256:2c57ca8816fef0b8f72c8e6656d54039440136d10bdc7c230f3d034acb7ef026`.
The baseline reproduction runs heading 128/0 with no transforms on the Phase 11
collection. It compares the
compact scalar statistics, the complete overall/by-category metrics and the
individual query result lists against
[`benchmarks/chapter-11-chunking.json`](../benchmarks/chapter-11-chunking.json).

The historical artifact was produced before the Phase 12 SHA-256 fingerprint
representation. The current Phase 13 run matches every retrieval metric,
passage count, per-query ranking, score within a `1e-9` tolerance, identifier
outcome and all other compared fields except one:

```text
passage_statistics.semantic_index_json_bytes: 384640 != current 384687
```

The 47-byte difference is the already documented Phase 12 change from the old
`fnv1a64:` source-fingerprint string to the longer `sha256:` representation in
the serialized semantic index. It is not a chunking or retrieval difference.
The Phase 13 baseline also uses schema/version 2 for persistent storage; the
numeric semantic format value occupies the same one character in JSON. The
Phase 11 historical artifact is preserved unchanged. The machine-readable
`phase11_baseline_reproduction` object records this result rather than hiding
it.

### 8.2 Isolated persistent indexes

Each configuration and collection is built into its own temporary cache root.
The harness calls `initialize_directory_configured_with_progress` with
`DIRECTORY_INDEX_MODE=auto`, then calls the same function with `cache-only`.
The built and loaded paths must agree on index ID, passage text, metadata,
embedding bits, BM25 lengths/postings and every query result. The index is not
shared between configurations, and no private collection is required.

The comparison is a real persistent build and reload, not a serialization-only
unit test. The artifact records both lifecycles, both timing objects, the
persisted footprint, the query parity and the cache parity.

### 8.3 Metrics

For semantic, BM25 and hybrid retrieval the harness computes, with the same
definitions as Phase 11:

- document Recall@1, Recall@3 and Recall@5;
- passage Recall@1, Recall@3 and Recall@5;
- MRR@10 at document and passage level;
- duplicate-document counts in the top five;
- unique relevant documents returned in the top five;
- exact-identifier accuracy, false positives and false negatives;
- identifier-bearing results outside the labeled source sections;
- per-query and aggregate timings.

A retrieved passage is relevant at passage level when its document ID matches
and its exact heading path matches a labeled section. That definition remains
stable when tail balancing moves a boundary inside the section. No historical
passage ID is used as a relevance label.

The identifier summary distinguishes `present`, `absent`, `heading_only` and
`none`. A `heading_only` query is a source-grounded negative: exact hybrid
detection should report it absent even when heading context carries it into the
semantic and BM25 inputs.

### 8.4 Procedural completeness

The supplemental annotations define one or more inclusive source line spans.
A retrieved passage is procedurally complete when its document ID matches and
its source line range contains **every** required span. The harness reports
top-1 and top-5 completion rates and a separate procedural reciprocal-rank
measure over the annotated queries. This is deliberately separate from
Recall@K and MRR. It is an authored source-span check, not a generative-model
judgment.

### 8.5 Context identifier audit

For every query with identifiers, the harness inspects identifier-bearing
top-10 results for each retrieval channel. It separates:

- source evidence from document ID, title and original passage text;
- retrieval-input evidence from the semantic input (for semantic), BM25 input
  (for BM25) or either input (for hybrid);
- context-only results where the identifier is in the retrieval input but not
  in source evidence;
- results outside the query's labeled relevant sections.

The hybrid exact map remains source-only, so a context-only identifier result
is observable in semantic or BM25 retrieval without becoming a false exact
hybrid match.

### 8.6 BM25 heading-term audit

For each experiment the harness reports:

- the top twelve heading terms by the number of passages whose heading path
  contains them;
- how many passages contain each term in original source text and in BM25 input;
- BM25 document frequency and total frequency;
- unique BM25 terms, average BM25 length and introduced term count;
- terms introduced only by context and their total posting frequency.

This makes repeated titles and heading terms visible. The bundled BM25 tokenizer
does not remove stopwords, so terms such as `and` and `a` appear in the audit;
they are not treated as semantic discoveries.

### 8.7 Timing and cost method

Each experiment is timed through the persistent stage timings and one
`/api/search`-equivalent direct query pass. The harness runs one warm-up query
per channel, then one timed pass for each query. `LATENCY_REPETITIONS` is 1.
It does not drop the operating-system page cache. Query timings therefore
describe a warm loaded index on the acceptance machine; they are not
cold-filesystem or production-load measurements. The artifact records the
machine, Rust version, model revision, source fingerprints, index IDs,
initialization modes, persisted footprints and direct latency samples.

### 8.8 Secondary comparison

The secondary runs use the same 128/0 base and both retrieval channels, with
tail balancing disabled. They compare:

- `current-heading` only;
- full `heading-hierarchy`;
- `document title + heading hierarchy`.

The secondary runs are stored separately from the primary A–F matrix. They are
not used to change the primary labels or the default configuration.

### 8.9 Reproducing the public experiment

A minimal context-only illustration is [`backend/examples/simple_contextual_enrichment.rs`](../backend/examples/simple_contextual_enrichment.rs). It prints the original passage, heading path, semantic input, BM25 input, token-budget diagnostics and source-grounded identifier evidence, and shows that a parent-heading identifier is visible in context but not in the exact source-only hybrid map. It loads the tokenizer but does not embed passages or queries.

From the repository root with the pinned model cached:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_contextual_enrichment -- \
  --output /tmp/chapter-13-contextual-enrichment.json
```

The optional public-safe private section can be added with
`--private-acceptance benchmarks/chapter-13-raw/private-acceptance.json`. The
public harness does not read a private collection; it only serializes a
sanitized evidence file when that flag is supplied.

## 9. Public results

### 9.1 Phase 11 collection

The following tables are the primary A–F results on the unchanged Phase 11
collection. The document and passage metrics use the 25 answerable document
queries and 25 answerable section queries; identifier accuracy is over the
hybrid identifier queries.

**Semantic**

| Config | Doc R@1 | Doc R@5 | Passage R@1 | Passage R@5 | Passage MRR |
|---|---:|---:|---:|---:|---:|
| A | 1.000 | 1.000 | 0.910 | 0.980 | 0.973 |
| B | 1.000 | 1.000 | 0.910 | 0.980 | 0.973 |
| C | 0.960 | 1.000 | 0.910 | 0.990 | 0.980 |
| D | 1.000 | 1.000 | 0.910 | 0.980 | 0.973 |
| E | 0.960 | 1.000 | 0.910 | 0.990 | 0.980 |
| F | 0.960 | 1.000 | 0.910 | 0.990 | 0.980 |

**BM25**

| Config | Doc R@1 | Doc R@5 | Passage R@1 | Passage R@5 | Passage MRR |
|---|---:|---:|---:|---:|---:|
| A | 0.960 | 1.000 | 0.820 | 0.970 | 0.903 |
| B | 0.920 | 1.000 | 0.820 | 0.970 | 0.901 |
| C | 0.960 | 1.000 | 0.820 | 0.970 | 0.903 |
| D | 1.000 | 1.000 | 0.870 | 0.970 | 0.953 |
| E | 1.000 | 1.000 | 0.870 | 0.970 | 0.953 |
| F | 1.000 | 1.000 | 0.870 | 0.970 | 0.953 |

**Hybrid**

| Config | Doc R@1 | Doc R@5 | Passage R@1 | Passage R@5 | Passage MRR |
|---|---:|---:|---:|---:|---:|
| A | 1.000 | 1.000 | 0.870 | 0.980 | 0.960 |
| B | 1.000 | 1.000 | 0.870 | 0.980 | 0.960 |
| C | 1.000 | 1.000 | 0.910 | 0.980 | 0.980 |
| D | 1.000 | 1.000 | 0.910 | 0.980 | 0.980 |
| E | 1.000 | 1.000 | 0.950 | 0.980 | 1.000 |
| F | 1.000 | 1.000 | 0.950 | 0.980 | 1.000 |

Hybrid exact-identifier accuracy is **1.000** for every configuration. The
Phase 11 collection has no procedural annotations, so no procedural table is
reported for it.

The main Phase 11 effects are small but consistent: BM25 context raises BM25
passage MRR from 0.903 to 0.953 and hybrid passage MRR from 0.980 to 1.000 for
E/F; semantic context raises semantic passage MRR from 0.973 to 0.980 and
hybrid passage MRR to 1.000. Semantic doc R@1 falls from 1.000 to 0.960 for C,
E and F because a relevant document moves behind another result while remaining
in the top five. Tail balancing alone does not improve the unlabeled Phase 11
retrieval metrics; it slightly lowers BM25 passage MRR from 0.903 to 0.901.
That is a regression, not a success.

### 9.2 Supplemental collection

The supplemental collection has 33 queries, including procedural and negative
cases. The document/passage denominators are the 29 answerable document
queries and 29 answerable section queries.

**Semantic**

| Config | Doc R@1 | Doc R@5 | Passage R@1 | Passage R@5 | Passage MRR |
|---|---:|---:|---:|---:|---:|
| A | 0.897 | 1.000 | 0.534 | 0.931 | 0.714 |
| B | 0.897 | 1.000 | 0.534 | 0.931 | 0.720 |
| C | 0.931 | 1.000 | 0.672 | 1.000 | 0.804 |
| D | 0.897 | 1.000 | 0.534 | 0.931 | 0.714 |
| E | 0.931 | 1.000 | 0.672 | 1.000 | 0.804 |
| F | 0.931 | 1.000 | 0.638 | 1.000 | 0.789 |

**BM25**

| Config | Doc R@1 | Doc R@5 | Passage R@1 | Passage R@5 | Passage MRR |
|---|---:|---:|---:|---:|---:|
| A | 0.828 | 0.966 | 0.707 | 0.897 | 0.798 |
| B | 0.793 | 0.966 | 0.707 | 0.897 | 0.789 |
| C | 0.828 | 0.966 | 0.707 | 0.897 | 0.798 |
| D | 0.897 | 1.000 | 0.793 | 1.000 | 0.899 |
| E | 0.897 | 1.000 | 0.793 | 1.000 | 0.899 |
| F | 0.897 | 1.000 | 0.793 | 1.000 | 0.899 |

**Hybrid**

| Config | Doc R@1 | Doc R@5 | Passage R@1 | Passage R@5 | Passage MRR |
|---|---:|---:|---:|---:|---:|
| A | 0.862 | 0.966 | 0.569 | 0.897 | 0.724 |
| B | 0.862 | 0.966 | 0.569 | 0.897 | 0.724 |
| C | 0.966 | 0.966 | 0.724 | 0.897 | 0.810 |
| D | 0.897 | 0.966 | 0.638 | 0.966 | 0.784 |
| E | 0.966 | 0.966 | 0.724 | 0.966 | 0.814 |
| F | 0.966 | 0.966 | 0.759 | 0.966 | 0.842 |

Hybrid exact-identifier accuracy is **1.000** for every configuration, with no
false positives or false negatives. The semantic context produces the largest
semantic passage-MRR gain (0.714 to 0.804), BM25 context produces the largest
BM25 gain (0.798 to 0.899), and the combined candidate F produces the best
hybrid passage MRR (0.842 versus A 0.724) and top-1 hybrid passage recall
(0.759 versus A 0.569). F does not have the best semantic passage MRR: C and E
are 0.804 versus F 0.789. That is the central combined-configuration trade-off.

### 9.3 Passage-length statistics

| Collection | Config | Passages | Min | Median | Max | <8 | <16 | <32 | Tail-balanced spans |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Phase 11 | A | 69 | 23 | 84 | 128 | 0 | 0 | 5 | 0 |
| Phase 11 | B | 69 | 32 | 77 | 128 | 0 | 0 | 0 | 10 |
| Phase 11 | F | 69 | 32 | 77 | 128 | 0 | 0 | 0 | 10 |
| Supplemental | A | 68 | 6 | 54 | 128 | 1 | 8 | 16 | 0 |
| Supplemental | B | 68 | 9 | 54 | 128 | 0 | 7 | 13 | 6 |
| Supplemental | F | 68 | 9 | 54 | 128 | 0 | 7 | 13 | 6 |

Context does not change passage counts or token-length distributions. Tail
balancing changes the distribution and marks both affected passages of each
adjusted section. The naturally short sections remain valid single passages.

### 9.4 Procedural completeness

Fifteen supplemental queries have required source spans. The rates below are
the fraction of those queries whose top-1 or top-5 result contains every
required span.

| Config | Semantic top-1 | Semantic top-5 | Semantic procedural MRR | BM25 top-1 | BM25 top-5 | BM25 procedural MRR | Hybrid top-1 | Hybrid top-5 | Hybrid procedural MRR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| A | 0.333 | 0.733 | 0.532 | 0.600 | 0.800 | 0.689 | 0.400 | 0.800 | 0.578 |
| B | 0.333 | 0.933 | 0.632 | 0.667 | 0.933 | 0.789 | 0.467 | 1.000 | 0.700 |
| C | 0.533 | 0.800 | 0.636 | 0.600 | 0.800 | 0.689 | 0.600 | 0.800 | 0.689 |
| D | 0.333 | 0.733 | 0.532 | 0.600 | 0.800 | 0.700 | 0.400 | 0.800 | 0.578 |
| E | 0.533 | 0.800 | 0.636 | 0.600 | 0.800 | 0.700 | 0.600 | 0.800 | 0.689 |
| F | 0.667 | 1.000 | 0.806 | 0.733 | 0.933 | 0.844 | 0.733 | 1.000 | 0.856 |

Tail balancing alone raises hybrid top-5 procedural completeness from 0.800
to 1.000. Context alone raises semantic and hybrid top-1 rates. The combined
candidate raises all three channels and improves procedural MRR, while the
semantic passage-level MRR trade-off remains visible in the table above. These
procedural numbers are separate from Recall/MRR and have no independent human
validation.

### 9.5 Exact identifiers and context-only matches

Hybrid identifier accuracy is 1.000 in both collections. The `heading_only`
`VLV-310` query is reported absent by exact hybrid retrieval, as designed,
because the identifier occurs only in the heading-only parent. The same query
produces context-only results in semantic and BM25 retrieval for context
configurations. The benchmark records the final context-only counts separately
from exact hybrid accuracy. The hybrid exact map never treats the inherited
prefix as source evidence, so it produces no false exact match for `VLV-310`.

The benchmark also records the existing `PMP-101` mixed identifier case, whose
hybrid results include source-bearing passages outside the labeled Preparation
section, and the `ZX-900` missing identifier. Full per-query results and the
context audit are retained in the artifact.

The final artifact records the context-only identifier audit as follows. For the
eight identifier-bearing supplemental queries:

- C (semantic context): 5 context-only semantic results across 3 queries.
- D (BM25 context): 5 context-only BM25 results across 3 queries.
- E and F (both contexts): 5 semantic and 5 BM25 context-only results across 3
  queries each.
- Exact hybrid: 0 context-only results for every configuration.

The identifier audit also reports identifier-bearing results outside the
labeled relevant sections. These are not the same as context-only results:
semantic has 0 outside for A and D and 1 for B, C, E and F; BM25 has 1 outside
in every configuration; hybrid has 1 outside in every configuration. The
`PMP-101` mixed identifier case is the source-bearing example. The first
context-only example is `head-01:semantic`. Configurations A and B have zero
context-only results. Context-only results are semantic or BM25 results whose
retrieval input contains the identifier through heading metadata; none becomes
an exact hybrid match. The `VLV-310` query is the clearest case: the heading-only
parent carries the identifier into both inputs, while exact hybrid reports it
absent. The raw counts and per-query results are in the artifact. The
outside-section counts in this section were corrected in Phase 13A from the
raw artifact; the context-only counts were unchanged.

### 9.6 Duplicate documents and unique relevant documents

Tail balancing does not change passage counts; context does not either. The
top-five duplicate-document mean on the supplemental collection changes as
follows:

| Config | Semantic duplicates | BM25 duplicates | Hybrid duplicates | Hybrid unique relevant documents |
|---|---:|---:|---:|---:|
| A | 2.667 | 1.939 | 2.152 | 0.966 |
| B | 2.727 | 1.879 | 2.091 | 0.966 |
| C | 3.061 | 1.939 | 2.182 | 0.966 |
| D | 2.667 | 2.303 | 2.303 | 0.966 |
| E | 3.061 | 2.303 | 2.394 | 0.966 |
| F | 3.152 | 2.303 | 2.394 | 0.966 |

Context increases duplicate-document occurrences because more passages from
the same document can match the added heading terms. Tail balancing alone
slightly reduces duplicates. The hybrid unique-relevant-document mean does not
improve. This is an important limitation of the enrichment experiment and is
not hidden by the better hybrid MRR.

### 9.7 BM25 heading-term and context-overhead evidence

The top heading terms by passage count in the supplemental collection include
`larkspur` (68 heading passages), `guide` (27), `service` (24), `manual` (14),
`pump` (14) and `inspection` (13). In the baseline those terms appear in the
original source of far fewer passages. With BM25 heading-hierarchy context:

| Term | Source passages (A) | BM25 passages (A) | BM25 passages (D/F) | BM25 total frequency (A) | BM25 total frequency (D/F) |
|---|---:|---:|---:|---:|---:|
| `larkspur` | 8 | 8 | 68 | 8 | 76 |
| `guide` | 4 | 4 | 28 | 7 | 34 |
| `service` | 8 | 8 | 28 | 11 | 35 |
| `manual` | 1 | 1 | 14 | 2 | 16 |
| `pump` | 8 | 8 | 14 | 9 | 33 |
| `inspection` | 15 | 15 | 17 | 29 | 47 |

The context adds only two unique terms in the supplemental collection and five
in Phase 11, but it increases total term frequency and document frequency for
repeated title/heading terms. BM25 average length rises from 52.19 to 59.46 in
the supplemental collection and from 59.84 to 65.87 in Phase 11. Total BM25
terms rise by 13.9% and 10.1% respectively. This is the mechanism the
experiment was designed to expose: the lexical gain comes partly from repeated
heading terms, not only from more relevant concepts.

The complete heading-term audit, including `and` and `a`, is in the artifact.
Those stopwords demonstrate the raw tokenizer behavior rather than useful
semantic evidence.

### 9.8 Deterministic storage and embedding overhead

| Collection | Config | Passages | Semantic context | BM25 context | Avg semantic prefix (applied) | Avg BM25 prefix (applied) | Embedding input tokens | BM25 terms | BM25 unique terms | Semantic JSON bytes | Persisted bytes |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Phase 11 | A | 69 | 0 | 0 | 0.00 | 0.00 | 5,869 | 4,129 | 960 | 384,687 | 295,711 |
| Phase 11 | F | 69 | 69 | 69 | 8.43 | 8.43 | 6,451 | 4,545 | 965 | 480,035 | 395,626 |
| Supplemental | A | 68 | 0 | 0 | 0.00 | 0.00 | 4,490 | 3,549 | 619 | 371,873 | 258,590 |
| Supplemental | F | 68 | 68 | 68 | 12.31 | 12.31 | 5,327 | 4,043 | 621 | 454,407 | 348,006 |

The semantic prefix average is over the passages that actually received
context; no passage omitted or truncated context at the 48-token budget in
these 128/0 runs. F increases embedding input tokens by 9.9% on Phase 11 and
18.6% on the supplemental collection, and increases persisted bytes by 33.7%
and 34.6% respectively. The persisted growth includes context strings,
diagnostics and compatibility metadata in addition to the embedding-token
cost. The semantic JSON growth is larger than the BM25 term growth. The
storage numbers are measured build outputs, not projections.

### 9.9 Runtime, warm startup and query latency

The final clean run built and reloaded 15 isolated persistent indexes. The
timing stage values below are in milliseconds. "Passage generation" includes
chunking, tail balancing and context-prefix construction; it is not a pure
tokenizer-only measurement. "Build total" is the persistent initialization
wall time, including model load. Query medians are the six or 29/33 direct
search calls after the warm-up. The semantic-index assembly stage was below
0.1 ms and is omitted; BM25 and hybrid construction are sub-millisecond to a few
milliseconds. The peak-RSS figures are the process high-water mark at that point
in the harness, not an isolated per-index allocation.

**Phase 11 collection**

| Config | Passage generation | Embedding generation | BM25 construction | Persistence | Build total | Warm startup | Semantic query | BM25 query | Hybrid query | Peak RSS KiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| A | 90.0 | 3,486.8 | 2.4 | 5.0 | 3,704.6 | 104.5 | 71.26 | 0.044 | 70.25 | 298,152 |
| B | 96.1 | 3,584.5 | 2.2 | 7.4 | 3,795.9 | 107.6 | 71.49 | 0.044 | 72.76 | 299,172 |
| C | 117.0 | 3,800.8 | 2.6 | 7.4 | 4,006.1 | 104.3 | 71.93 | 0.039 | 73.34 | 301,216 |
| D | 121.7 | 3,748.1 | 2.3 | 7.8 | 3,956.1 | 104.4 | 67.50 | 0.043 | 67.25 | 301,244 |
| E | 135.1 | 3,997.3 | 1.5 | 7.1 | 4,218.6 | 102.7 | 74.37 | 0.045 | 74.12 | 303,032 |
| F | 137.4 | 4,003.9 | 1.6 | 6.5 | 4,224.6 | 102.7 | 70.17 | 0.043 | 72.03 | 303,080 |

**Supplemental collection**

| Config | Passage generation | Embedding generation | BM25 construction | Persistence | Build total | Warm startup | Semantic query | BM25 query | Hybrid query | Peak RSS KiB |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| A | 79.5 | 3,765.9 | 2.2 | 6.7 | 3,930.1 | 104.6 | 70.04 | 0.048 | 74.68 | 303,316 |
| B | 77.1 | 2,887.3 | 1.8 | 6.0 | 3,046.0 | 90.4 | 72.45 | 0.049 | 70.73 | 314,248 |
| C | 93.3 | 3,225.7 | 1.3 | 5.7 | 3,406.0 | 90.5 | 75.97 | 0.046 | 67.05 | 322,672 |
| D | 93.1 | 2,898.1 | 4.5 | 12.8 | 3,088.0 | 92.2 | 72.31 | 0.052 | 68.83 | 322,692 |
| E | 113.6 | 3,235.7 | 1.8 | 6.3 | 3,437.8 | 92.0 | 72.30 | 0.048 | 72.90 | 322,980 |
| F | 112.2 | 3,228.3 | 2.1 | 6.6 | 3,428.6 | 90.7 | 74.25 | 0.048 | 75.17 | 322,980 |

The overall process peak was 323,628 KiB. The build-time differences are noisy:
the embedding-dominated runs vary with CPU and cache state, and the small public
collections do not provide a controlled throughput comparison. The deterministic
costs are more useful: F's embedding input tokens rise 9.9% on Phase 11 and
18.6% on the supplemental collection, and its persisted bytes rise 33.7% and
34.6%. The private acceptance shows a measurable build and storage increase at
19,369 passages. Query medians are similar across configurations because the
query embedding and ranking work is largely unchanged; the candidate preserves
the retrieval algorithms.

## 10. Query-level improvements, regressions and case studies

The aggregate tables hide offsetting changes. The full query-level results are
in the artifact. This section identifies the measured changes; the
interpretations are hypotheses informed by the source spans, not causal proofs.

### 10.1 What changed for tail balancing alone (B)

On the supplemental collection B changed the top passage for 1 semantic, 2 BM25
and 3 hybrid queries. It improved procedural top-5 completeness on tail-01,
tail-02 and tail-03, and produced top-5 changes on these three tail queries.
It also changed `mixed-01` and `neg-03` top passages. Its measured regressions
were:

- **tail-01, BM25.** The Real restore pair is rebalanced, but BM25's length
  normalization and the changed passages allow the lockout procedure to
  outrank the Real restore section that had been second. The hybrid query
  improves because the relevant Real restore pair becomes the top hybrid
  result. This is a method-specific trade-off.
- **mixed-01, hybrid.** The PMP-101 mixed query has source-bearing identifier
  passages on both sides of the Preparation tail boundary. Moving the boundary
  changes which identifier-bearing passage receives the strongest fused rank.
  The exact identifier still finds source evidence.
- A small Phase 11 BM25 passage-MRR drop (0.903 to 0.901) on q01 is the same
  kind of boundary-sensitive BM25 effect without a query-level label change.

Tail balancing alone therefore improves procedural completeness and some
hybrid rankings, but it is not uniformly beneficial for BM25 or for every
query. This is why the combined candidate also changes the retrieval inputs.

### 10.2 What changed with context (C, D and E)

On the supplemental collection C (semantic context) changed 15 semantic top
passages, 10 semantic MRR results improved and 4 regressed; D (BM25 context)
changed 8 BM25 top passages, 7 BM25 MRR results improved and 1 regressed.
E combined those effects, with the same semantic and BM25 directional changes.

Representative gains:

| Query | A baseline | Candidate change |
|---|---|---|
| `ctx-01` Pump A gasket | Semantic and hybrid top result was Pump B; the bodies are identical | C/F top result is Pump A. The context supplies the equipment heading; the hybrid tie is resolved in favor of A |
| `ctx-07` Pump B gasket | Same A/B body ambiguity | Context makes the B heading explicit; semantic and hybrid rankings improve |
| `ctx-03`, `ctx-06`, `ctx-10` Before/After maintenance | The instruction body is identical across headings | Heading context separates the maintenance timing and improves semantic MRR |
| `ctx-05` Hydraulic lockout | The body contains "lockout" but not "hydraulic"; context supplies the energy source | Semantic and hybrid MRR improve |
| `ctx-08` Press A changeover | The body does not name the press | Context resolves Press A; hybrid top changes to the correct press |
| `tail-01`, `tail-02`, `tail-03` Real restore, Pump A Installation, inspection hold register | The tail passage is short and the complete procedure is split | Context and/or balancing expose the relevant section in the top five; procedural completion improves |
| `head-01` VLV-310 | The heading-only identifier is not in any source passage text | Semantic and BM25 contexts retrieve the Valve A children; exact hybrid still reports absent |

Representative regressions:

- **`ctx-04`, semantic.** The Valve A and Valve B isolation bodies are
  identical. The context does not separate them semantically in F; the F
  semantic top becomes Valve B, with Valve A second. The BM25 and hybrid
  rankings move toward Valve A. This is a method-specific semantic regression.
- **`ctx-13`, semantic and hybrid.** The query asks for the difference between
  two sections. The H1 introduction mentions both terms and becomes the top
  semantic and hybrid result in F, pushing the two labeled sections down. The
  introduction is related context but is not the requested procedure. This is
  the clearest "context introduces a plausible but less direct result" case.
- **`short-02`, semantic.** The short Press A emergency-stop passage is the
  hybrid top result, but the semantic context ranks the longer Receiving
  emergency-stop passage and the lockout emergency stop ahead of it. The
  natural short passage is still independently useful; the semantic context
  did not identify it.
- **`body-02` RCV-204, semantic.** The exact identifier is in the Receipt
  reversal body. Semantic context ranks Authorization codes and clearance
  passages ahead of it in F; exact hybrid still finds the identifier. This
  again shows the difference between semantic context and exact evidence.
- **`short-03`, BM25.** The Quarantine section is the direct answer to "Where
  do I move a failed lot?" A BM25 top is Quarantine; F adds repeated
  "inspection" context and makes the longer Inspection failure response top.
  The hybrid ranking is less affected. This is the repeated-heading-term
  distortion the BM25 audit was designed to expose.

### 10.3 Case study: Real restore and the six-token tail

The source section (supplemental `operations/backup-restore.md`) ends:

```text
Stop the target service and replace the data directory. ... The real restore
is complete only after the service owner signs the incident record.

Verify the login page.
```

The baseline final passage is the six-token `Verify the login page.` line. The
tail-balanced Real restore section is two 67-token passages with line ranges
20–26 and 26–32. The final passage now includes the closing record and the login
verification. The semantic prefix and the BM25 prefix are:

```text
Larkspur Backup and Restore Runbook > Real restore

```

The F hybrid top result is the 67-token Real restore passage with RRF score
0.03252247. A's hybrid top result is the 37-token document heading passage
(score 0.03226646), and the 128-token Real restore passage is second
(0.03225806). B alone already moves the rebalanced Real restore pair to the
hybrid top (score 0.03149802), showing the tail effect without the context
effect. The procedural span for this query is lines 27–32; the F and B final
passages both contain it, while the baseline final passage does not.

The source is not truncated or merged with the preceding Restore drill section.
The new final passage includes the blank separator between the paragraph and
the final line, because the original base chunker had left that separator outside
both spans. The source order and line provenance are preserved.

### 10.4 Case study: Pump A gasket disambiguation

Both gasket sections have the same body:

```text
Remove the cover and inspect the gasket surface for cracks, embedded metal, or
dried product. Clean the mating faces with the approved cleaner. Replace the
gasket if any damage is visible. Refit the cover and tighten the fasteners in a
cross pattern. Record the result on the inspection sheet.
```

The A semantic top is Pump B (cosine 0.70839); Pump A is second (0.68235).
With context, F's semantic top is Pump A (0.64205) and Pump B is second
(0.61714). F's hybrid top is Pump A (RRF 0.03278689); A's hybrid top is Pump B
with a tied A/F semantic and BM25 pair. The prefix is:

```text
Larkspur Pump Service Manual > Pump A gasket inspection

```

The original body remains in `Passage.text`; the prefix is a separate retrieval
input. This is a positive disambiguation case.

### 10.5 Case study: Receipt reversal versus supplier return

The H1 introduction is:

```text
This fictional procedure describes receiving, receipt reversal, and supplier
returns for a small technology company. It is not a real accounting policy.
```

In F the introduction becomes the top semantic result (0.57098) and the top
hybrid result (0.03252247). The Receipt reversal section is second at the
semantic level (0.55682) and third for hybrid; Supplier return is second for
hybrid (0.03201844). In A the Receipt reversal section is the top semantic
result (0.64741) and the top hybrid result (0.03226646). The H1 context adds
`Larkspur Receiving Operations` to the introduction and the two sections, but
it also changes the semantic geometry enough to promote the broad introduction.
The result is related but not the requested comparison. The exact hybrid
identifier constraint is inactive for this query; this is ordinary semantic
context noise, not an identifier false match.

### 10.6 Case study: heading-only identifier VLV-310

The identifier appears only in the heading-only parent:

```text
## Valve A isolation — VLV-310

### Isolation procedure
...
### Actuator check
...
```

No emitted source passage body contains `VLV-310`. F's semantic top result is
the 54-token Valve A actuator check (0.35125), and F's BM25 top is the 50-token
Valve A isolation passage (3.16552). Both retrieval inputs contain the heading
prefix:

```text
Larkspur Valve Service Guide > Valve A isolation — VLV-310 > Actuator check

```

The exact hybrid result is empty with `identifier.mode=identifier_only` and
`found=false`. This is the intended separation: context can make a heading ID
useful for semantic and lexical ranking, but it is not source-passage evidence
for an exact identifier match. The inspection and hold-register queries provide
the complementary case where the heading line itself is in an emitted source
passage and exact hybrid retrieval does find the identifier.

### 10.7 What these cases imply

The experiment does not support a simple "context is better" conclusion:

- Tail balancing improves procedural completeness and some hybrid top results,
  but it can move BM25 rankings and a few cross-section-like identifier cases.
- Heading context substantially improves semantic and BM25 retrieval on the
  deliberately ambiguous supplemental collection, including the heading-only
  identifier region, but it increases duplicate-document counts and can promote
  broad introductions or longer sections over direct answers.
- The combined F candidate has the best hybrid passage MRR and procedural
  completeness, while C/E have slightly better semantic passage MRR. The
  trade-off is real and should remain visible in the recommended configuration.

## 11. Secondary context-policy comparison

The secondary runs use both retrieval channels with tail balancing disabled.
They answer whether the more expensive full hierarchy is justified over the
current heading alone.

| Policy | Avg semantic prefix (applied) | Doc R@5 semantic | Passage R@5 semantic | Semantic MRR | Passage R@5 BM25 | BM25 MRR | Hybrid MRR | BM25 unique terms | BM25 avg length |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Current heading | 3.93 | 0.966 | 0.931 | 0.789 | 0.862 | 0.820 | 0.817 | 619 | 54.85 |
| Full heading hierarchy | 12.31 | 1.000 | 1.000 | 0.804 | 1.000 | 0.899 | 0.814 | 621 | 59.46 |
| Title + heading hierarchy | 12.31 | 1.000 | 1.000 | 0.804 | 1.000 | 0.899 | 0.814 | 621 | 59.46 |

Full hierarchy improves semantic and BM25 retrieval substantially over the
current heading alone. It costs more prefix tokens and produces a slightly
lower hybrid MRR in this particular run (0.814 versus 0.817). Because every
document's H1 is its title, the title-plus-hierarchy policy produces exactly
the same inputs and results as the full hierarchy here. The secondary result
supports the full hierarchy for semantic and BM25, but it does not show a
hybrid advantage for the longest prefix. The title-plus-hierarchy variant is
not independently demonstrated by this collection; a collection with plain
text or documents whose title is not the H1 would be needed to test it.

## 12. Persistence verification and compatibility

The public harness builds and reloads 15 indices: six primary configurations
for each of two collections and three secondary policies for the supplemental
collection. For every one of the 15:

- the build and cache-only index IDs match;
- passage text, metadata, embeddings, BM25 lengths and postings match bit for
  bit;
- the semantic, BM25 and hybrid result sequences and exact-identifier
  outcomes match for all 29 or 33 queries;
- the build path reports `built` and the cache path reports `loaded`;
- the source identity, schema, model, chunking, tail and context configuration
  in the manifest match the expected compatibility object.

The public index IDs for the baseline and combined configurations are:

| Collection | Config | Index ID |
|---|---|---|
| Phase 11 | A (baseline) | `c99b4428bbb0b693528cb5ef74bbbcf1e056aa50c872da135711dfbaabaefde0` |
| Phase 11 | F (combined) | `c3436c1c62572ae6d347c8789f71076ab839ea2b46c05744a20e496bedf3b08c` |
| Supplemental | A (baseline) | `64b920fddfb08b04ad50500e6b0356ca3603604f154b0084fa487c96a2ffd5bf` |
| Supplemental | F (combined) | `a6341370d136a0d59180dbbf84b5bc3f5f0f56977e49ecf48e461e1faae4f875` |

The Phase 13 baseline IDs differ from Phase 12 because the compatibility
object now includes the new tail/context settings, the passage-transform
version and the bumped schema/semantic format. The Phase 12 historical index
IDs and artifacts are preserved.

The focused tests cover:

- reusable compatible caches and cache-only refusal;
- changing tail enable/threshold, semantic policy, BM25 policy and context
  budget; each changed setting produces a different index ID and near-match
  differences that name the changed configuration;
- fresh-build/cache-load parity for metadata, embeddings, BM25 postings and
  hybrid/identifier/semantic results;
- schema and semantic format changes;
- exact identifier source evidence versus context-only text;
- preservation of the Phase 12 last-valid-generation, lock and stale/corrupt
  behavior.

The parser validates that a persisted prefix and full input preserve the exact
source passage, that token budgets are consistent, that a BM25 term count
matches its input, that tail-balanced flags require enabled tail balancing,
and that the disabled channel records no prefix or input. Changing any of those
settings invalidates the cache entry rather than reusing embeddings or postings
produced from a different retrieval input.

## 13. Recommended configuration

The primary comparison does not justify changing the directory default. The
Phase 11 heading-aware 128/0 configuration with no tail balancing and no context
remains the default and the synthetic fixed 128/16 demonstration is untouched.

For an experiment that uses the new facilities, **configuration F** is the
strongest combined candidate on the supplemental collection: it has the best
hybrid passage MRR (0.842), the best hybrid and semantic top-5 procedural
completeness (1.000 and 0.933/1.000) and the best hybrid procedural MRR. It
keeps the semantic passage MRR above the baseline (0.789 versus 0.714) and
improves BM25. Its costs are higher duplicate-document counts, a small
semantic passage-MRR trade-off against E (0.789 versus 0.804), and the largest
storage/token overhead.

**Configuration E** is the simpler recommendation when semantic passage MRR is
the priority and tail balancing is not required. It has the highest semantic
passage MRR (0.804), ties C for semantic, and improves BM25 and hybrid over the
baseline with no tail-specific regressions. **C** is the minimal semantic-only
experiment; **D** is the minimal BM25-only experiment; **B** is useful for
studying tail balancing in isolation but should not be presented as a retrieval
quality win on its own.

This is a recommendation about an experimental configuration, not an automatic
change to production defaults. The chosen configuration should be selected
against the target workload's priority: semantic passage precision, BM25
lexical matching, hybrid ranking, duplicate tolerance and procedural
completeness. The private acceptance is reported next; it was not used to tune
the public candidate.

## 14. Real-world acceptance

The optional read-only ForgeLogicWorks documentation collection was available.
The source tree was at Git revision
`bac997027986a01f29fbb6df451dfb25d3fb3c8a` with a clean worktree. The
Phase 12 SHA-256 source fingerprint was
`sha256:e007a4c28c76068e9cab3b553ad65b86c696cb27018b4abbe82d2d2347f7b22c`.
The collection contained 1,126 documents, 6,120,020 source bytes and 19,369
heading-128/0 passages. The fingerprint was checked against the persisted
manifest before the query comparison.

Only the baseline A and the selected combined candidate F were evaluated. The
six historical acceptance categories were used without publishing their query
text: reverse receipt, inspection, authentication, stock count, backup and
restore, and production readiness. The two requested identifier checks were
`RR-P0-01` and `CAL-002`. The candidate was selected from the public-result
matrix, not from repeated tuning on these six queries.

The sanitized evidence is committed as
[`benchmarks/chapter-13-raw/private-acceptance.json`](../benchmarks/chapter-13-raw/private-acceptance.json)
and included in the main artifact under `private_real_world_acceptance`. It
contains only counts, hashes, ranks, sparse retrieval scores, timings and
booleans. It omits query text, source text, document titles, filenames,
relative paths and the private filesystem root.

### 14.1 Identity and cost observations

| Observation | Baseline A | Candidate F |
|---|---|---|
| Index ID | `735d2302a2751d8899bcabbd7e5f5cde62a79dcf06d3e319493c782c9f721a3a` | `c1f5349ddaa59d5b97d65a14a99fb63c68b895134ef6c94c07a3b85632426c38` |
| Source fingerprint | `sha256:e007a4c2...` | `sha256:e007a4c2...` |
| Documents | 1,126 | 1,126 |
| Passages | 19,369 | 19,369 |
| Persisted footprint | 70,701,757 bytes (67.43 MiB) | 99,117,584 bytes (94.52 MiB) |
| Initial build time | 884,951 ms (observed) | 1,058,918 ms (observed) |
| Warm startup time | 1,216.84 ms | 1,551.93 ms |
| Cold/warm result parity | true | true |

The private build times are observed single acceptance runs on a machine that
was also serving the other acceptance build; they are not a controlled speed
benchmark. The public benchmark is the reproducible timing comparison.

### 14.2 Retrieval observations by category

The private identity observations are:

| Observation | Baseline A | Candidate F |
|---|---|---|
| Index ID | `735d2302a2751d8899bcabbd7e5f5cde62a79dcf06d3e319493c782c9f721a3a` | `c1f5349ddaa59d5b97d65a14a99fb63c68b895134ef6c94c07a3b85632426c38` |
| Source fingerprint | `sha256:e007a4c28c76068e9cab3b553ad65b86c696cb27018b4abbe82d2d2347f7b22c` | same |
| Documents / passages | 1,126 / 19,369 | 1,126 / 19,369 |
| Persisted footprint | 70,701,757 bytes (67.43 MiB) | 99,117,584 bytes (94.52 MiB) |
| Initial build time | 884,951 ms | 1,058,918 ms |
| Warm cache-only startup | 1,216.84 ms | 1,551.93 ms |
| Cold/warm result, identifier and identity parity | true | true |

The private cold and warm runs had identical query results, identifier outcomes,
index IDs and source fingerprints. The F context was applied to 19,350 of
19,369 passages in each channel; 19 passages had omitted context. Tail balancing
marked 1,168 passages (584 adjusted span pairs). The private query medians for
A were 86.09 ms semantic, 1.27 ms BM25 and 90.50 ms hybrid; F was 83.68 ms
semantic, 1.27 ms BM25 and 96.52 ms hybrid. The private build times were
observed while both acceptance servers were building on the same machine, so
they are not a controlled speed comparison. The Phase 12 baseline footprint was
70,701,410 bytes; the Phase 13 schema-2 baseline adds the compatibility fields
and reports 70,701,757 bytes.

The six-category hybrid comparison is:

| Category | A hybrid top tokens | F hybrid top tokens | Hybrid top changed | Phase 10 direct source rank (A→F) | Phase 11 top source rank (A→F) | Outcome |
|---|---:|---:|---|---|---|---|
| Reverse receipt | 13 | 119 | yes | 2→1 | 1→2 | Improved: the 13-token tail is no longer hybrid top; the direct full procedure becomes rank 1 |
| Inspection | 123 | 75 | yes | null→5 | 1→1 | Improved: the direct technical failure-handling source enters the hybrid top five at rank 5; the prior top source remains |
| Authentication | 61 | 61 | no | null→null | 1→1 | Hybrid top unchanged; the semantic top changed and the previous semantic source left the top five |
| Stock count | 64 | 64 | no | 2→null | 1→1 | Unchanged top-rank regression: the audit finding remains hybrid rank 1; the direct source leaves the top five |
| Backup and restore | 51 | 51 | no | 1→1 | 1→1 | Hybrid top unchanged; the direct source ranks moved on semantic (3→4) and BM25 (1→3) |
| Production readiness | 95 | 95 | no | 3→null | 1→1 | Hybrid top unchanged; the semantic top changed and the Phase 11 source moved to rank 2 |

The reverse-receipt and inspection target regressions improved; the
stock-count audit finding remained rank 1 and the direct source left the top
five. Authentication, backup/restore and production readiness kept their prior
hybrid tops in this candidate run, with semantic and/or BM25 changes. These six
categories are unlabeled and single-session, so the table describes observed
acceptance behavior, not recall or MRR.

The Phase 13 guide table originally printed the stock-count direct-source rank
as `2→2`. The sanitized raw evidence records A rank 2 and F rank `null`, with
`baseline_rank2_in_candidate_top5: false`; the F direct source is outside the
top five while the audit finding remains rank 1. The entry was corrected in
Phase 13A from the raw evidence; the benchmark and raw artifacts were not
changed.

### 14.3 Identifier checks

`RR-P0-01` was found with `identifier_only` mode and the candidate returned
the expected source-bearing hybrid results. `CAL-002` was absent, produced
zero hybrid results and retained the semantic nearest results. The exact
identifier outcomes were unchanged between cold and warm startup. The
sanitized artifact records the returned counts and identifier-match flags but
not the private source identities.

### 14.4 What the private acceptance does and does not show

It verifies that the candidate can be built over a large real documentation
tree, preserves source provenance and query-result parity, and does not turn a
heading-only identifier into a false exact match. It also shows whether the
three previously observed regressions (the short reverse-receipt tail, the
stock-count audit result outranking the direct procedure and the missing
inspection documentation in the hybrid top five) improved, stayed the same or
worsened. It is a six-query, single-session, unlabeled acceptance, not a
general relevance study. No private source content or paths are reproduced.

### 14.5 How the private evidence was collected

Two local server processes were started against the same read-only source and
distinct external caches: one with baseline A and one with the combined F
settings. Each used heading 128/0 and the documented Phase 13 variables. After
the cold `auto` builds, the six category queries and the two identifier checks
were sent to `/api/search/compare-all` with `top_k=5`. The servers were then
stopped, restarted with `cache-only` and the same caches, and the queries and
identifier checks were repeated. The sanitized collector compared cold and warm
result signatures, identifier outcomes, index identity and source identity. It
read historical query text and direct-source paths from the public Phase 11
guide only to map categories and ranks; it never wrote those values into the
evidence. The merged file is the `private-real-world-acceptance` object included
in the public artifact via `--private-acceptance`.

This is a single acceptance session, not a repeated-search benchmark. It was
not used to choose the candidate; F was selected from the public A–F matrix
before this comparison.

## 15. Threats to validity and remaining limitations

- **The supplemental collection is authored and small.** It was designed to
  expose the mechanisms, not to be a random sample. Its A/B pairs, repeated
  headings and short tails make attribution visible but can amplify context
  effects relative to a general documentation tree.
- **No independent procedural annotation.** The 15 procedural spans were
  authored with the queries. They are not human-validated and do not replace a
  domain review of operational completeness.
- **No independent identifier ground truth beyond the collection.** The labels
  are explicit and the source text is available, but they were not
  cross-annotated.
- **One model and one budget.** The experiment measures one pinned MiniLM model
  at a 48-token heading-prefix budget. It does not establish behavior for
  other embedding models, tokenizers, chunk sizes or budgets. The unit tests
  cover the budget mechanics; the benchmark does not sweep budgets.
- **Warm, single-pass timing.** Query timings are one warmed pass per query
  with one warm-up query. The OS page cache is not dropped. The results are
  comparable across configurations in the same run, not absolute service
  latency guarantees.
- **BM25 length normalization and duplicates.** Context increases repeated
  title/heading term frequency, average length and duplicate-document
  retrieval. The raw BM25 tokenizer does not remove stopwords. A production
  configuration would need a duplicate/ranking policy; that is outside the
  controlled retrieval algorithm here.
- **Tail balancing is local and pair-based.** It only adjusts the final two
  spans of a section, skips sections with fewer than two spans or less than
  twice the threshold, and can change BM25 rankings. It does not solve all
  short-passage cases and it can introduce whitespace into a new tail that was
  previously outside both spans.
- **Semantic and hybrid do not always agree.** F has the best hybrid MRR but
  slightly lower semantic passage MRR than E. The choice depends on the
  retrieval channel being optimized.
- **The persistent cache is a cache.** It stores source and enriched text and
  needs filesystem protection. It is not a substitute for source control,
  incremental indexing, watching or a database.
- **Historical representation difference.** The Phase 11 baseline comparison
  differs by the known 47-byte SHA-fingerprint string size in
  `semantic_index_json_bytes`. Every retrieval metric and query result matched.
  The Phase 12 historical artifact remains preserved.
- **Private acceptance is unlabeled and single-session.** It checks a concrete
  acceptance tree and six categories, not a statistically representative
  deployment.

## 16. Recommended Phase 14 scope

Phase 14 was not started. A reasonable next scope, if approved, would be:

1. An independently labeled public collection with procedural and
   identifier labels reviewed outside the implementation task.
2. A budget/policy sweep over 16/32/64-token prefixes and current-heading,
   hierarchy and title variants on a larger public collection.
3. A duplicate-aware fusion or distinct-document policy as a separately
   controlled experiment, preserving the current algorithms as baselines.
4. A test of stronger BM25 stopword/heading weighting and length-normalization
   effects, without silently changing BM25 parameters.
5. A public real-world-style collection, so the private acceptance can be
   replaced by an independently reproducible public one.
6. Incremental or watched indexing only if the project owner explicitly
   expands the scope beyond the current complete-generation model.

The current implementation intentionally stops at deterministic metadata
context and tail balancing. It does not use a generative model, external
inference APIs, reranking, fine-tuning, incremental indexing or a database.

## 17. Exercises for the reader

1. **Construct a short trailing passage.** Add a long section ending with a
   single instruction and compare heading 128/0 with and without
   `DOCUMENT_TAIL_BALANCING=true`. Record the final passage lengths and line
   ranges.
2. **Boundary sensitivity.** Compare the top BM25 and hybrid results for a
   section with an identifier-bearing tail before and after balancing. Explain
   why the same source can change rank.
3. **Identical instructions under different headings.** Create two sections
   with the same instruction under different H2 headings and compare semantic
   retrieval with `current-heading` and `heading-hierarchy`.
4. **Heading context for BM25.** Inspect the heading-term audit for a repeated
   title or device heading. Compare document frequency, average length and
   duplicate-document counts.
5. **Token-budget failure.** Create a passage near 254 content tokens with a
   deep hierarchy. Observe the context truncation/omission flags and explain why
   the source is never truncated.
6. **Context-only identifier.** Put an identifier only in a heading-only parent
   and compare semantic, BM25 and exact hybrid results. Explain why exact
   hybrid reports absence.
7. **Procedural versus Recall.** Find a query where Recall@5 is unchanged but
   procedural completeness changes, or vice versa. Record both measures.
8. **Compare the combined candidate with both-context-only.** On a collection
   with short tails, compare E and F. Which metrics favor each? Are the
   differences large enough to justify the extra complexity?
9. **Evaluate your own collection.** Copy a small Markdown tree to a temporary
   directory, author labels before running candidates, and use
   `DOCUMENT_TAIL_BALANCING` and the context variables. Do not tune labels
   after seeing rankings.
10. **Propose an alternative.** Design an alternative deterministic context
    strategy (for example, current-heading plus parent, or a controlled
    heading-term weighting) and state the experiment that could reject it.

## 18. Reproducing the configurations

The operational guide and
[`docs/RUN-AND-TEST.md`](RUN-AND-TEST.md) contain the copy-and-paste commands.
The short form from the repository root is:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
```

Baseline A:

```sh
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=datasets/contextual-enrichment/docs \
DATASET_NAME=contextual-enrichment-v1 \
DOCUMENT_CHUNK_STRATEGY=heading \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=0 \
DIRECTORY_INDEX_DIR=/tmp/phase13-baseline-cache \
DIRECTORY_INDEX_MODE=auto \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

Tail balancing B:

```sh
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=datasets/contextual-enrichment/docs \
DATASET_NAME=contextual-enrichment-v1 \
DOCUMENT_CHUNK_STRATEGY=heading \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=0 \
DOCUMENT_TAIL_BALANCING=true \
DOCUMENT_MINIMUM_TAIL_TOKENS=32 \
DIRECTORY_INDEX_DIR=/tmp/phase13-tail-cache \
DIRECTORY_INDEX_MODE=auto \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

Semantic-only C:

```sh
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=datasets/contextual-enrichment/docs \
DATASET_NAME=contextual-enrichment-v1 \
DOCUMENT_TAIL_BALANCING=false \
DOCUMENT_SEMANTIC_CONTEXT=heading-hierarchy \
DOCUMENT_SEMANTIC_CONTEXT_TOKENS=48 \
DOCUMENT_BM25_CONTEXT=none \
DIRECTORY_INDEX_DIR=/tmp/phase13-semantic-cache \
DIRECTORY_INDEX_MODE=auto \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

The BM25-only variant changes `DOCUMENT_SEMANTIC_CONTEXT=none` and
`DOCUMENT_BM25_CONTEXT=heading-hierarchy`. The combined F variant sets
`DOCUMENT_TAIL_BALANCING=true`, both context policies to
`heading-hierarchy` and both budgets to 48.

Inspect the actual enriched inputs through the API:

```sh
curl -sS -X POST http://127.0.0.1:8080/api/search/semantic \
  -H 'content-type: application/json' \
  -d '{"query":"What must be done at the end of a real restore?","top_k":5}' |
jq '.results[] | {passage_id, heading_path: .passage_metadata.heading_path,
  original: .passage_text, semantic_input: .passage_metadata.semantic_input,
  bm25_input: .passage_metadata.bm25_input,
  context: .passage_metadata.context}'
```

The normal synthetic demonstration does not need any of the Phase 13
variables. To return to it, unset the `DOCUMENT_*` variables and restart.

## 18.1 Common pitfalls

- **Tail balancing does not activate.** It is disabled by default, requires
  `DOCUMENT_CHUNK_STRATEGY=heading`, needs a section with at least two spans,
  and skips a pair whose combined length is less than twice the threshold. A
  naturally short section is intentionally left alone.
- **Context is omitted rather than the source truncated.** Check the
  `PassageMetadata.context` flags and the token counts. A prefix can also be
  shortened to a smaller heading suffix. Raising the prefix budget or using a
  shorter policy can change the result.
- **The API shows `semantic_input`/`bm25_input` as optional.** They are omitted
  when no context was applied. `Passage.text` is always the original source
  passage; do not treat the retrieval input as the displayed source.
- **A changed configuration did not reuse the old cache.** That is expected.
  The index ID includes the new settings. Use `index inspect` to see the
  compatibility differences and `index remove` only when appropriate.
- **BM25 ranks changed even though the source text is the same.** BM25 indexes
  `bm25_input` when context is enabled, while the displayed source remains
  original. Check the heading-term audit and duplicate counts before attributing
  the gain to semantic understanding.
- **A heading identifier is absent from exact hybrid results.** This can be
  correct for a heading-only parent that has no emitted passage. Inspect the
  heading path and the source text separately; semantic/BM25 context can still
  use the identifier without making it source evidence.
- **The benchmark loads the public collections, not a private tree.** The
  optional private section uses a sanitized evidence file and is not required
  for reproduction.

## 19. Verification record

Verification at the tested revision `9b014aa`:

- **Rust.** `cargo test --release --locked --offline` passed **71 tests**
  (14 library: 8 source/config + 6 context; 4 API; 5 BM25; 7 chunking; 1
  chunking dataset; 1 chunking parity; 4 contextual enrichment; 5 directory
  loader; 3 directory API; 1 embeddings; 4 fingerprint; 3 hybrid; 2 parity; 11
  persistence; 3 search; 3 startup). `cargo fmt --check` and
  `cargo clippy --all-targets -- -D warnings` passed. The focused
  `contextual_enrichment` target passed 4 tests, including the changed
  threshold/context cache-rejection cases.
- **Frontend.** Typecheck, lint and production build passed. The fixture/unit
  suite passed **12 tests** (10 fixture + 2 unit), including the original
  source/source-heading/retrieval-context distinction. The real-backend
  integration suite passed **2 tests**. The integration-generated historical
  screenshots and `benchmarks/chapter-08-observations.json` were compared and
  restored.
- **Public Phase 13 harness.** It validated both label sets, built and reloaded
  15 isolated schema-2 indexes (12 primary + 3 secondary), found cache and
  query parity true for every experiment, reproduced all Phase 11 retrieval
  metrics and query results, disclosed the single known 47-byte
  `semantic_index_json_bytes` representation difference, recorded the
  context-only identifier audit, BM25 heading-term audit, procedural
  completeness, duplicate counts, costs, timings and query-level results. The
  artifact was generated with a clean worktree and records
  `tested_git_revision: 9b014aa`.
- **Private acceptance.** The source tree was clean at
  `bac997027986a01f29fbb6df451dfb25d3fb3c8a`; the SHA-256 fingerprint matched
  Phase 12; the A/F builds produced 19,369 passages; cold and warm query,
  identifier and identity parity were true; `RR-P0-01` was found (three hybrid
  results) and `CAL-002` was absent (zero hybrid results, semantic nearest
  results retained). Reverse-receipt and inspection target regressions
  improved; stock-count top-rank behavior did not. The sanitized file contains
  no private query text, source text, document titles, filenames, relative
  paths or absolute paths.
- **Normal application.** The synthetic demonstration was restored on backend
  `127.0.0.1:8080` and frontend `127.0.0.1:3000`: 48 documents, 48 passages,
  fixed 128/16, no tail balancing, no semantic or BM25 context. A browser check
  confirmed the synthetic collection, the `fixed · 128 tokens · overlap 16`
  row, disabled tail balancing and the `phase13-tail-balancing-context-v1`
  transform row.
- **Preservation.** The synthetic demonstration, Phase 09/10/11/12 artifacts,
  historical screenshots, white papers and prompts remain preserved. No push
  was performed and Phase 14 was not started.

The normal application was restored to the synthetic demonstration:
48 documents, 48 passages, fixed 128/16, no tail balancing and no contextual
enrichment, with the backend on port 8080 and the frontend on port 3000. The
historical screenshots, Phase 9/11/12 artifacts, white papers and prompts were
preserved. The implementation, dataset, tests, documentation and verified
evidence are committed; no push was performed and Phase 14 was not started.
