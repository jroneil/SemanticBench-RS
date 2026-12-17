# Beyond Token Boundaries: The Effects of Contextual Enrichment and Passage Balancing on Information Retrieval

## A Reproducible Experimental Study of Semantic, Lexical and Hybrid Retrieval Using Rust, Hugging Face and Candle

**Author:** Joe ONeil  
**Project:** SemanticBench-RS  
**Publication date:** December 15, 2026  
**Paper version:** 1.0  
**Paper number:** 04  
**Status:** Technical white paper — Phase 13A  
**Implementation revision:** `0fa8a58`  
**Tested implementation revision:** `9b014aaeb2c88875a4650f3dcfe1e1549b5f8d36` (benchmark artifact; `git_worktree_dirty: false`; feature code `0fa8a58`)  
**Phase 13 starting revision:** `e1a8fc6`  
**Phase 13 final documentation revision:** `037e6c8`  
**Repository:** [https://github.com/jroneil/SemanticBench-RS](https://github.com/jroneil/SemanticBench-RS)  
**Benchmark artifact:** [benchmarks/chapter-13-contextual-enrichment.json](../../benchmarks/chapter-13-contextual-enrichment.json)  
**Sanitized private evidence:** [benchmarks/chapter-13-raw/private-acceptance.json](../../benchmarks/chapter-13-raw/private-acceptance.json)  
**Related later paper:** [Paper 05 — Beyond Full Rebuilds](05-incremental-indexing.md), Phase 14A  
**Companion implementation guide:** [docs/13-contextual-passage-enrichment.md](../13-contextual-passage-enrichment.md)  
**Related tutorial chapters:** [Chapter 04](../../tutorial/04-embedding-correctness-and-parity.md), [Chapter 05](../../tutorial/05-semantic-document-search.md), [Chapter 06](../../tutorial/06-bm25-keyword-search.md), [Chapter 07](../../tutorial/07-axum-rest-api.md), [Chapter 08](../../tutorial/08-nextjs-search-interface.md), [Phase 09](../09-identifier-aware-hybrid-retrieval.md), [Phase 10](../10-configurable-document-directory.md), [Phase 11](../11-heading-aware-chunking.md), [Phase 12](../12-persistent-directory-indexes-and-performance.md), [Phase 13](../13-contextual-passage-enrichment.md)  
**Reproducibility:** [Section 21](#21-reproducibility-guide) and [docs/RUN-AND-TEST.md](../RUN-AND-TEST.md)  
**White paper register:** [docs/whitepapers/README.md](README.md)  
**Keywords:** information retrieval, passage segmentation, contextual enrichment, BM25, hybrid retrieval, sentence embeddings, retrieval evaluation, source provenance

## Abstract

A retrieval system can return a document that is relevant while the passage it puts in front of the reader is too small, too ambiguous or too detached from its surrounding procedure to be useful. This paper studies two deterministic responses to that problem in SemanticBench-RS, a CPU-only Rust retrieval platform built on Hugging Face tokenizers and Candle: pair-local tail balancing and heading-context enrichment. The study uses a new eight-document, 33-query fictional manufacturing collection with 15 procedural source-span annotations, together with a reproduction of the unchanged ten-document, 29-query Phase 11 collection. Six primary configurations vary tail balancing, semantic heading context and BM25 heading context independently; a secondary comparison tests current-heading, full-hierarchy and title-plus-hierarchy policies. The embedding model, tokenizer, BM25 parameters, reciprocal-rank-fusion configuration, labels, retrieval algorithms and default application settings are held constant.

On the supplemental collection, the combined configuration F raises semantic passage MRR from 0.714 to 0.789, BM25 passage MRR from 0.798 to 0.899, hybrid passage MRR from 0.724 to 0.842 and hybrid top-five procedural completeness from 0.800 to 1.000. Those are relative improvements of roughly 10–11%, 13%, 16% and 25% on this collection, not expected universal improvements. F is not the strongest semantic-only configuration: configurations C and E reach semantic passage MRR 0.804. The distinction is informative: when E and F are compared directly, the only change is tail balancing, and a single public query (`tail-02`) accounts for the semantic MRR drop while also accounting for a large hybrid gain. F trades a small semantic ranking loss for the strongest reported hybrid ranking and procedural completeness.

The benefits carry measurable costs. F increases embedding input tokens by 9.9% on the Phase 11 collection and 18.6% on the supplemental collection, and persisted cache bytes by 33.7% and 34.6% respectively. The embedding dimensionality and passage count do not change; the added storage is dominated by context metadata and retrieval-input strings, with a smaller lexical-index contribution. Exact hybrid identifier accuracy remains 1.000 across every configuration because the exact identifier map reads only document ID, title and original passage text, not the context inputs. Heading context nevertheless produces five context-only identifier results in each configured semantic/BM25 channel on the supplemental collection; those results are reported separately and never become exact hybrid matches. Context also increases duplicate-document occurrences in the top five.

A sanitized, read-only private development collection acceptance compares baseline A and candidate F over a 1,126-document, 19,369-passage tree. PRIVATE-Q001 and PRIVATE-Q002 target regressions improve; the PRIVATE-Q004 secondary-source ranking remains rank 1 in the hybrid results and the historical direct source leaves the top five. That negative result is an important part of the finding: deterministic heading context and tail balancing improve some failures but do not encode document purpose or authority. The study is small, its labels and procedural spans are authored rather than independently validated, it uses one embedding model and one 48-token context budget, and it performs no statistical significance test, no operational task-completion study and no generative-answer evaluation. It supports passage construction as a first-class retrieval concern and configuration selection by objective; it does not establish that contextual enrichment universally improves information retrieval.

## 1. Introduction

A retrieval result is not only a document rank. It is a passage, together with whatever source context the reader needs to judge it. A manufacturing operator who asks how to restore a service needs the closing record and the login verification, not only a high-scoring sentence that says to verify the login page. A technician who asks how to inspect the Pump A gasket needs to know that the instruction applies to Pump A, not its identical Pump B sibling. An auditor who asks for an identifier that exists only in a heading needs a result that is useful without turning that heading into false source evidence. These are different failures, and they need different measurements.

This paper examines how two deterministic passage-preparation techniques affect those failures:

1. **Passage balancing.** The heading-aware chunker may leave a very short final passage in a section. Tail balancing moves only the boundary between the final two passages of that section so that both are larger, without editing the source.
2. **Contextual enrichment.** A semantic or BM25 retrieval input can be prefixed with deterministic source headings while the original source passage remains unchanged. The two channels can use different policies and token budgets.

The experiments are about retrieval quality, not answer generation. They measure which labeled sections appear, how high the first relevant result ranks, whether a single retrieved passage contains a complete annotated procedure span, whether exact identifiers are handled correctly, how many duplicate source documents consume top-five slots, and what the transformations cost. They do not measure whether a downstream reader completes a task, whether a generated answer is correct, or whether the system is authorized to give operational advice.

### 1.1 Why relevance and usefulness are not the same

A passage can be *numerically relevant* because its embedding is near the query embedding, yet *operationally incomplete* because it omits the condition, warning, prerequisite, completion record or equipment identity that makes the instruction usable. Three public supplemental examples make the distinction concrete.

The first is the six-token final passage `Verify the login page.` in the Real restore section. It is a real instruction and it is likely to be semantically close to a query about restoring a service. It does not contain the statement that the restore is complete only after the service owner signs the incident record. The operating procedure is split across the 128-token body and the six-token tail. A top-five result set can contain the correct section and still fail a procedural completeness check.

The second is the identical instruction body under **Pump A gasket inspection** and **Pump B gasket inspection**. The body names neither pump. A baseline semantic retriever can prefer Pump B because the bodies are identical and the document context is absent. The query mentions Pump A. The relevant section is not merely "the gasket inspection" but the Pump A section. Headings carry the disambiguating information.

The third is the heading-only identifier `VLV-310`. It occurs in `## Valve A isolation — VLV-310`, a heading-only parent with no emitted source passage body carrying the identifier. A heading-context prefix can carry the identifier into semantic and BM25 ranking, but source-grounded exact hybrid retrieval must still report the identifier as absent unless it appears in a source passage, title or document ID. Quality depends on which representation a method is allowed to use.

The earlier SemanticBench-RS white papers established two premises for this study. The paraphrase-sensitivity paper, *Numerical Parity Does Not Guarantee Retrieval Accuracy*, showed that a native Rust implementation could agree numerically with a Python reference and still produce materially different rankings for two similar supplier-quality questions. The Phase 11A paper, *The Impact of Document Structure and Chunking Strategy on Semantic, Lexical and Hybrid Information Retrieval*, showed that heading-aware segmentation can improve passage retrieval and provenance while producing top-rank regressions, including a 13-token tail. Phase 12 then made validated directory indexes persistent and measured their startup and cost. Phase 13 returns to the passage: if structure and boundaries matter, can deterministic balancing and heading context repair some of those failures without introducing generative content?

### 1.2 Relationship to the repository's research path

The repository uses three complementary learning paths: building through the tutorial, reproducing development through preserved prompts, and investigating through white papers and reproducible experiments. This paper belongs to the third path. It is a research synthesis of the committed Phase 13 evidence, not a new implementation phase. It does not change application behavior, retrieval algorithms, chunking, enrichment, defaults, labels or historical benchmark results.

The project's progression can be summarized as follows. The paper numbers are those actually present in the repository; the table deliberately does not invent a numbered Phase 12 paper.

| Step | Research question | Primary committed evidence | Research output |
|---|---|---|---|
| Numerical correctness | Does the Rust model reproduce the Python embedding reference? | Chapter 04 tests and reference fixtures | Correctness evidence inside the tutorial |
| Paraphrase sensitivity | Does numerical agreement imply stable retrieval? | [semantic-search-paraphrase-sensitivity.md](semantic-search-paraphrase-sensitivity.md) | Preliminary white paper, *Numerical Parity Does Not Guarantee Retrieval Accuracy* |
| Document segmentation | Does chunking structure change retrieval usefulness? | [Phase 11 guide](../11-heading-aware-chunking.md), [chapter-11-chunking.json](../../benchmarks/chapter-11-chunking.json) | Paper 02, *The Impact of Document Structure and Chunking Strategy on Semantic, Lexical and Hybrid Information Retrieval* |
| Index persistence and cost | Can validated indexes be reused, and what does startup cost? | [Phase 12 guide](../12-persistent-directory-indexes-and-performance.md), [chapter-12-persistence.json](../../benchmarks/chapter-12-persistence.json) | Phase 12 guide and benchmark; no separately committed numbered white paper |
| Contextual passage enrichment | Do balancing and deterministic heading context improve semantic, lexical and hybrid retrieval? | [Phase 13 guide](../13-contextual-passage-enrichment.md), [chapter-13-contextual-enrichment.json](../../benchmarks/chapter-13-contextual-enrichment.json) | This paper, Paper 04 |

The repository also contains two unnumbered Word overviews, *Searching for meaning, words and identity: SemanticBench: A local retrieval research platform for manufacturing documents* and *Searching for meaning versus matching text: A SemanticBench case study in retrieval behavior and identifier accuracy*. They are research-baseline and case-study documents, not numbered Markdown papers. No Markdown white paper numbered `03` is committed. This paper retains the requested identifier `04` and records the gap rather than fabricating a prior study.

### 1.3 Contributions and scope

This paper makes the following evidence-backed contributions:

- It separates original source text, semantic retrieval input, BM25 retrieval input, context diagnostics and provenance, and explains why they need not be identical.
- It documents an actual pair-local tail-balancing algorithm and verifies its effects on public sections with both token counts and source line ranges.
- It evaluates a six-cell primary matrix plus a three-policy secondary comparison on two public collections, with independent semantic and BM25 context settings.
- It reports aggregate and query-level retrieval results, procedural completeness, exact identifier behavior, context-only identifier matches, duplicate-document counts, token overhead, storage, build time, warm startup and query latency.
- It reports the public baseline reproduction's one known discrepancy rather than hiding it.
- It reports the sanitized private acceptance as exploratory evidence, including the negative PRIVATE-Q004 result, and does not publish private source text, titles, filenames, relative paths, absolute paths or query text.

Out of scope for this paper and Phase 13A: changing defaults, labels, retrieval algorithms, chunking or enrichment behavior; incremental indexing; cross-encoder reranking; document-level grouping; generative answers; fine-tuning; external inference services; a new dependency; and Phase 14. The study's limitations are stated in section 22 rather than treated as incidental.

## 2. Technical background

This section defines the concepts used in the rest of the paper. A reader who has not completed the implementation tutorial should be able to follow the definitions and examples.

### 2.1 Embeddings and cosine similarity

A sentence-embedding model maps a text input `x` to a fixed-dimensional vector `e(x) ∈ R^384` for the pinned model. The implementation uses mean pooling over the token outputs, normalizes the resulting vector, and stores 32-bit floats. For normalized vectors, cosine similarity is the dot product:

```
cos(q, d) = (q · d) / (||q|| ||d||) = q · d    when ||q|| = ||d|| = 1
```

A semantic search ranks passages by this similarity. A cosine value is not a probability that a passage is relevant or correct; it is a relative geometry score in the model's learned space. The implementation validates that a query vector is finite and normalized before searching. The query and passage embeddings use the same pinned model revision and tokenizer.

### 2.2 BM25

BM25 is a bag-of-words ranking function. The implementation uses `k1 = 1.2` and `b = 0.75`, no stopword removal and no stemming. Its tokenizer lowercases Unicode alphanumeric runs and preserves ASCII hyphens between alphanumeric characters. For a query term `t`, a passage `D` and a collection of `N` passages:

```
score(D, Q) = Σ IDF(t) · (f(t, D) · (k1 + 1)) /
              (f(t, D) + k1 · (1 - b + b · |D| / avgdl))
```

where `f(t, D)` is the term frequency, `|D|` is the passage length in BM25 tokens, `avgdl` is the mean length, and the implementation computes:

```
IDF(t) = ln(1 + (N - df(t) + 0.5) / (df(t) + 0.5))
```

The `k1` term saturates repeated occurrences; `b` controls length normalization. BM25 does not use the embedding model or its tokenizer. The raw lexical tokenizer does not remove `and` or `a`, which is why the heading-term audit reports those stopwords; they are not treated as semantic discoveries.

### 2.3 Hybrid retrieval and reciprocal-rank fusion

The hybrid method combines semantic and BM25 rank positions, not raw scores. For candidate passage `p`, with semantic rank `r_s(p)` and BM25 rank `r_b(p)` when present:

```
RRF(p) = Σ_{channel ∈ {semantic, BM25}} 1 / (k + rank_channel(p)),  k = 60
```

A channel that does not return the passage contributes zero. Identifier-shaped query tokens are also handled by a hard constraint. The exact identifier map is built from document IDs, titles and original passage text. If the query contains a recognized identifier, the hybrid method requires an exact match; a missing identifier produces an explicit not-found result rather than a nearest semantic answer. A query without recognized identifiers uses ordinary fusion. The exact map does not read semantic or BM25 context-enriched inputs. That distinction is the reason a heading-only identifier can be useful for semantic/BM25 retrieval and still be correctly absent from exact hybrid retrieval.

### 2.4 Heading-aware chunking

The base directory chunker parses Markdown headings, preserves a heading path for each section, and packs section content into passages of at most 128 content tokens in the Phase 13 experiments, with zero overlap. A passage carries a document ID, title, section heading, heading path, line range, ordinal and strategy. When a section is longer than the limit, it is split into multiple passages; when a section ends with a very short trailing piece, that piece becomes a short passage. The chunker does not merge across sections. The Phase 11 baseline is heading-aware 128/0; the synthetic demonstration remains fixed 128/16 and is not changed by Phase 13.

### 2.5 Passage balancing

Passage balancing is a *pair-local boundary adjustment*, not a merger. It applies only to the final two passages of one heading section. It searches for a token boundary near the balanced midpoint of that pair, prefers paragraph and sentence boundaries, and verifies that both resulting passages meet the minimum size and the model limits. It does not change the section's first/last source lines, the source text, the document order or the number of passages. It does not merge two sections, and it does not run a second pass. A short naturally short section is left alone.

### 2.6 Contextual enrichment

Contextual enrichment adds a deterministic source-heading prefix to a retrieval input. The original passage remains the first-class source object. A semantic input is `prefix + original`; a BM25 input is independently `prefix + original`. The prefix is built from the document title and/or the actual heading path, not from a generated summary. The prefix ends with two newline characters. The configured policies are `none`, `current-heading`, `heading-hierarchy` and `title-and-heading-hierarchy`. The original source passage is never edited. The prefix, token counts and omission/truncation diagnostics are stored as metadata.

### 2.7 Model token budgets and provenance

The pinned model window is 256 tokens, including two special tokens. The maximum content allowance is therefore 254. The context budget is a separate limit on the prefix, 48 tokens in this study. The source passage must fit the model on its own; then the source plus prefix is checked. If no candidate prefix fits, context is omitted and the source is used unchanged. If a shorter hierarchy is selected, the context is marked truncated. The passage's source line range, heading path, title and relative path remain available for verification.

### 2.8 Evaluation metrics

The paper reports the following metrics. The labels are frozen source-document IDs and exact heading paths, not historical passage IDs.

Let `R` be the set of relevant labeled units for a query and `D_K` the distinct labeled units retrieved in the top `K`. Then:

```
Recall@K = |R ∩ D_K| / |R|                    (0 when |R| = 0)
MRR@10   = mean over answerable queries of
           1 / rank(first relevant unit in top 10), or 0 if none
```

Document relevance uses labeled document IDs; passage relevance uses labeled `(document_id, heading_path)` sections. The supplemental evaluation has 29 answerable document and 29 answerable passage queries out of 33; the Phase 11 collection has 25 answerable queries out of 29. Queries with no relevant labels are excluded from the recall/MRR denominators and reported separately for identifier and negative behavior.

For a queried top-five result set, the duplicate-document count is:

```
duplicates = 5 - |unique document IDs in the top five|
```

The reported duplicate mean is the mean over all queries. The artifact also records a mean conditioned on queries returning at least one result. The hybrid unique-relevant-document mean is the mean number of distinct labeled relevant documents in the top five.

Procedural completeness uses authored inclusive source-line spans. A retrieved passage is complete for a query when its document ID matches the required span's document and its line range contains **every** required span. The top-five rate is the fraction of procedurally annotated queries with at least one complete passage in the top five. Procedural MRR is the mean reciprocal rank of the first complete passage. This is not generated-answer correctness and not task completion.

A worked metric example: if a query has two relevant sections and the top five contains the second only at rank 4, then Recall@1 = 0, Recall@3 = 0, Recall@5 = 0.5, and MRR@10 = 0.25. If both are present, one at rank 2 and one at rank 4, Recall@5 = 1.0 and MRR@10 = 0.5. The two metrics answer different questions: coverage versus first-hit position.

### 2.9 Why source and retrieval representations can differ

The retrieval representation is a derived view optimized for a channel. The source representation is the controlled document that a human must read and verify. Keeping them separate lets a system add context to embeddings or lexical postings without claiming that the context was written by the document author. It also lets the frontend show the original passage, the labelled source headings and the exact retrieval input separately. The separation is not a claim that enrichment is free or always good; it is an architectural boundary that makes the experiment inspectable and reversible.

## 3. Research questions

The study addresses nine questions. "Answered" means the controlled public evidence supports an answer for the stated collection and conditions; it does not claim generality. "Further" means the accepted evidence is incomplete or exploratory.

| # | Research question | Short answer from this paper | Evidence | Status |
|---|---|---|---|---|
| 1 | Does balancing short trailing passages improve retrieval usefulness? | It improves procedural completeness and some hybrid top-five outcomes, but it can worsen BM25 rankings and does not uniformly improve every metric. | Configurations A versus B; tail queries; section 4 and 9. | Partly answered; conditional |
| 2 | Does adding heading hierarchy improve semantic retrieval? | Yes on the supplemental collection: C/E semantic passage MRR 0.804 versus A 0.714; some individual queries regress. | C versus A; C/E query-level changes. | Answered for this collection; further for general semantic gains |
| 3 | Does adding heading hierarchy improve lexical retrieval? | Yes: D/E/F BM25 passage MRR 0.899 versus A 0.798, with repeated heading terms visible in the audit. | D versus A; BM25 audit; section 13. | Answered for this collection; mechanism partly diagnostic |
| 4 | Does contextual enrichment improve hybrid ranking? | Yes: F hybrid passage MRR 0.842 versus A 0.724; F also has the strongest reported hybrid top-1 and procedural completeness. | F versus A; section 9. | Answered for this collection |
| 5 | Do semantic and hybrid retrieval benefit from different configurations? | Yes: C and E have the strongest semantic passage MRR (0.804), while F has the strongest hybrid passage MRR (0.842). | C/E/F; the `tail-02` query-level evidence. | Answered for this collection |
| 6 | Does repeated contextual information increase duplicate-document results? | Yes: hybrid duplicate means rise from 2.152 to 2.394 on the supplemental collection, with semantic and BM25 increases as well. | Duplicate table; sections 15 and 16. | Answered for this collection |
| 7 | Can contextual enrichment preserve exact-identifier correctness? | Yes on this collection, by keeping the exact identifier map source-only; context-only identifier results are reported separately and exact hybrid accuracy stays 1.000. | Identifier audit; sections 14 and 17. | Answered for this collection; cannot guarantee arbitrary documents |
| 8 | What computational and storage costs accompany these improvements? | F adds 9.9%/18.6% embedding input tokens and 33.7%/34.6% persisted bytes on the two public collections; it adds duplicate documents and metadata storage; embedding dimensions are unchanged. | Cost and storage sections; the private acceptance adds 40.2% persisted bytes. | Answered for the measured conditions |
| 9 | Do controlled experimental improvements transfer to real-world technical documentation? | Partly: PRIVATE-Q001 and PRIVATE-Q002 target regressions improve; the PRIVATE-Q004 secondary source remains ahead and the direct source leaves the top five; the acceptance is six unlabeled queries, not a reproducible public study. | Sanitized private acceptance; section 18. | Further investigation required |

The public evidence is controlled in the sense that the model, tokenizer, retrieval algorithms, BM25 parameters, RRF constant, labels, base chunking and hardware are held constant across configurations. It is not a large-sample significance study. It uses one model, one context budget, one tail threshold, two small authored collections and one timed pass per query after warm-up. The next sections therefore separate measurement, interpretation and limitation.

## 4. Passage balancing

### 4.1 Why short trailing passages occur

Heading-aware chunking packs the content of a section into passages of at most 128 content tokens. If the section's final content is only a few tokens—a verification line, a completion record, a warning, a one-sentence instruction—the packer emits it as a separate passage. This is not a bug in the chunker. It follows the policy of tracking section boundaries and not moving content between sections. It becomes a retrieval problem when the short piece is semantically close to a query but lacks the context that makes it procedurally useful.

The Real restore section in the public supplemental collection is the clearest example. The baseline splits it into a 128-token passage on source lines 20–30 and a six-token passage, `Verify the login page.`, on line 32. Both passages belong to the same labelled section. A passage-level relevance label can be satisfied by either; an operator asking what must be done at the end of a real restore needs the closing record, the completion condition and the login verification in one retrieved unit. The six-token passage cannot satisfy that span on its own.

### 4.2 The implemented algorithm

The implementation is deliberately pair-local and deterministic. For each heading section, after the base chunker has produced its passages:

1. If tail balancing is disabled, the section has fewer than two passages, or the final passage meets the minimum threshold, leave the section unchanged.
2. If the final two passages together contain fewer than twice the minimum threshold, treat the section as naturally short. Do not split a short section into two more tiny passages. This is what preserves sections such as Pump emergency stop (16 tokens) and Quarantine (21 tokens).
3. Tokenize the section with the actual untruncated tokenizer and locate the token boundary of the final passage.
4. Target a balanced split of the two-passage pair. Search token boundaries near the balanced midpoint, preferring paragraph boundaries and then sentence boundaries.
5. Verify both resulting passages with the real tokenizer. Both must remain at least the minimum threshold, must not exceed the configured chunk content limit, and must not exceed the model's 256-token total limit including special tokens.
6. Move only the boundary between the final two passages. The previous passage and the new tail together cover the original pair, including any inter-piece whitespace the base chunker left outside both spans. Source order, section membership, heading path and line provenance are preserved.
7. Mark both affected `Chunk` values as `tail_balanced`. The number of passages does not change. There is no second pass over an already adjusted pair.

The minimum threshold used in Phase 13 is 32 tokens; the base content limit is 128 and the overlap is 0. Tail balancing requires the heading-aware strategy. Invalid thresholds, fixed-token chunking with balancing enabled, or values outside the chunk budget fail configuration validation rather than silently disabling the feature.

![Tail balancing moves only the final boundary inside a section](charts/fig-04-1-tail-boundaries.svg)

The diagram above uses the verified boundary data in [contextual-boundaries.json](charts/contextual-boundaries.json). The key observation is architectural: the algorithm moves a boundary *inside* one section. It does not merge the Real restore section with the preceding Restore drill section, does not cross a heading boundary, and does not move the section's first or last source line. The source text is never edited. The two-passage pair includes the non-whitespace source content and the blank separator between the base spans; on the supplemental collection that makes the B passage-text byte count two bytes larger than A even though both represent the same source.

### 4.3 Verified public before-and-after examples

The following values were checked with the committed `chunk_document_with_passage_config` implementation. They match the Phase 13 guide and the public benchmark's passage-length statistics.

| Section | Config | Passage tokens | Source lines | Effect |
|---|---|---|---:|---|
| Real restore | A | 128, 6 | 20–30, 32 | final passage is only `Verify the login page.` |
| Real restore | B | 67, 67 | 20–26, 26–32 | final passage contains the closing record and login verification |
| Pump A Installation | A | 112, 19 | 38–47, 49 | short final warning/completion line |
| Pump A Installation | B | 69, 62 | 38–43, 43–49 | both passages contain a substantial part of the procedure |
| Inspection hold register — IHR-730 | A | 119, 30 | 27–35, 35–37 | short final archive/pen-use instruction |
| Inspection hold register — IHR-730 | B | 70, 79 | 27–32, 32–37 | balanced pair |
| Pump emergency stop | A and B | 16 | 102–104 | one complete instruction; not split |
| Quarantine | A and B | 21 | 23–25 | one complete instruction; not split |

The naturally short rows explain why a global "merge everything shorter than 32 tokens" rule would be wrong. `Press the red stop button and close the discharge valve.` is a complete Pump emergency stop instruction. Merging it into a nearby section would combine an emergency action with a different procedure, confuse the heading and line provenance, and remove a deliberately independent short section. The implementation tests also include a one-line `Call the shift lead.` fixture; that fixture is in the test suite, not in the public supplemental collection. In the public collection, Pump emergency stop and Quarantine are the relevant naturally short examples.

### 4.4 Aggregate passage-length effects

| Collection | Config | Passages | Min | Median | Max | <8 | <16 | <32 | Tail-balanced spans |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Phase 11 | A | 69 | 23 | 84 | 128 | 0 | 0 | 5 | 0 |
| Phase 11 | B | 69 | 32 | 77 | 128 | 0 | 0 | 0 | 10 |
| Supplemental | A | 68 | 6 | 54 | 128 | 1 | 8 | 16 | 0 |
| Supplemental | B | 68 | 9 | 54 | 128 | 0 | 7 | 13 | 6 |

The passage count is unchanged. The minimum rises from 23 to 32 on Phase 11 and from 6 to 9 on the supplemental collection. The number of passages under 32 tokens falls from 5 to 0 and from 16 to 13. Context enrichment, by contrast, does not change passage counts or token-length distributions; it changes the retrieval input attached to a passage, not the passage boundary.

### 4.5 What tail balancing does and does not improve

B versus A is the cleanest isolation of the tail effect. On the supplemental collection B changes the top passage for one semantic, two BM25 and three hybrid queries. It improves procedural top-five completeness for `tail-01`, `tail-02` and `tail-03`, and it raises the hybrid procedural top-five rate from 0.800 to 1.000. It also slightly lowers BM25 passage MRR from 0.798 to 0.789. The BM25 `tail-01` case is a method-specific trade-off: the rebalanced pair helps hybrid and procedural completeness, but BM25's length normalization and the changed passage contents allow a lockout procedure to outrank the Real restore section that had been second.

On Phase 11, B slightly lowers BM25 passage MRR from 0.903 to 0.901 while removing all five under-32 passages and marking ten spans. The point is not that tail balancing is bad or good in the abstract. It changes the distribution of evidence inside a section, and a ranker can respond in different directions. The combined candidate F then changes the retrieval inputs as well; its performance cannot be attributed to tail balancing alone. The configuration design and the interactions are discussed in section 8.

## 5. Contextual enrichment architecture

### 5.1 The separate objects

The implementation distinguishes five objects that are easy to conflate:

| Object | What it is | What it is not |
|---|---|---|
| Original source passage | The source text of the chunk, its heading path, section heading, document ID, relative path and line range | Not rewritten with a heading prefix |
| Semantic embedding input | `semantic_prefix + original` when a semantic context is configured; otherwise the original | Not evidence that the heading appeared in the body |
| BM25 indexing input | `bm25_prefix + original` when a BM25 context is configured; otherwise the original | Not a new source document |
| Context metadata | Prefix, token counts, truncation/omission flags, context kind and diagnostic fields | Not a generated summary |
| Source provenance | Document ID, title, relative path, heading path, section heading and source line range | Not a substitute for verifying the current approved source |

The frontend uses the original source as the primary result card and shows the source headings separately. An expandable **Retrieval context** view shows the semantic and BM25 prefixes, token counts and full retrieval inputs. The API exposes the original `passage_text` and the separate inputs. The benchmark harness records both representations so that a reviewer can see exactly what the embedding and the lexical index consumed.

### 5.2 Architecture

![Contextual enrichment architecture](charts/fig-04-2-enrichment-architecture.svg)

The source document is loaded with a stable identity and a source fingerprint, then chunked into heading-aware passages. The optional tail-balancing step operates on chunk boundaries. The original passage is then the shared source object for two independent retrieval inputs: a semantic input, which is embedded with the pinned Candle model, and a BM25 input, which is tokenized into postings and length statistics. The semantic and BM25 indexes are separate. The hybrid ranker combines their ranks with RRF and applies the exact-identifier constraint through a map built only from source evidence. The API and frontend present the original passage, its provenance and the retrieval inputs separately.

The persistent index is schema 2. Its compatibility object includes the base chunking configuration and `phase11-heading-aware-v1`, the tail-enabled flag and minimum threshold, the semantic and BM25 context policies and budgets, `phase13-tail-balancing-context-v1`, the model and tokenizer identity, the source fingerprint, BM25 parameters and bundle format. Changing tail balancing or either channel's context creates a different index ID. The original passage and both retrieval inputs are persisted; validation checks that the prefix and input preserve the source, that token budgets are consistent, that BM25 term counts match their input and that tail-balanced flags are only set when the feature is enabled.

### 5.3 Worked example: the same source, two independent inputs

Consider the public Pump A gasket section. Its source body is:

```text
Remove the cover and inspect the gasket surface for cracks, embedded metal, or
dried product. Clean the mating faces with the approved cleaner. Replace the
gasket if any damage is visible. Refit the cover and tighten the fasteners in a
cross pattern. Record the result on the inspection sheet.
```

The source body appears under both **Pump A gasket inspection** and **Pump B gasket inspection**. The metadata differs: the semantic/BM25 prefix can be:

```text
Larkspur Pump Service Manual > Pump A gasket inspection

```

The same body under Pump B gets the Pump B prefix. The representations are therefore:

| Configuration | Semantic input | BM25 input |
|---|---|---|
| A (baseline) | source body | source body |
| C (semantic context only) | Pump A prefix + source | source body |
| D (BM25 context only) | source body | Pump A prefix + source |
| E or F (both) | Pump A prefix + source | Pump A prefix + source |

The original source passage remains the same body in every case. The exact identifier map continues to read the source, title and document ID only. The prefix is not a claim that the document's body defines the pump; it is a deterministic representation of the source heading that already exists. A different configuration can choose a different channel to receive that representation.

This example also illustrates the limit of the approach. Context can disambiguate Pump A from Pump B when the bodies are identical. It cannot make a section more authoritative, more recent or more applicable than the source metadata and document-control process allow. It also cannot guarantee that a broader introduction will not become a high-scoring semantic result; the public `receipt reversal vs supplier return` case shows that the H1 introduction can be promoted by the same mechanism.

### 5.4 Why deterministic headings instead of generated summaries

The implementation uses actual headings and title metadata. This has several practical advantages for a local, reproducible retrieval system:

- **Reproducibility.** The same source, configuration and tokenizer produce the same prefix. There is no sampling temperature, prompt version or model-generated paraphrase to audit.
- **Low computational complexity.** Prefix construction and token counting are local operations on short strings. There is no generative inference pass over every passage.
- **Source traceability.** Every segment of a prefix comes from a documented title or heading path. A reviewer can inspect it directly.
- **No external inference service.** The experiment requires only the pinned embedding model and local tokenizer. It does not send source text to a hosted generation API.
- **Reduced risk of unsupported statements.** A generative summary could introduce an unsupported condition, synonym or identifier; an actual heading cannot add a factual claim that is not already in the source structure. This does not remove all risk: headings themselves can be incomplete, stale or misleading, and the experiment shows that heading terms can distort ranking and produce context-only identifier matches.

Deterministic context is therefore a narrow, auditable intervention. It is not a substitute for document classification, authority checks, task-completion evaluation or a human review of the source. It improves particular retrieval failures on the evaluated collections and creates its own trade-offs in duplicates, ranking shifts and storage.

## 6. Token-budget management

### 6.1 The actual budget policy

The pinned model's input window is 256 tokens, including two special tokens. The maximum content allowance is 254. The source passage itself must fit that content allowance; the Phase 13 chunk limit is 128 tokens, so the extra headroom is available for a prefix, but the policy does not assume a 128-token source. The semantic context budget is 48 tokens in this experiment. The BM25 channel is not subject to the embedding window, but it uses the same 48-token prefix budget for controlled comparison.

The policy is stated in the implementation as:

> Preserve the full source passage; cap the heading prefix; drop a separate document title first, then drop outermost heading levels; omit context if no level fits; semantic input must be <=254 content tokens and <=256 tokens including specials.

The prefix counts and the full input counts are computed with the actual model tokenizer. The candidate list starts with the most context and progressively removes the separate document title (when it is not already the first heading) and then the outermost heading levels. The first candidate that fits the prefix budget and the complete semantic window is used. If a smaller candidate was selected, the channel records `truncated=true`. If no candidate fits, the source is used unchanged and the channel records `omitted=true`. The source text is never shortened to make room.

The prefix format is the source segments joined by ` > ` followed by two newlines. The prefix token count does not include the model's special tokens; the semantic content and total checks are separate. This matters for a passage close to the limit: a 253-token source fits alone, but a three-token prefix pushes the content over 254 and the total over 256, so the context is omitted rather than truncating the source.

### 6.2 Measured examples

Using the actual tokenizer, the public prefixes are small:

| Prefix example | Raw prefix tokens | With special tokens | Fits 48-token budget? |
|---|---:|---:|---|
| `Larkspur Pump Service Manual > Pump A gasket inspection` | 13 | 15 | yes |
| `Larkspur Backup and Restore Runbook > Real restore` | 11 | 13 | yes |
| `Larkspur Pump Service Manual > Pump A seal replacement > Installation` | 13 | 15 | yes |
| A ten-segment hierarchy used for illustration (`... > Installation > Fastener sequence > Cross pattern > Final verification > Records and approvals`) | 33 | 35 | yes |

The public 128/0, 48-token experiment produced **zero** semantic or BM25 truncations and zero omissions across both collections. The average applied prefix was 8.43 tokens on Phase 11 and 12.31 tokens on the supplemental collection. That is a property of these heading paths and this budget, not a guarantee for deeper hierarchies or larger context budgets. The unit tests cover a hierarchy that drops levels and a 253-token source that fits alone but forces context omission once any prefix is added. The private acceptance applied context to 19,350 of 19,369 passages and recorded 19 omissions, showing that the omission path is exercised on a larger real collection.

The budget is an experimental setting, not a universal optimum. A 48-token budget leaves most of the model window available to the source on these 128-token passages; a larger budget could add more ancestor headings but also more repeated terms and more ranking noise. Phase 13 did not sweep the budget, so the paper does not claim that 48 is optimal. It reports what the implementation did and what the public and private evidence show.

### 6.3 Why not silently truncate source content

Silent source truncation would undermine the experiment and the product boundary:

- The embedding would represent a prefix of the source while the UI, labels and provenance claimed to return the full passage.
- A required procedure span could be cut off, and the system would have no way to say that it had removed the condition or completion record.
- The retrieval input would no longer be invertible against the source, making source verification and debugging harder.
- The evaluation labels use source line ranges. Truncating source content would make the procedural-completeness checks invalid or misleading.

The implementation therefore prefers fewer heading segments or no heading context. It records the decision. The cost is that a very long source passage may receive no context even when a context would be useful; that is a limitation, not a hidden behavior. The private 19 omissions are an example of the policy choosing source preservation over context coverage.

## 7. Experimental methodology

### 7.1 Environment and model

The benchmark artifact records the following environment:

- **Model:** `sentence-transformers/all-MiniLM-L6-v2`, revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`, 384 dimensions.
- **Tokenizer:** the `tokenizer.json` from that pinned model snapshot, loaded through Hugging Face Tokenizers. The direct dependency is Tokenizers 0.22.2. The model window is 256 tokens including special tokens.
- **Inference:** Candle 0.11.1, CPU float32, normalized mean-pooled embeddings. No GPU, no fine-tuning, no external inference service.
- **Serde/HTTP stack:** Axum 0.8.9, Tokio 1.54.2, hf-hub 0.4.3 (direct dependency versions in `backend/Cargo.toml`).
- **Machine:** Linux x86_64, Intel Xeon W-2135 CPU at 3.70 GHz, 12 logical CPUs, 129,221,996 KiB reported memory.
- **Toolchain:** Rust 1.100.0 (2026-11-09) and Cargo 1.100.0 (2026-11-05).
- **Mode:** `HF_HUB_OFFLINE=1`; model and dependencies were cached locally.

These values come from the `environment` and `model` objects in the committed benchmark artifact. The hardware is one acceptance machine, not a performance guarantee.

### 7.2 Retrieval configuration

- **Semantic:** normalized query and passage vectors, exact linear scan by dot product, top 10 returned for evaluation. The app's default top-K is 5; the harness uses top 10 to compute MRR@10 and top-five metrics.
- **BM25:** `k1 = 1.2`, `b = 0.75`; Unicode alphanumeric lowercase tokenization, ASCII internal hyphens preserved; no stopword removal and no stemming.
- **Hybrid:** reciprocal-rank fusion with `k = 60`, semantic and BM25 rank positions, not raw scores; exact identifier hard constraint and source-only exact identifier map.
- **Chunking:** heading-aware, 128 content tokens, zero overlap; optional pair-local tail balancing with minimum 32; base transform version `phase11-heading-aware-v1`.
- **Context:** independent semantic and BM25 policies, `heading-hierarchy` in the primary matrix, 48-token prefix budget, passage transform version `phase13-tail-balancing-context-v1`.
- **Persistence:** directory index schema 2 and semantic format 2; each configuration is built in its own temporary cache with `auto`, then loaded with `cache-only`.

### 7.3 Collections, queries and labels

The Phase 11 collection is the existing `datasets/chunking/` collection: 10 Markdown documents, 29 labeled queries, 25 answerable document and passage queries, 12 identifier-evaluated queries, no procedural annotations. Its labels and documents were not changed for Phase 13. Its source fingerprint is `sha256:e1314ab68ca09041f93a236c0f4bdee802d2b87c09b59c7174a2ebaf3bd9d05c`.

The supplemental collection is `datasets/contextual-enrichment/`: eight fictional Markdown documents, 33 labeled queries, 29 answerable document/passage queries, eight identifier-bearing queries and 15 procedurally annotated queries. The category counts are: `context_disambiguation` 9, `naturally_short` 5, `heading_identifier` 3, `tail_procedure` 3, `section_context` 2, `exact_identifier` 2, `mixed_identifier` 2, `conceptual` 2, `difficult_negative` 2, `repeated_terms` 1, `nonexistent_identifier` 1, `unrelated` 1. The dataset contains 3,640 words. Its query label hash is `0f7065a1bac0f3b2eae0b7ab976837f064bc26bba4ba00f8deb091427fc57e70`; the source fingerprint is `sha256:2c57ca8816fef0b8f72c8e6656d54039440136d10bdc7c230f3d034acb7ef026`.

Labels were written before candidate rankings were examined and frozen. Document relevance uses path-derived document IDs; passage relevance uses exact heading paths; procedural completeness uses source-line spans. The labels were not independently cross-annotated, and there is no inter-annotator agreement measure. The heading-aware candidate has a potential alignment advantage because the labels are section-based and the base chunker is heading-aware. This is a validity threat, not a hidden assumption.

The supplemental procedural annotations are defined by inclusive source line ranges. Fifteen queries have required spans; a retrieved passage is complete when its document ID matches and its line range contains every required span. The full per-query top-ten results, including procedural flags, are in the benchmark artifact. The annotations are authored for this experiment; they are not an independently validated operational gold standard.

### 7.4 Baseline reproduction

The harness runs configuration A on the Phase 11 collection and compares scalar statistics, overall/by-category metrics and individual query result lists with `benchmarks/chapter-11-chunking.json`. The historical artifact was produced before the Phase 12 change from an FNV-1a source-fingerprint string to a longer SHA-256 string. The reproduction matches every retrieval metric, passage count, per-query ranking, score within a `1e-9` tolerance and identifier outcome except:

```text
passage_statistics.semantic_index_json_bytes: 384640 != current 384687
```

The 47-byte difference is the serialized representation difference already documented in Phase 12, not a chunking or retrieval difference. The Phase 13 baseline also uses schema/version 2 for persistent storage. The historical Phase 11 artifact is preserved unchanged, and the `phase11_baseline_reproduction` object records the difference. The paper treats this as a known discrepancy, not as a successful exact match.

### 7.5 Persistent compatibility verification

Each of the 15 configurations (six primary on each of two collections plus three secondary policies) is built into a separate temporary cache and then loaded with `cache-only`. Build and load must agree on index ID, passage text, metadata, embedding bits, BM25 lengths/postings and every query result; the build path must report `built` and the load path `loaded`. The harness records the cache and query parity objects. The 15 index IDs are configuration-specific, and changing any tail/context setting produces a different compatibility identity. This is the main evidence that a persistent optimization preserves the intended retrieval behavior rather than merely returning a fast index.

### 7.6 Timing, costs and measurement conditions

The harness measures the persistent initialization stages and a warm loaded-index query pass. It runs one warm-up query per channel and one timed pass for each query; `LATENCY_REPETITIONS` is 1. It does not drop the operating-system page cache. Query medians are therefore warm loaded-index observations on the acceptance machine, not cold-filesystem or production-load measurements. Build times include model load and every stage in the persistent initialization path. "Build total" is not a pure microbenchmark of one library function. The public peak-RSS values are process high-water marks at that point in the harness, not an isolated per-index allocation.

The private acceptance was a separate exploratory session. Two server processes (A and F) were started against the same read-only source and separate caches, queried after the cold build, stopped, restarted with `cache-only`, and queried again. Its build times were observed while both servers were building on the same machine, so they are not a controlled speed comparison. The private query medians and cold/warm parity are reported, but the private experiment is not independently reproducible by public readers.

### 7.7 Controls and variables

| Factor | Held constant | Changed in the primary matrix |
|---|---|---|
| Source documents and labels | Both public collections unchanged | No |
| Model, tokenizer and dimensions | Pinned MiniLM revision | No |
| Semantic and BM25 algorithms | Ranking code and tokenizer | No |
| BM25 parameters | `k1 = 1.2`, `b = 0.75` | No |
| RRF constant | 60 | No |
| Base chunking | Heading 128/0 | No |
| Tail balancing | Disabled in A, C, D, E; enabled in B, F | Yes: even/odd matrix |
| Semantic context | Disabled in A, B, D; heading hierarchy in C, E, F | Yes |
| BM25 context | Disabled in A, B, C; heading hierarchy in D, E, F | Yes |
| Context budget | 48 tokens | No |
| Timing method | Warm loaded index, one pass | No |

The secondary comparison changes the context policy in both channels while disabling tail balancing. The title-plus-hierarchy policy is expected to match the full-hierarchy policy when the document title is the H1; the public documents satisfy that condition.

### 7.8 Public versus private evidence

The public experiments use only the two public collections and are reproducible from the repository and model cache. The private acceptance uses a read-only third-party documentation tree that is not redistributed. Its committed file contains only counts, hashes, ranks, sparse retrieval scores, timings and booleans; it omits query text, source text, document titles, filenames, relative paths and the private root. The private evidence is exploratory: six historical category queries, two identifier checks, no labels and no public reproduction. It was used to check whether the public findings were plausible on a larger tree; it was not used to select or tune F. The separate public benchmark and the private acceptance should not be conflated.

## 8. Experimental configurations

### 8.1 Primary matrix

All primary configurations use the same heading-aware 128/0 base and the same pinned model and algorithms. A-F are the complete primary comparison:

| Configuration | Tail balancing | Semantic context | BM25 context |
|---|---|---|---|
| A | Disabled | Disabled | Disabled |
| B | Enabled (minimum 32) | Disabled | Disabled |
| C | Disabled | Heading hierarchy (48-token budget) | Disabled |
| D | Disabled | Disabled | Heading hierarchy (48-token budget) |
| E | Disabled | Heading hierarchy (48-token budget) | Heading hierarchy (48-token budget) |
| F | Enabled (minimum 32) | Heading hierarchy (48-token budget) | Heading hierarchy (48-token budget) |

The configuration definitions were verified against `configurations.primary` in the committed artifact. F is the combined candidate; it is not the default. The directory baseline remains A, and the synthetic demonstration remains fixed 128/16 with no transforms.

### 8.2 Secondary context-policy comparison

The secondary experiments use both channels with tail balancing disabled, heading 128/0 and a 48-token budget:

| Policy | Semantic policy | BM25 policy | Tail balancing |
|---|---|---|---|
| `S-current-heading` | current section heading | current section heading | disabled |
| `S-heading-hierarchy` | full heading hierarchy | full heading hierarchy | disabled |
| `S-title-heading-hierarchy` | title plus full hierarchy | title plus full hierarchy | disabled |

The secondary comparison answers whether the more expensive full hierarchy is justified relative to the current heading alone. It changes both channels together, so it cannot separate the semantic and lexical policy effects by itself; the primary C/D series provide channel-specific context comparisons. The title-plus-hierarchy policy is de-duplicated when the title is already the first heading. In this collection every document's H1 is its title, so its semantic/BM25 inputs and retrieval results are identical to the full-hierarchy policy. The persisted manifest still records the different policy name; the secondary storage differs by 20 bytes for that reason.

### 8.3 Why independent semantic and BM25 settings are necessary

Semantic and lexical retrieval have different failure modes. Semantic embeddings can bridge vocabulary gaps but may promote a broad introduction or an adjacent section. BM25 can reward repeated heading terms and document length. The public C versus D comparison shows that a context setting that helps one channel need not affect the other: C's semantic context changes only the semantic input, while D's BM25 context changes only the BM25 input. E adds both; the semantic and BM25 results remain those of C and D respectively. This separation is not a claim that the two channels should be tuned independently by default; it is an experimental design that lets the data show whether they behave differently.

### 8.4 What the matrix isolates and what it cannot

The useful contrasts are:

- **B versus A:** tail balancing only.
- **C versus A:** semantic heading context only.
- **D versus A:** BM25 heading context only.
- **E versus C:** add BM25 context to a semantic-context system; semantic inputs should not change.
- **E versus D:** add semantic context to a BM25-context system; BM25 inputs should not change.
- **F versus E:** add tail balancing to a both-context system.
- **F versus A:** all three optional features.

The full factorial of tail balancing × semantic context × BM25 context has eight cells. The primary matrix contains six. It does not include "tail + semantic only" or "tail + BM25 only", and it cannot fully isolate a three-way interaction. The contrast F versus E measures tail under both-context conditions; B versus A measures tail under no-context conditions. Their differences are already informative: B's hybrid MRR gain is tiny (0.0006), while F's gain over E is larger (0.0276); B's semantic MRR change is positive (+0.0057) while F's change over E is negative (−0.0155). That suggests a context-dependent tail effect, but the missing cells prevent assigning the interaction to one channel. The secondary comparison also does not cross policies with tail balancing. These are design limits, not results.

### 8.5 Why the default was not changed

The application default is part of the product and tutorial, not a free parameter for the experiment. A default change would affect the synthetic demonstration, the stored indexes, the frontend and every reader's first experience. The Phase 13 evidence is small and shows a semantic-versus-hybrid trade-off. The proper conclusion is to keep A as the default and present F, E and C as experimental choices for a workload-specific evaluation. The recommendation matrix in section 19 makes that operational.

## 9. Controlled experimental results

This section reports the committed measurements. The full per-query top-ten results are in [`benchmarks/chapter-13-contextual-enrichment.json`](../../benchmarks/chapter-13-contextual-enrichment.json); the tables below preserve the overall document and passage metrics, including Recall@1, Recall@3, Recall@5 and MRR@10 for each method. The Phase 11 tables are a reproduction check, not a new label set. The supplemental tables are the primary Phase 13 experiment. The secondary tables are the policy comparison. The paper reports all cells, including the unfavorable ones.

### 9.1 Phase 11 reproduction

The Phase 11 collection has 10 documents, 29 labeled queries, 25 answerable document and passage queries, and no procedural annotations. The tables are the primary A-F metrics on the unchanged collection.

**Table 9.1 — Semantic, Phase 11**

| Config | Doc R@1 | Doc R@3 | Doc R@5 | Doc MRR | Passage R@1 | Passage R@3 | Passage R@5 | Passage MRR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A | 1.000 | 1.000 | 1.000 | 1.000 | 0.910 | 0.950 | 0.980 | 0.973 |
| B | 1.000 | 1.000 | 1.000 | 1.000 | 0.910 | 0.950 | 0.980 | 0.973 |
| C | 0.960 | 1.000 | 1.000 | 0.980 | 0.910 | 0.980 | 0.990 | 0.980 |
| D | 1.000 | 1.000 | 1.000 | 1.000 | 0.910 | 0.950 | 0.980 | 0.973 |
| E | 0.960 | 1.000 | 1.000 | 0.980 | 0.910 | 0.980 | 0.990 | 0.980 |
| F | 0.960 | 1.000 | 1.000 | 0.980 | 0.910 | 0.980 | 0.990 | 0.980 |

**Table 9.2 — BM25, Phase 11**

| Config | Doc R@1 | Doc R@3 | Doc R@5 | Doc MRR | Passage R@1 | Passage R@3 | Passage R@5 | Passage MRR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A | 0.960 | 1.000 | 1.000 | 0.980 | 0.820 | 0.960 | 0.970 | 0.903 |
| B | 0.920 | 1.000 | 1.000 | 0.960 | 0.820 | 0.960 | 0.970 | 0.901 |
| C | 0.960 | 1.000 | 1.000 | 0.980 | 0.820 | 0.960 | 0.970 | 0.903 |
| D | 1.000 | 1.000 | 1.000 | 1.000 | 0.870 | 0.970 | 0.970 | 0.953 |
| E | 1.000 | 1.000 | 1.000 | 1.000 | 0.870 | 0.970 | 0.970 | 0.953 |
| F | 1.000 | 1.000 | 1.000 | 1.000 | 0.870 | 0.970 | 0.970 | 0.953 |

**Table 9.3 — Hybrid, Phase 11**

| Config | Doc R@1 | Doc R@3 | Doc R@5 | Doc MRR | Passage R@1 | Passage R@3 | Passage R@5 | Passage MRR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A | 1.000 | 1.000 | 1.000 | 1.000 | 0.870 | 0.970 | 0.980 | 0.960 |
| B | 1.000 | 1.000 | 1.000 | 1.000 | 0.870 | 0.970 | 0.980 | 0.960 |
| C | 1.000 | 1.000 | 1.000 | 1.000 | 0.910 | 0.980 | 0.980 | 0.980 |
| D | 1.000 | 1.000 | 1.000 | 1.000 | 0.910 | 0.980 | 0.980 | 0.980 |
| E | 1.000 | 1.000 | 1.000 | 1.000 | 0.950 | 0.980 | 0.980 | 1.000 |
| F | 1.000 | 1.000 | 1.000 | 1.000 | 0.950 | 0.980 | 0.980 | 1.000 |

The Phase 11 effects are small and not uniformly positive. BM25 context raises BM25 passage MRR from 0.903 to 0.953 and hybrid passage MRR from 0.960 to 1.000 for E/F; semantic context raises semantic passage MRR from 0.973 to 0.980 and hybrid passage MRR to 1.000. Semantic document Recall@1 falls from 1.000 to 0.960 for C, E and F because a relevant document moves behind another result while staying in the top five. B slightly lowers BM25 passage MRR from 0.903 to 0.901. The Phase 11 labels do not include procedural spans, so there is no procedural table for this collection.

### 9.2 Supplemental primary retrieval

The supplemental collection has 33 queries, 29 answerable document and passage queries, eight identifier-bearing queries and 15 procedural queries. The tables are the full A-F primary results.

**Table 9.4 — Semantic, supplemental**

| Config | Doc R@1 | Doc R@3 | Doc R@5 | Doc MRR | Passage R@1 | Passage R@3 | Passage R@5 | Passage MRR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A | 0.897 | 1.000 | 1.000 | 0.943 | 0.534 | 0.862 | 0.931 | 0.714 |
| B | 0.897 | 1.000 | 1.000 | 0.943 | 0.534 | 0.862 | 0.931 | 0.720 |
| C | 0.931 | 1.000 | 1.000 | 0.954 | 0.672 | 0.879 | 1.000 | 0.804 |
| D | 0.897 | 1.000 | 1.000 | 0.943 | 0.534 | 0.862 | 0.931 | 0.714 |
| E | 0.931 | 1.000 | 1.000 | 0.954 | 0.672 | 0.879 | 1.000 | 0.804 |
| F | 0.931 | 1.000 | 1.000 | 0.954 | 0.638 | 0.879 | 1.000 | 0.789 |

**Table 9.5 — BM25, supplemental**

| Config | Doc R@1 | Doc R@3 | Doc R@5 | Doc MRR | Passage R@1 | Passage R@3 | Passage R@5 | Passage MRR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A | 0.828 | 0.966 | 0.966 | 0.885 | 0.707 | 0.862 | 0.897 | 0.798 |
| B | 0.793 | 0.966 | 0.966 | 0.862 | 0.707 | 0.828 | 0.897 | 0.789 |
| C | 0.828 | 0.966 | 0.966 | 0.885 | 0.707 | 0.862 | 0.897 | 0.798 |
| D | 0.897 | 1.000 | 1.000 | 0.943 | 0.793 | 0.966 | 1.000 | 0.899 |
| E | 0.897 | 1.000 | 1.000 | 0.943 | 0.793 | 0.966 | 1.000 | 0.899 |
| F | 0.897 | 1.000 | 1.000 | 0.943 | 0.793 | 0.966 | 1.000 | 0.899 |

**Table 9.6 — Hybrid, supplemental**

| Config | Doc R@1 | Doc R@3 | Doc R@5 | Doc MRR | Passage R@1 | Passage R@3 | Passage R@5 | Passage MRR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A | 0.862 | 0.966 | 0.966 | 0.914 | 0.569 | 0.862 | 0.897 | 0.724 |
| B | 0.862 | 0.966 | 0.966 | 0.914 | 0.569 | 0.862 | 0.897 | 0.724 |
| C | 0.966 | 0.966 | 0.966 | 0.966 | 0.724 | 0.897 | 0.897 | 0.810 |
| D | 0.897 | 0.966 | 0.966 | 0.931 | 0.638 | 0.931 | 0.966 | 0.784 |
| E | 0.966 | 0.966 | 0.966 | 0.966 | 0.724 | 0.897 | 0.966 | 0.814 |
| F | 0.966 | 0.966 | 0.966 | 0.966 | 0.759 | 0.931 | 0.966 | 0.842 |

The strongest semantic configuration is C/E, with passage MRR 0.804; the strongest hybrid configuration is F, with 0.842. F has the best hybrid passage Recall@1 (0.759) and the best hybrid procedural completeness. B alone changes semantic MRR by +0.006 but lowers BM25 MRR by −0.009; its hybrid MRR is essentially unchanged (0.724 versus 0.724). The common phrase "F improves all metrics" would be false: F has lower semantic passage MRR than C/E.

![Passage MRR by configuration on the supplemental collection](charts/fig-04-3-retrieval-quality.svg)

### 9.3 Secondary context-policy comparison

The secondary comparison uses both channels, tail balancing disabled, and the same 48-token budget. S-current-heading, S-heading-hierarchy and S-title-heading-hierarchy are the three policies.

**Table 9.7 — Semantic, secondary policies**

| Policy | Doc R@1 | Doc R@3 | Doc R@5 | Doc MRR | Passage R@1 | Passage R@3 | Passage R@5 | Passage MRR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| S-current-heading | 0.931 | 0.966 | 0.966 | 0.943 | 0.672 | 0.897 | 0.931 | 0.789 |
| S-heading-hierarchy | 0.931 | 1.000 | 1.000 | 0.954 | 0.672 | 0.879 | 1.000 | 0.804 |
| S-title-heading-hierarchy | 0.931 | 1.000 | 1.000 | 0.954 | 0.672 | 0.879 | 1.000 | 0.804 |

**Table 9.8 — BM25, secondary policies**

| Policy | Doc R@1 | Doc R@3 | Doc R@5 | Doc MRR | Passage R@1 | Passage R@3 | Passage R@5 | Passage MRR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| S-current-heading | 0.862 | 0.966 | 0.966 | 0.908 | 0.741 | 0.862 | 0.862 | 0.820 |
| S-heading-hierarchy | 0.897 | 1.000 | 1.000 | 0.943 | 0.793 | 0.966 | 1.000 | 0.899 |
| S-title-heading-hierarchy | 0.897 | 1.000 | 1.000 | 0.943 | 0.793 | 0.966 | 1.000 | 0.899 |

**Table 9.9 — Hybrid, secondary policies**

| Policy | Doc R@1 | Doc R@3 | Doc R@5 | Doc MRR | Passage R@1 | Passage R@3 | Passage R@5 | Passage MRR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| S-current-heading | 0.966 | 0.966 | 0.966 | 0.966 | 0.741 | 0.828 | 0.931 | 0.817 |
| S-heading-hierarchy | 0.966 | 0.966 | 0.966 | 0.966 | 0.724 | 0.897 | 0.966 | 0.814 |
| S-title-heading-hierarchy | 0.966 | 0.966 | 0.966 | 0.966 | 0.724 | 0.897 | 0.966 | 0.814 |

The full hierarchy improves semantic and BM25 retrieval over the current heading alone. It is slightly lower on hybrid MRR in this run (0.814 versus 0.817). The title-plus-hierarchy policy produces exactly the same retrieval inputs and results as the full hierarchy because every supplemental document's H1 is its title; its persisted manifest is 20 bytes larger because the policy name is longer. The secondary comparison therefore supports the full hierarchy for semantic and BM25, but it does not independently demonstrate an advantage for title-plus-hierarchy on this collection. A plain-text or title-not-H1 collection would be needed to test that distinction.

### 9.4 Passage-length distributions

**Table 9.10 — Passage counts and lengths**

| Collection | Config | Passages | Min | P05 | Median | Mean | P95 | Max | <8 | <16 | <32 | Tail-balanced spans |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Phase 11 | A | 69 | 23 | 30 | 84 | 83.06 | 126 | 128 | 0 | 0 | 5 | 0 |
| Phase 11 | B | 69 | 32 | 40 | 77 | 83.06 | 122 | 128 | 0 | 0 | 0 | 10 |
| Phase 11 | C | 69 | 23 | 30 | 84 | 83.06 | 126 | 128 | 0 | 0 | 5 | 0 |
| Phase 11 | D | 69 | 23 | 30 | 84 | 83.06 | 126 | 128 | 0 | 0 | 5 | 0 |
| Phase 11 | E | 69 | 23 | 30 | 84 | 83.06 | 126 | 128 | 0 | 0 | 5 | 0 |
| Phase 11 | F | 69 | 32 | 40 | 77 | 83.06 | 122 | 128 | 0 | 0 | 0 | 10 |
| Supplemental | A | 68 | 6 | 12 | 54 | 64.03 | 127 | 128 | 1 | 8 | 16 | 0 |
| Supplemental | B | 68 | 9 | 12 | 54 | 64.03 | 126 | 128 | 0 | 7 | 13 | 6 |
| Supplemental | C | 68 | 6 | 12 | 54 | 64.03 | 127 | 128 | 1 | 8 | 16 | 0 |
| Supplemental | D | 68 | 6 | 12 | 54 | 64.03 | 127 | 128 | 1 | 8 | 16 | 0 |
| Supplemental | E | 68 | 6 | 12 | 54 | 64.03 | 127 | 128 | 1 | 8 | 16 | 0 |
| Supplemental | F | 68 | 9 | 12 | 54 | 64.03 | 126 | 128 | 0 | 7 | 13 | 6 |

Passage count is invariant across all configurations. Context does not change any length statistic. Tail balancing changes the lower tail and the minimum and marks both affected spans in each adjusted pair. The naturally short sections remain one passage; the minimum for B/F is 9 because the shortest section that is not adjusted is the six-token Real restore tail, which becomes part of a 67/67 pair, while other naturally short sections are larger. The B/F distribution includes the inter-piece separator in the paired passages.

### 9.5 Procedural completeness

**Table 9.11 — Procedural completeness on the 15 annotated supplemental queries**

| Config | Sem top1 | Sem top5 | Sem pMRR | BM25 top1 | BM25 top5 | BM25 pMRR | Hybrid top1 | Hybrid top5 | Hybrid pMRR |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| A | 0.333 | 0.733 | 0.532 | 0.600 | 0.800 | 0.689 | 0.400 | 0.800 | 0.578 |
| B | 0.333 | 0.933 | 0.632 | 0.667 | 0.933 | 0.789 | 0.467 | 1.000 | 0.700 |
| C | 0.533 | 0.800 | 0.636 | 0.600 | 0.800 | 0.689 | 0.600 | 0.800 | 0.689 |
| D | 0.333 | 0.733 | 0.532 | 0.600 | 0.800 | 0.700 | 0.400 | 0.800 | 0.578 |
| E | 0.533 | 0.800 | 0.636 | 0.600 | 0.800 | 0.700 | 0.600 | 0.800 | 0.689 |
| F | 0.667 | 1.000 | 0.806 | 0.733 | 0.933 | 0.844 | 0.733 | 1.000 | 0.856 |

The hybrid top-five rate rises from 0.800 to 1.000. B alone already reaches 1.000, so the hybrid top-five improvement is primarily a tail-balancing effect in this matrix; context raises the top-one rates and improves semantic/BM25 completeness. F combines both. The semantic top-five rate rises from 0.733 to 1.000; the BM25 top-five rate rises from 0.800 to 0.933. The procedural MRR values are means over the 15 queries, with a zero when no complete passage appears. These numbers use the project's span annotations and are not an independent validation of operational usefulness.

![Procedural completeness in the top five](charts/fig-04-4-procedural-completeness.svg)

### 9.6 Exact identifiers and context-only matches

**Table 9.12 — Hybrid identifier summary**

| Collection | Config | Accuracy | FP | FN | Heading-only correct | Hybrid id outside sections |
|---|---|---:|---:|---:|---:|---:|
| Phase 11 | A | 1.000 | 0 | 0 | 0/0 | 0 |
| Phase 11 | B | 1.000 | 0 | 0 | 0/0 | 0 |
| Phase 11 | C | 1.000 | 0 | 0 | 0/0 | 0 |
| Phase 11 | D | 1.000 | 0 | 0 | 0/0 | 0 |
| Phase 11 | E | 1.000 | 0 | 0 | 0/0 | 0 |
| Phase 11 | F | 1.000 | 0 | 0 | 0/0 | 0 |
| Supplemental | A | 1.000 | 0 | 0 | 1/1 | 1 |
| Supplemental | B | 1.000 | 0 | 0 | 1/1 | 1 |
| Supplemental | C | 1.000 | 0 | 0 | 1/1 | 1 |
| Supplemental | D | 1.000 | 0 | 0 | 1/1 | 1 |
| Supplemental | E | 1.000 | 0 | 0 | 1/1 | 1 |
| Supplemental | F | 1.000 | 0 | 0 | 1/1 | 1 |

The accuracy denominator is the set of present, absent and heading-only identifier expectations: 12 queries on Phase 11 and 8 on the supplemental collection. The 25 supplemental `none` queries are checked for unexpected detections but are not part of that accuracy ratio; the artifact records zero unexpected detections. `FP` and `FN` are false positives and false negatives. The one source-bearing hybrid identifier result outside a labeled section in the supplemental collection is the mixed `PMP-101` case; it does not change the identifier accuracy because the identifier was found in source evidence, but it does show that exact identifier correctness is not the same as section-level provenance.

**Table 9.13 — Context-only identifier results in the supplemental collection**

| Config | Semantic results | Semantic queries | Semantic outside relevant sections | BM25 results | BM25 queries | BM25 outside | Hybrid results | Hybrid outside |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A | 0 | 0 | 0 | 0 | 0 | 1 | 0 | 1 |
| B | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 1 |
| C | 5 | 3 | 1 | 0 | 0 | 1 | 0 | 1 |
| D | 0 | 0 | 0 | 5 | 3 | 1 | 0 | 1 |
| E | 5 | 3 | 1 | 5 | 3 | 1 | 0 | 1 |
| F | 5 | 3 | 1 | 5 | 3 | 1 | 0 | 1 |

The outside columns count all identifier-bearing results outside the labeled sections, not only context-only results. Semantic has 0 outside for A and D and 1 for B, C, E and F; BM25 and hybrid have 1 outside in every configuration. The `PMP-101` mixed-identifier case is the source-bearing example. The first context-only example is `head-01:semantic`. `VLV-310` occurs only in the heading-only parent `## Valve A isolation — VLV-310`; context configurations can carry it into semantic and BM25 retrieval inputs, while exact hybrid reports `found=false`. `RCV-204` is a public mixed-identifier example where the identifier is in body text; `ZX-900` is the missing-identifier example. Phase 11 produced no context-only identifier results because its identifier set does not include a heading-only case of this kind. This is a collection-specific result, not a claim that exact identifier retrieval is perfect for arbitrary documents: the map is source-only by design, and a heading-only identifier is deliberately treated as not source evidence.

### 9.7 Duplicate-document results

**Table 9.14 — Duplicate-document mean in the top five, and hybrid unique relevant documents**

| Collection | Config | Semantic | BM25 | Hybrid | Hybrid unique relevant |
|---|---|---:|---:|---:|---:|
| Phase 11 | A | 2.517 | 1.517 | 1.759 | 1.000 |
| Phase 11 | B | 2.517 | 1.621 | 1.759 | 1.000 |
| Phase 11 | C | 2.931 | 1.517 | 1.724 | 1.000 |
| Phase 11 | D | 2.517 | 1.759 | 1.793 | 1.000 |
| Phase 11 | E | 2.931 | 1.759 | 1.828 | 1.000 |
| Phase 11 | F | 2.897 | 1.897 | 1.897 | 1.000 |
| Supplemental | A | 2.667 | 1.939 | 2.152 | 0.966 |
| Supplemental | B | 2.727 | 1.879 | 2.091 | 0.966 |
| Supplemental | C | 3.061 | 1.939 | 2.182 | 0.966 |
| Supplemental | D | 2.667 | 2.303 | 2.303 | 0.966 |
| Supplemental | E | 3.061 | 2.303 | 2.394 | 0.966 |
| Supplemental | F | 3.152 | 2.303 | 2.394 | 0.966 |

The duplicate mean is measured over all queries in the collection. On the supplemental collection, the hybrid mean rises from 2.152 to 2.394; the semantic mean rises from 2.667 to 3.152; the BM25 mean rises from 1.939 to 2.303. The hybrid unique-relevant-document mean does not improve (0.966), so the extra occurrences did not produce more distinct relevant documents in the top five. Tail balancing alone slightly lowers the hybrid duplicate mean (2.152 to 2.091) while context-bearing configurations raise it. The duplicate effect is therefore associated with context, not with the boundary rebalancing alone. Section 15 examines whether those extra occurrences look complementary or redundant at the query level.

### 9.8 Contextual token and BM25 overhead

**Table 9.15 — Context application, prefix tokens and omission/truncation**

| Collection | Config | Sem applied | BM25 applied | Avg sem prefix | Avg BM25 prefix | Sem omit | Sem trunc | BM25 omit | BM25 trunc |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Phase 11 | A | 0 | 0 | 0.00 | 0.00 | 0 | 0 | 0 | 0 |
| Phase 11 | B | 0 | 0 | 0.00 | 0.00 | 0 | 0 | 0 | 0 |
| Phase 11 | C | 69 | 0 | 8.43 | 0.00 | 0 | 0 | 0 | 0 |
| Phase 11 | D | 0 | 69 | 0.00 | 8.43 | 0 | 0 | 0 | 0 |
| Phase 11 | E | 69 | 69 | 8.43 | 8.43 | 0 | 0 | 0 | 0 |
| Phase 11 | F | 69 | 69 | 8.43 | 8.43 | 0 | 0 | 0 | 0 |
| Supplemental | A | 0 | 0 | 0.00 | 0.00 | 0 | 0 | 0 | 0 |
| Supplemental | B | 0 | 0 | 0.00 | 0.00 | 0 | 0 | 0 | 0 |
| Supplemental | C | 68 | 0 | 12.31 | 0.00 | 0 | 0 | 0 | 0 |
| Supplemental | D | 0 | 68 | 0.00 | 12.31 | 0 | 0 | 0 | 0 |
| Supplemental | E | 68 | 68 | 12.31 | 12.31 | 0 | 0 | 0 | 0 |
| Supplemental | F | 68 | 68 | 12.31 | 12.31 | 0 | 0 | 0 | 0 |

The average prefix is over passages that received context; it is zero when the channel has no context. The public runs had no semantic or BM25 omission or truncation at the selected 48-token budget. The average applied prefix is 8.43 tokens on Phase 11 and 12.31 on the supplemental collection. Context is applied to every passage when enabled in these runs.

**Table 9.16 — Embedding input, lexical structure, semantic JSON estimate and persisted cache**

| Collection | Config | Embedding input tokens | BM25 terms | BM25 unique | BM25 avg length | Sem JSON bytes | Persisted bytes |
|---|---|---:|---:|---:|---:|---:|---:|
| Phase 11 | A | 5,869 | 4,129 | 960 | 59.84 | 384,687 | 295,711 |
| Phase 11 | B | 5,869 | 4,129 | 960 | 59.84 | 384,950 | 296,206 |
| Phase 11 | C | 6,451 | 4,129 | 960 | 59.84 | 441,465 | 352,364 |
| Phase 11 | D | 5,869 | 4,545 | 965 | 65.87 | 440,778 | 356,259 |
| Phase 11 | E | 6,451 | 4,545 | 965 | 65.87 | 479,874 | 395,229 |
| Phase 11 | F | 6,451 | 4,545 | 965 | 65.87 | 480,035 | 395,626 |
| Supplemental | A | 4,490 | 3,549 | 619 | 52.19 | 371,873 | 258,590 |
| Supplemental | B | 4,490 | 3,549 | 619 | 52.19 | 372,031 | 259,357 |
| Supplemental | C | 5,327 | 3,549 | 619 | 52.19 | 422,028 | 308,771 |
| Supplemental | D | 4,490 | 4,043 | 621 | 59.46 | 421,507 | 314,632 |
| Supplemental | E | 5,327 | 4,043 | 621 | 59.46 | 454,268 | 347,418 |
| Supplemental | F | 5,327 | 4,043 | 621 | 59.46 | 454,407 | 348,006 |

F increases embedding input tokens from 5,869 to 6,451 on Phase 11 (+9.9%) and from 4,490 to 5,327 on the supplemental collection (+18.6%). It increases the semantic-index JSON estimate by 95,348 bytes and 82,534 bytes, and the persisted cache by 99,915 bytes and 89,416 bytes. The BM25 terms rise from 4,129 to 4,545 (+10.1%) and from 3,549 to 4,043 (+13.9%); the unique-term counts rise by five and two, and average BM25 length rises from 59.84 to 65.87 and from 52.19 to 59.46. The "semantic JSON bytes" and "persisted bytes" are different measurements; the next section separates the storage components.

### 9.9 Build time, warm startup and query latency

**Table 9.17 — Build-stage timings and warm startup (milliseconds)**

| Collection | Config | Passage gen | Embedding | BM25 | Hybrid | Persistence | Build total | Warm startup |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Phase 11 | A | 90.0 | 3,486.8 | 2.4 | 0.3 | 5.0 | 3,704.6 | 104.5 |
| Phase 11 | B | 96.1 | 3,584.5 | 2.2 | 0.5 | 7.4 | 3,795.9 | 107.6 |
| Phase 11 | C | 117.0 | 3,800.8 | 2.6 | 0.5 | 7.4 | 4,006.1 | 104.3 |
| Phase 11 | D | 121.7 | 3,748.1 | 2.3 | 0.5 | 7.8 | 3,956.1 | 104.4 |
| Phase 11 | E | 135.1 | 3,997.3 | 1.5 | 0.3 | 7.1 | 4,218.6 | 102.7 |
| Phase 11 | F | 137.4 | 4,003.9 | 1.6 | 0.3 | 6.5 | 4,224.6 | 102.7 |
| Supplemental | A | 79.5 | 3,765.9 | 2.2 | 0.7 | 6.7 | 3,930.1 | 104.6 |
| Supplemental | B | 77.1 | 2,887.3 | 1.8 | 0.4 | 6.0 | 3,046.0 | 90.4 |
| Supplemental | C | 93.3 | 3,225.7 | 1.3 | 0.3 | 5.7 | 3,406.0 | 90.5 |
| Supplemental | D | 93.1 | 2,898.1 | 4.5 | 1.0 | 12.8 | 3,088.0 | 92.2 |
| Supplemental | E | 113.6 | 3,235.7 | 1.8 | 0.3 | 6.3 | 3,437.8 | 92.0 |
| Supplemental | F | 112.2 | 3,228.3 | 2.1 | 0.3 | 6.6 | 3,428.6 | 90.7 |

**Table 9.18 — Query medians and process peak RSS**

| Collection | Config | Semantic query | BM25 query | Hybrid query | Peak RSS KiB |
|---|---|---:|---:|---:|---:|
| Phase 11 | A | 71.26 | 0.044 | 70.25 | 298,152 |
| Phase 11 | B | 71.49 | 0.044 | 72.76 | 299,172 |
| Phase 11 | C | 71.93 | 0.039 | 73.34 | 301,216 |
| Phase 11 | D | 67.50 | 0.043 | 67.25 | 301,244 |
| Phase 11 | E | 74.37 | 0.045 | 74.12 | 303,032 |
| Phase 11 | F | 70.17 | 0.043 | 72.03 | 303,080 |
| Supplemental | A | 70.04 | 0.048 | 74.68 | 303,316 |
| Supplemental | B | 72.45 | 0.049 | 70.73 | 314,248 |
| Supplemental | C | 75.97 | 0.046 | 67.05 | 322,672 |
| Supplemental | D | 72.31 | 0.052 | 68.83 | 322,692 |
| Supplemental | E | 72.30 | 0.048 | 72.90 | 322,980 |
| Supplemental | F | 74.25 | 0.048 | 75.17 | 322,980 |

The build times are noisy. The supplemental A build is 3,930.1 ms while F is 3,428.6 ms despite F's larger token count; the Phase 11 F build is slower than A (4,224.6 versus 3,704.6 ms). Embedding generation dominates every build. The harness does not drop the OS page cache; the warm startup values are dominated by model loading and are similar across configurations. Query medians are similar across configurations because the query embedding and ranking code are unchanged; F is not a query-time optimization. The public process peak rises from 303,316 KiB to 322,980 KiB on the supplemental collection (+6.5%) and from 298,152 to 303,080 KiB on Phase 11 (+1.7%). The overall process high-water mark was 323,628 KiB. These are single-run observations, not throughput claims.

### 9.10 Baseline reproduction and cache/query parity

The Phase 11 baseline reproduction matches all retrieval metrics, passage counts, query rankings, scores within `1e-9` and identifier outcomes. The only difference is the 47-byte `semantic_index_json_bytes` representation difference documented in section 7.4. The historical Phase 11 artifact is unchanged.

The harness builds and reloads 15 persistent indexes. For each, the built and loaded index IDs match; passage text, metadata, embeddings, BM25 lengths/postings and every semantic/BM25/hybrid query result match; the build reports `built`, the reload reports `loaded`; and source identity, schema, model, chunking, tail and context configuration match the expected compatibility object. The public index IDs for baseline and combined configurations are in section 17. This is a real persistent round trip, not a serialization-only test. The private acceptance also reports cold/warm query, identifier and identity parity true for both A and F.

### 9.11 Summary of the controlled results

The controlled results support several distinct conclusions rather than one headline:

- Semantic context (C/E) is the strongest semantic-only intervention on the supplemental collection; it raises passage MRR from 0.714 to 0.804.
- BM25 context (D/E/F) raises BM25 passage MRR from 0.798 to 0.899 and increases repeated heading terms.
- The combined candidate F has the strongest hybrid passage MRR (0.842), hybrid top-1 passage recall (0.759) and hybrid procedural completeness (1.000).
- F is not the best semantic configuration; its semantic MRR is 0.789, below C/E's 0.804.
- Tail balancing alone improves procedural completeness and some hybrid rankings, but slightly lowers BM25 MRR on both collections.
- Context increases duplicate-document occurrences; the unique-relevant-document mean does not improve.
- Exact identifier accuracy stays 1.000 under explicit source grounding, while context-only matches appear in semantic and BM25 channels and never become exact hybrid matches.
- F's extra input tokens and storage are real and measurable, but embedding dimensions and passage counts are unchanged.

## 10. Principal retrieval findings

The headline comparison requested for this study is the supplemental A versus F result:

| Metric | Baseline A | Combined F |
|---|---:|---:|
| Semantic passage MRR | 0.714 | 0.789 |
| BM25 passage MRR | 0.798 | 0.899 |
| Hybrid passage MRR | 0.724 | 0.842 |
| Hybrid procedural top-5 | 0.800 | 1.000 |

The absolute changes are 0.074 for semantic MRR, 0.102 for BM25 MRR, 0.118 for hybrid MRR and 0.200 for hybrid procedural top-five. The approximate relative changes quoted in the study summary are 10.5%, 12.7%, 16.3% and 25.0%, calculated from the three-decimal display values. Recomputing from the unrounded artifact values gives the following:

| Metric | A (unrounded) | F (unrounded) | Absolute | Relative (unrounded) | Relative from three-decimal summary |
|---|---:|---:|---:|---:|---:|
| Semantic passage MRR | 0.714122 | 0.788506 | 0.074384 | 10.42% | 10.5% |
| BM25 passage MRR | 0.797701 | 0.899425 | 0.101724 | 12.75% | 12.7% |
| Hybrid passage MRR | 0.723851 | 0.841954 | 0.118103 | 16.32% | 16.3% |
| Hybrid procedural top-5 | 0.800000 | 1.000000 | 0.200000 | 25.00% | 25.0% |

The difference between the last two columns is a rounding effect, not a data discrepancy. At one decimal place, the unrounded semantic change would be 10.4% and the unrounded BM25 change would be 12.8%; the summary's 10.5% and 12.7% come from the rounded 0.714/0.789 and 0.798/0.899 values. The paper reports both so that readers can trace the arithmetic. These are relative changes on this collection, not universal expected improvements.

The Phase 11 reproduction is weaker and mixed. F's hybrid passage MRR rises from 0.960 to 1.000 and BM25 passage MRR from 0.903 to 0.953. Semantic passage MRR rises from 0.973 to 0.980, but semantic document Recall@1 falls from 1.000 to 0.960. F is not uniformly better even on the collection used to design the base chunker. B alone slightly reduces BM25 passage MRR on both collections (0.903 to 0.901 and 0.798 to 0.789). The hybrid improvement is largest for F on the supplemental collection, but the evidence also contains clear method-specific regressions.

The 29-query supplemental denominator and the 33-query total mean that four queries without labeled relevant sections do not enter recall/MRR. The supplement includes difficult negatives, an unrelated query and a nonexistent identifier; their identifier and retrieval behavior is reported separately. The per-query top-ten results and context-only identifier records are in the artifact. This is not a significance study: the paper reports no p-values, confidence intervals or repeated-trial variance because the harness records one deterministic ranking run per configuration. A different sample, model, budget or label set could change the magnitudes.

## 11. The semantic-versus-hybrid trade-off

### 11.1 The aggregate finding

C and E have the strongest semantic passage MRR on the supplemental collection at 0.804. F has 0.789. At the same time F has the strongest hybrid passage MRR at 0.842, compared with E's 0.814, C's 0.810 and D's 0.784. F also has the strongest hybrid passage R@1 (0.759 versus E 0.724 and A 0.569) and the strongest hybrid procedural top-five rate (1.000). This is not a contradiction; it is a multi-objective result.

C and E are semantically identical by construction: E adds BM25 context to C's semantic context, but the semantic inputs are unchanged. Their semantic metrics must match, and they do. The semantic difference between E and F is caused by enabling tail balancing: E and F have the same heading-hierarchy semantic prefix, and F adds the tail transform. The hybrid difference between E and F is also the tail transform. This gives a cleaner query-level comparison than an aggregate score alone.

### 11.2 The `tail-02` query-level evidence

E and F differ only in tail balancing. The two queries whose semantic MRR changes are `tail-02` and `short-03`. `tail-02` is the dominant case. The query is public:

> What warning applies after installing the Pump A seal, and what must be recorded?

The labelled section is `Larkspur Pump Service Manual > Pump A seal replacement > Installation`. E's semantic top is **Installation** (MRR 1.000); F's semantic top is **Seal kit selection — PMP-410** (MRR 0.500). E's hybrid top is **Seal kit selection — PMP-410** (MRR 0.200); F's hybrid top is **Installation** (MRR 1.000). The procedural outcomes follow: E has no complete top-five semantic or hybrid passage for `tail-02`; F has a complete semantic top-five result at rank 2 and a complete hybrid top-one result. The `short-03` query moves semantic MRR from 0.200 to 0.250, a small improvement.

This is representative evidence, not proof of causation from the aggregate. It is consistent with a simple mechanism: moving the boundary changes which text chunk receives the installation warning/completion record, which changes the embedding and the BM25 length profile. The semantic channel can prefer a related seal-kit section; the hybrid channel's BM25 component recovers the Installation section. Because E and F differ only in the tail setting, the change is attributable to that transform under these conditions. It does not establish that every future collection will see the same sign or magnitude.

The equivalent B versus A comparison measures tail balancing without context. B's semantic MRR change is +0.006, its BM25 change is −0.009, and its hybrid change is effectively zero (0.724 to 0.724). The tail effect on the same transform is thus different with and without context. The matrix can observe that difference, but it cannot tell whether it comes from the semantic channel, the BM25 channel or their interaction, because it lacks the tail-plus-one-context cells.

### 11.3 Why a constrained procedure can prefer a lower semantic rank

The semantic and hybrid objectives are different. Semantic ranking optimizes similarity in the embedding space. Hybrid ranking combines that similarity rank with a lexical rank and applies RRF. A passage can be closer in embedding space because it shares general vocabulary (seal, kit, installation, warning), while the exact procedure is more lexically distinctive (Pump A, completion code, installation record). The hybrid method can recover the procedure when the BM25 component ranks it higher. Conversely, heading context can make a broad introduction or a sibling section more similar to the query and lower semantic MRR, while the hybrid component retains the more exact result.

Procedural completeness is a third objective: a passage must contain every required source span. It can be improved when a retrieved passage contains a complete procedure, even if the semantic rank of that passage is not the best. F's `tail-02` result illustrates the tension: the semantic top-one is not the procedure, but the semantic top-five and hybrid top-one are. The choice between C/E and F should therefore be made against the objective: semantic passage ranking, hybrid ranking, procedural completeness, duplicate tolerance and available storage. The application default remains the no-transform baseline because the evidence does not support a universal choice.

## 12. Procedural completeness as an evaluation metric

A document-level relevant list or a passage-level heading label does not guarantee that the retrieved passage contains the complete instruction. Procedural completeness checks whether a single retrieved passage contains every annotated source span. The annotations use inclusive source-line ranges and a document ID. The metric is deliberately separate from Recall@K and MRR.

The metric's definitions are in section 2.8. For the 15 supplemental queries with required spans, a top-five result is procedurally complete if any of the five returned passages contains every span for that query. The pipeline uses the original source line range, not the heading label and not a generated summary. The procedural MRR is the mean reciprocal rank of the first complete passage over those 15 queries.

Tail balancing is necessary for the three tail queries. `tail-01` requires source lines 27–32, which the baseline 128-token passage (lines 20–30) and the six-token tail (line 32) do not each contain. The B/F 67/67 pair contains the span in its final passage; the hybrid top-five rate and the semantic rate improve. `tail-02` requires lines 46–49; the baseline's 112-token and 19-token pair does not contain the full span in one passage; B/F's 69/62 pair does. `tail-03` requires lines 33–37; the baseline's 119-token and 30-token pair does not contain the complete span; B/F's 70/79 pair does. The guide's A/B/F procedural table and the query-level `first_complete_rank` fields preserve these details.

Context contributes differently. C/E raise semantic top-one procedural completeness from 0.333 to 0.533, and F raises it to 0.667. BM25 top-one rises from 0.600 to 0.733 in F. Hybrid top-one rises from 0.400 to 0.733 in F. B alone already raises hybrid top-five completeness from 0.800 to 1.000, so the top-five gain is primarily a tail effect in this matrix. The combined F also raises semantic and BM25 completeness; its hybrid top-five rate is tied with B. The metric therefore does not support a claim that context alone is responsible for the hybrid top-five improvement.

Naturally short sections are treated as valid single passages. `short-02` (Press A emergency stop, line 49) and `short-03` (Quarantine, line 25) have one required line each; a single naturally short passage can be complete if it contains that line. The metric does not reward length and does not split a short section just to fit a boundary. The `short-03` case also shows the distinction from passage relevance: a context configuration can promote a longer Inspection failure response above Quarantine, lowering ordinary ranking, while the top five still contains the complete Quarantine passage for some channels. The procedural metric notices the presence of the complete span; it does not judge whether the top result is the most direct answer.

This metric is based on the project's authored annotations. It is not an independently validated measure of operational usefulness, and it is not a generative-answer correctness score. The project did not run a task-completion study, a human factors study or a controlled safety review. The positive procedural results should be read as evidence that the passage construction can preserve a source span that the baseline split, not as proof that a worker will perform a task more safely or correctly.

## 13. Contextual enrichment and BM25

BM25 ranks on term frequency, document frequency, inverse document frequency and length normalization. Heading context can change all four in a way that is largely lexical:

- It increases the term frequency of heading terms in passages that receive the prefix.
- It increases document frequency for those terms, because more passages contain them.
- Higher document frequency lowers the IDF of a term, while higher term frequency raises its contribution; the net effect depends on the term and the collection.
- It increases each enriched passage's BM25 length, which changes the length-normalization denominator; the effect is not monotonic.
- It introduces a small number of unique terms (two in the supplemental collection and five on Phase 11) that are otherwise absent from the short body text.
- It leaves the raw source text unchanged, so a reviewer can check what was added.

The audit's top heading terms are dominated by title and repeated section vocabulary. The table below is the supplemental audit from A versus D/F; the same terms are present in B, C and E according to their context settings.

| Term | Source passages (A) | BM25 passages (A) | BM25 passages (D/F) | BM25 total frequency (A) | BM25 total frequency (D/F) |
|---|---:|---:|---:|---:|---:|
| `larkspur` | 8 | 8 | 68 | 8 | 76 |
| `guide` | 4 | 4 | 28 | 7 | 34 |
| `service` | 8 | 8 | 28 | 11 | 35 |
| `manual` | 1 | 1 | 14 | 2 | 16 |
| `pump` | 8 | 8 | 14 | 9 | 33 |
| `inspection` | 15 | 15 | 17 | 29 | 47 |

The context adds only two unique BM25 terms in the supplemental collection and five in Phase 11, but it increases total term frequency by 13.9% and 10.1% respectively and average BM25 length from 52.19 to 59.46 and from 59.84 to 65.87. The BM25 MRR gain is therefore not simply "more unique concepts"; it is partly the repeated presence of the collection's title and section vocabulary. The audit also includes stopwords such as `and` and `a` because the raw BM25 tokenizer does not remove them; those are diagnostic of the analyzer, not evidence of semantic enrichment.

The public query-level examples show both directions. `tail-02` and the Pump A/B and Before/After maintenance queries can benefit from an equipment or timing term that the body omits. `short-03` is the clearest distortion: the query asks where to move a failed lot, and F's BM25 top becomes the longer **Inspection failure response** because `inspection` is repeated in the hierarchy; the short **Quarantine** section is still in the top five for F, but its top rank is lost. The heading terms that can resolve `Pump A` can also make a longer inspection section more competitive with a short direct answer.

Because the semantic channel also receives a prefix, the same term repetition may affect embedding similarity through the model's contextual vocabulary. The experiment does not decompose the BM25 gain into term-frequency, IDF and length components with a counterfactual index; the audit is diagnostic, not a causal decomposition. The evidence supports a narrower statement: heading context changes the lexical statistics in measurable ways, raises BM25 MRR on this collection, and can introduce distortions when a heading term is shared by a longer, less direct section. The same representation is not necessarily optimal for both channels, which is why the implementation exposes independent policies and budgets.

## 14. Exact identifiers and source grounding

The exact identifier map reads the document ID, document title and original passage text. It never reads the semantic input or the BM25 input. A recognized identifier in the query becomes a hard constraint for hybrid retrieval; if the map does not contain it, hybrid returns no results rather than a nearest semantic answer. The distinction between original and contextual evidence is deliberate:

| Evidence type | Where it comes from | Exact hybrid evidence? | Can it affect semantic/BM25 ranking? |
|---|---|---|---|
| Identifier in original passage text | Source passage | Yes | Yes |
| Identifier in document title or document ID | Source metadata | Yes | Depending on title context |
| Identifier in a source heading that is itself emitted in a passage | Source passage | Yes | Yes |
| Identifier only in a heading-only parent | Contextual prefix | No | Yes, if context is enabled |
| Identifier inherited through a generated-style prefix | Contextual input | No | Yes |
| Identifier in a query's expected label | Evaluation label | Used to check accuracy | Evaluation only |

The public examples illustrate each boundary:

- `VLV-310` occurs in `## Valve A isolation — VLV-310`, a heading-only parent. No emitted source passage body contains it. Semantic and BM25 contexts can retrieve the Valve A child passages; exact hybrid reports absent. The supplemental identifier audit reports the heading-only query as correct (absent) and records five context-only results in each context-enabled channel.
- `RCV-204` occurs in the Receipt reversal body; exact hybrid finds it. The mixed `PMP-101` query records one source-bearing identifier result outside its labeled Preparation section, showing that finding an identifier does not guarantee that the result is the labeled procedure.
- `ZX-900` is a missing identifier. Exact hybrid returns no result; semantic retrieval still returns nearest neighbors. The benchmark records the absent expectation separately.
- `PRIVATE-ID-001` in the private acceptance was found with three hybrid results. `CAL-002` was absent with zero hybrid results; semantic nearest results remained. These are identifier checks, not public relevance labels.

The identifier audit's accuracy is 1.000 on every configuration for both public collections. The supplemental denominator is 8 queries (six present, one absent, one heading-only); Phase 11 is 12 (10 present, two absent). The report also records false positives, false negatives, heading-only extraction failures, unexpected detections on `none` queries and `hybrid_identifier_results_outside_labeled_sections`. The last count is 1 for the supplemental collection. This means the system's exact identifier match can be correct while a source-bearing identifier result falls outside the labelled section; identifier accuracy and section provenance are different measures.

A perfect accuracy on this collection does not establish perfect identifier retrieval on arbitrary documents. The map is built from document ID, title and passage text; it can miss an identifier that occurs only in a heading with no emitted passage (correctly, for source-grounded exact retrieval), and it can find a source-bearing identifier in a section that is not the user's intended procedure. It can also be affected by tokenizer boundaries, case, punctuation, Unicode and whether an identifier is recognized as identifier-shaped. The experiment treats those as legitimate limitations and keeps context-only matches visible rather than folding them into exact evidence. The private `PRIVATE-ID-001`/`CAL-002` checks and the public heading-only case are the best available evidence; they are not a proof of universal correctness.

## 15. Duplicate-document retrieval

Contextual enrichment can make multiple passages from the same document more similar to the same query because the title and heading terms are shared. The duplicate-document mean in section 9.7 confirms this. The additional occurrences need not be irrelevant; they can be complementary passages of a split procedure, or redundant competitors from a long runbook. The aggregate duplicate count alone cannot distinguish the two.

A simple query-level check on the supplemental hybrid results is illustrative. F increases the top-five duplicate count on seven queries: `ctx-02`, `ctx-06`, `ctx-07`, `ctx-08`, `ctx-09`, `short-05` and `bm25-01`. In three of those (`ctx-02`, `ctx-08`, `ctx-09`) the top five also gains at least one labelled relevant section; in the other four it does not gain a relevant section or a procedural-completion improvement by this simple check. The result is mixed: some extra same-document passages are complementary, and some look redundant. The semantic channel shows a larger duplicate increase (15 queries) with fewer clear complementary cases by the same narrow test. The hybrid unique-relevant-document mean remains 0.966, so the duplicate increase did not improve unique relevant-document coverage.

Two qualifications are important. A labelled relevant-section increase is not a complete complementarity test; an extra passage can be useful without being in the author's labelled section, and a labelled passage can be redundant. The tail queries show a genuine complementary effect: the rebalanced passage is needed for procedural completeness even though the document may already have been present. Conversely, repeated heading context can pull multiple passages from the same long runbook for one query. The evidence supports "mixed, with measurable redundancy risk," not "all duplicates are useless" or "all duplicates are useful."

The practical consequences are top-K diversity, unique document coverage, procedural completeness, repeated evidence and downstream use. A natural-language interface that shows five passages from one document can hide a relevant answer from another document; a retrieval-augmented generation system may repeat the same source evidence; a quality system may over-weight one long document's viewpoint. Potential future approaches include document-level result grouping, diversity-aware ranking, maximum marginal relevance, document-type filtering and reranking. These are hypotheses for separate experiments; none is implemented or validated by Phase 13. The current baseline does not attempt to deduplicate; the metrics expose the cost rather than hiding it.

## 16. Computational and storage trade-offs

### 16.1 What changed in the public storage

The embedding dimension and passage count do not change. The embedding bytes are identical: 104,448 bytes on the supplemental collection and 105,984 bytes on Phase 11. The F cache growth is dominated by context metadata and retrieval-input strings, not by larger embedding vectors. The supplemental component table is:

| Component | A | F | Change |
|---|---:|---:|---:|
| Original passage text bytes | 21,105 | 21,107 | +2 |
| Embedding vector bytes | 104,448 | 104,448 | 0 |
| Metadata JSON bytes | 16,177 | 98,705 | +82,528 |
| Semantic index JSON estimate | 371,873 | 454,407 | +82,534 |
| BM25 total terms | 3,549 | 4,043 | +494 |
| BM25 unique terms | 619 | 621 | +2 |
| Persisted cache bytes | 258,590 | 348,006 | +89,416 |

The semantic index JSON estimate is not the same unit as the persisted cache footprint: it is a serialization statistic, while the persisted footprint is the directory cache. Both are included because the artifact records both, but the paper does not equate them. The metadata growth (+82,528 bytes) is 92.3% of the persisted growth (+89,416 bytes); the remaining ~6.9 KB is consistent with the extra BM25 terms, the two-byte passage-text separator and file/manifest overhead, but the artifact does not expose a per-file byte breakdown. The semantic JSON estimate grows in almost exactly the same amount as the metadata, which is consistent with the metadata input strings being the dominant semantic-index addition.

The Phase 11 component check is similar: passage text 27,972 → 27,974 bytes, embedding 105,984 → 105,984, metadata 16,339 → 111,583 (+95,244), semantic JSON 384,687 → 480,035 (+95,348), persisted 295,711 → 395,626 (+99,915). C (semantic context only) adds about 50.2 KB of persisted bytes on the supplemental collection and its metadata grows by about 50.2 KB; D (BM25 context only) adds about 56.0 KB with about 49.6 KB metadata growth; E adds about 88.8 KB with about 82.4 KB metadata growth; F adds about 89.4 KB with about 82.5 KB metadata growth. The semantic-only and both-channel patterns are consistent with the metadata strings being the main cost and the BM25-specific delta accounting for roughly 6–7 KB on this collection. This is an explanation from measured components, not a claim that every collection will have the same ratio.

### 16.2 Private acceptance storage and timing

The sanitized private acceptance observed A 70,701,757 bytes and F 99,117,584 bytes, a +28,415,827-byte (+40.2%) increase over 19,369 passages. The private ratio is larger than the public 33.7%/34.6%. The private artifact does not contain the public component fields, so the additional private bytes cannot be decomposed into metadata versus BM25 with the same confidence. The F context was applied to 19,350 of 19,369 passages and 19 were omitted; tail balancing marked 1,168 passages. The observed private build times were A 884,951 ms and F 1,058,918 ms; warm startup was A 1,216.84 ms and F 1,551.93 ms. Both private servers were building on the same machine, so these are observed acceptance costs, not a controlled throughput comparison. The private query medians were A 86.09/1.27/90.50 ms and F 83.68/1.27/96.52 ms for semantic/BM25/hybrid; the F hybrid median is about 6 ms higher.

### 16.3 Memory, startup and larger collections

The public process peak rises from 303,316 KiB to 322,980 KiB on the supplemental collection (+6.5%) and from 298,152 to 303,080 KiB on Phase 11 (+1.7%). The overall peak is 323,628 KiB. The warm startup values are similar across configurations because model loading and the common index load dominate; the larger F metadata/metadata strings do not produce a large public warm-start effect. The private warm startup is slower for F (1.55 s versus 1.22 s), which is consistent with a larger generation but is one observed session.

The cost scales with the number of context-bearing passages, the length of the stored prefixes and retrieval inputs, and the added BM25 terms. The supplemental metadata growth is about 1.2 KB per context-bearing passage; the private persisted growth is about 1.47 KB per passage. These are rough per-passage observations, not a model. A larger collection with deeper heading hierarchies, more repeated title words, a larger context budget or both channels enabled would increase metadata and lexical-index costs. A collection with naturally short or context-omitted passages would increase less. The evidence supports measuring the per-collection storage and build cost before enabling the transform; it does not support a universal percentage.

The additional costs affect initial indexing (metadata and lexical construction), warm startup (larger cache load), memory (the stored inputs and diagnostics), disk (persisted cache) and larger collections (roughly with context-bearing passage count). The public build timings are noisy, so the deterministic token/storage measurements are the more reliable cost signals: +18.6% embedding input tokens and +34.6% persisted bytes for F on the supplemental collection, +9.9% and +33.7% on Phase 11. The paper does not claim that F is faster or slower in a controlled throughput sense; the public build times vary with CPU/cache state, and the private build was observed under concurrency.

## 17. Persistent index correctness

Phase 13 extends the Phase 12 persistence architecture rather than replacing it. Directory schema and semantic format are 2. The compatibility identity includes:

- base chunking and `phase11-heading-aware-v1`;
- tail-balancing enabled flag and minimum tail threshold;
- semantic and BM25 context policies and budgets;
- `phase13-tail-balancing-context-v1`;
- model and tokenizer identity;
- source fingerprint;
- BM25 parameters and bundle format.

The index ID is the SHA-256 of that compatibility object. An index built with different retrieval inputs cannot be treated as interchangeable with one built under a different tail or context setting. The parser validates that a persisted prefix and full input preserve the exact source passage, that token budgets are consistent, that a BM25 term count matches its input, that tail-balanced flags require enabled balancing and that the disabled channel records no prefix or input. The previous generation remains active if a replacement fails, and the Phase 12 lock, checksum, pointer and stale/corrupt handling guarantees are unchanged.

The public harness builds and reloads 15 indexes: six primary configurations on each of two collections and three secondary policies on the supplemental collection. For every one, the built and loaded index IDs match; passage text, metadata, embeddings, BM25 lengths/postings and every query result match; the build path reports `built` and the cache path `loaded`; and source identity, schema, model, chunking, tail and context configuration match the expected compatibility object. The A/F public index IDs are:

| Collection | Config | Index ID |
|---|---|---|
| Phase 11 | A | `c99b4428bbb0b693528cb5ef74bbbcf1e056aa50c872da135711dfbaabaefde0` |
| Phase 11 | F | `c3436c1c62572ae6d347c8789f71076ab839ea2b46c05744a20e496bedf3b08c` |
| Supplemental | A | `64b920fddfb08b04ad50500e6b0356ca3603604f154b0084fa487c96a2ffd5bf` |
| Supplemental | F | `a6341370d136a0d59180dbbf84b5bc3f5f0f56977e49ecf48e461e1faae4f875` |

The Phase 13 baseline IDs differ from the Phase 12 IDs because the compatibility object now includes the new tail/context settings, the passage-transform version and the bumped schema/semantic format. The Phase 12 historical IDs and artifacts are preserved. The focused tests cover reusable compatible caches, cache-only refusal, changed tail/context settings producing different index IDs, fresh-build/cache-load parity, schema/format changes, source evidence versus context-only text and the Phase 12 last-valid-generation/lock/stale behavior. The private acceptance also reports cold/warm parity true for A and F.

A performance optimization is only useful if it preserves the intended retrieval behavior. A fast cache built from a different prefix would be a different index, not a faster version of the same index. The explicit compatibility identity and the 15 build/reload parity checks are the evidence that the implementation treats index identity as part of correctness, not as an incidental cache key.

## 18. Real-world technical documentation acceptance

### 18.1 Scope and identity

The optional read-only private development collection documentation tree was available with a clean worktree. The collection contained 1,126 documents, 6,120,020 source bytes and 19,369 heading-128/0 passages. Source identity was checked against the persisted manifest before the query comparison. Only baseline A and candidate F were evaluated. The six historical acceptance categories (PRIVATE-Q001–PRIVATE-Q006) were used without publishing their query text; the candidate was selected from the public A-F matrix before this comparison.

> **Sanitization note.** Historical private-collection references in this section use anonymous labels (`PRIVATE-Q###`, `PRIVATE-SECTION-###`, `PRIVATE-SOURCE-###`). Private source paths, query text, section headings, document descriptions and source-tree identity metadata were removed or generalized; the private collection is not distributed. All measured counts, ranks, timings and conclusions are preserved.

The sanitized evidence is committed at [`benchmarks/chapter-13-raw/private-acceptance.json`](../../benchmarks/chapter-13-raw/private-acceptance.json). It contains counts, hashes, ranks, sparse retrieval scores, timings and booleans, not query text, source text, document titles, filenames, relative paths or the private root. The data is a single-session, six-query, unlabeled acceptance, not a public reproduction. The private source tree is not redistributed, and the acceptance is not independently reproducible by public readers.

### 18.2 Cost and identity

| Observation | A | F |
|---|---:|---:|
| Documents / passages | 1,126 / 19,369 | 1,126 / 19,369 |
| Persisted footprint | 70,701,757 bytes (67.43 MiB) | 99,117,584 bytes (94.52 MiB) |
| Initial build time | 884,951 ms | 1,058,918 ms |
| Warm startup | 1,216.84 ms | 1,551.93 ms |
| Cold/warm result, identifier and identity parity | true | true |

F applied context to 19,350 of 19,369 passages, omitted context on 19, and marked 1,168 passages (584 span pairs) as tail-balanced. The private F build and startup were observed while both acceptance servers were building on the same machine; they are not a controlled speed comparison. The query medians were A 86.09/1.27/90.50 ms and F 83.68/1.27/96.52 ms for semantic/BM25/hybrid.

### 18.3 The six categories and the corrected PRIVATE-Q004 row

The private hybrid comparison is:

| Category | A hybrid top tokens | F hybrid top tokens | Hybrid top changed | Phase 10 direct source rank (A→F) | Phase 11 top source rank (A→F) | Outcome |
|---|---:|---:|---|---|---|---|
| PRIVATE-Q001 | 13 | 119 | yes | 2→1 | 1→2 | Improved: the 13-token tail is no longer hybrid top; the direct full procedure becomes rank 1 |
| PRIVATE-Q002 | 123 | 75 | yes | null→5 | 1→1 | Improved: the direct technical failure-handling source enters the hybrid top five at rank 5; the prior top source remains |
| PRIVATE-Q003 | 61 | 61 | no | null→null | 1→1 | Hybrid top unchanged; the semantic top changed and the previous semantic source left the top five |
| PRIVATE-Q004 | 64 | 64 | no | 2→null | 1→1 | Unchanged top-rank regression: a secondary source remains hybrid rank 1; the direct source leaves the top five |
| PRIVATE-Q005 | 51 | 51 | no | 1→1 | 1→1 | Hybrid top unchanged; the direct-source ranks moved on semantic (3→4) and BM25 (1→3) |
| PRIVATE-Q006 | 95 | 95 | no | 3→null | 1→1 | Hybrid top unchanged; the semantic top changed and the Phase 11 source moved to rank 2 |

This table uses the sanitized raw values. The Phase 13 guide's accepted-evidence table originally printed the PRIVATE-Q004 direct-source column as `2→2`; the raw evidence records F's `phase10_source_rank` as `null`, and the comparison object records `baseline_rank2_in_candidate_top5: false`. The paper uses the raw value and the guide row has been corrected. This makes the negative finding stronger: the direct operational source is not merely still at rank 2; it leaves the top five while the secondary source stays rank 1 in both A and F. The correction is documented in section 28.

The three previously observed PRIVATE-Q cases behave differently. The PRIVATE-Q001 case is improved: A's hybrid top result is the 13-token tail; F's hybrid top result is the full procedure, and the Phase 10 direct source moves from rank 2 to rank 1. The PRIVATE-Q002 case is improved: the Phase 10 direct source is absent from A's hybrid top five and appears at rank 5 in F; the Phase 11 top source remains rank 1. The PRIVATE-Q004 case is not fixed: the secondary source remains rank 1 in both A and F, and the direct source leaves the F top five. PRIVATE-Q003, PRIVATE-Q005 and PRIVATE-Q006 retain their prior hybrid tops, with semantic and/or BM25 rank shifts. The private identifier checks were stable: `PRIVATE-ID-001` was found with three hybrid results; `CAL-002` was absent with zero hybrid results and semantic nearest results retained. Cold and warm outcomes were unchanged.

### 18.4 Interpretation and unresolved questions

The PRIVATE-Q004 negative result is important. The secondary source and the direct operational procedure both address the same request; a heading-enriched lexical representation can reward shared terminology and a section-coherent secondary passage. Document purpose is not encoded in the heading; a secondary source and a direct procedure can both be matched by the same query vocabulary. Passage balancing and heading context change the geometry and the term statistics; they do not decide whether a reader needs the direct procedure or background material. A likely explanation is that the secondary source is shorter, section-coherent and uses the query vocabulary while the direct procedure is longer and less lexically concentrated. That is a hypothesis, not a measured cause. The experiment did not classify document type, inspect authority metadata or run a reranker.

PRIVATE-Q003 and PRIVATE-Q005 also show semantic and BM25 shifts beneath unchanged hybrid tops. The PRIVATE-Q005 direct-source ranks moved from 3 to 4 (semantic) and 1 to 3 (BM25) while the hybrid top remained. PRIVATE-Q006's semantic top changed and its Phase 11 source moved to rank 2, while the hybrid top stayed. These are reminders that the hybrid top and the individual channel ranks are different outcomes. The private acceptance is too small and unlabeled to estimate recall or MRR. It is a sanity check on the larger tree, not a validation of the public findings. The private evidence says that the candidate can build over 1,126 documents, preserve source provenance and result parity, avoid turning a heading-only identifier into a false exact match, improve PRIVATE-Q001 and PRIVATE-Q002, and fail to distinguish the PRIVATE-Q004 secondary source from the direct procedure. That is a useful result, including its negative part.

## 19. Configuration selection

### 19.1 The default remains A

The directory default remains the Phase 11 heading-aware 128/0 baseline with tail balancing and both contexts disabled. The synthetic demonstration remains 48 documents/48 passages, fixed 128/16, no tail balancing and no context. This is not a claim that F is useless; it is a claim that the evidence does not justify changing the first experience or the stored default for every reader. The application's default is part of its teaching path, and the experiment's best combined result is a hypothesis for a labeled workload, not a universal setting.

The experimental configurations are available for a workload-specific evaluation. A team that wants to use them should build a labeled collection from its own documents, freeze the labels before looking at candidate rankings, include negative and identifier cases, measure procedural completeness where procedures matter, and measure storage and build cost. The public Phase 13 labels and the private six-query acceptance are examples of how to do that; they are not a substitute for the team's own evidence.

### 19.2 Recommendations by objective

- **A is the baseline default.** It is the only configuration with no new storage/token cost, no duplicate increase from context and a direct reproduction of the Phase 11 behavior. It is also the appropriate choice when no local labeled evidence exists.
- **F is the strongest combined experimental candidate.** It has the strongest reported hybrid passage MRR (0.842), hybrid top-1 (0.759), hybrid procedural top-five (1.000) and hybrid procedural MRR (0.856), and it improves semantic/BM25 over A. It is not the best semantic-only configuration and it carries the largest storage and duplicate cost.
- **E is the semantic-priority alternative when tail balancing is not required.** It matches C's semantic passage MRR (0.804), improves BM25 over C (0.899 versus 0.798) and has hybrid MRR 0.814. It adds BM25 context and its storage, but avoids the tail-induced semantic loss relative to F and the B-style BM25 shifts.
- **C is the simpler semantic-only alternative.** It reaches 0.804 semantic passage MRR, has no BM25 context and uses less storage than E/F. It is useful when only the semantic channel should be enriched and the lexical channel should remain the baseline.
- **B is a diagnostic configuration.** It isolates tail balancing and raises hybrid procedural top-five completeness to 1.000, but it slightly lowers BM25 MRR and does not improve all methods. It should not be presented as an all-purpose win.
- **D is the BM25-only diagnostic.** It improves BM25 passage MRR to 0.899 and lexical top ranks, but has no semantic gain and duplicates the BM25-context behavior that E/F combine.

### 19.3 Decision matrix

| Retrieval objective | Preferred configuration | Supporting evidence | Cost/limitation |
|---|---|---|---|
| Default demo, tutorial and no-transform baseline | A | No new transforms; no context/duplicate cost; preserves the synthetic demonstration and Phase 11 default | No enrichment benefit |
| Semantic passage MRR, simple semantic-only change | C | 0.804 semantic passage MRR; 308,771 persisted bytes | No BM25 context; no procedural gain from tail |
| Semantic passage MRR with lexical context, no tail | E | 0.804 semantic MRR; BM25 0.899; hybrid 0.814 | Context duplicate increase; 347,418 bytes |
| Hybrid ranking and procedural completeness | F | Hybrid 0.842; hybrid top-1 0.759; hybrid top-five 1.000; procedural MRR 0.856 | 348,006 bytes; semantic MRR 0.789 below C/E; duplicates 2.394 |
| Procedural completeness with tail only | B | Hybrid top-five 1.000; procedural MRR 0.700 | BM25 MRR 0.789 (below A); no context |
| BM25 lexical ranking | D/E/F | BM25 passage MRR 0.899; heading audit | Repeated heading terms/length; duplicate increase |
| Minimal storage | A | 258,590 bytes supplemental; 295,711 bytes Phase 11 | No enrichment |
| Avoid the observed duplicate increase | A or B | A hybrid 2.152; B 2.091 | B's BM25 regression; context still increases duplicates |
| Exact identifiers | All | 1.000 accuracy; source-only map | No guarantee for arbitrary document structures; context-only matches remain |
| No public evidence for a local workload | A | Default | Requires local labeled evaluation before changing |

The matrix is a recommendation framework, not an automatic rule. A team with a semantic-only application and a strict storage budget may prefer C. A team with a hybrid assistant needs to decide whether F's larger storage and duplicate risk are acceptable for its query mix. A team that needs procedural completeness may prefer B or F, but B's BM25 regression shows that the tail transform is not free. The public results do not support changing the default for everyone.

## 20. Architectural implications

The experiment supports a separation of concerns that is useful beyond SemanticBench-RS:

1. **Source representation.** The controlled document, its headings, line ranges, line content and revision metadata remain the source of truth.
2. **Passage construction.** Segmentation, overlap, tail balancing and source provenance determine what unit is retrieved.
3. **Semantic representation.** The embedding input can include deterministic context and is chosen independently.
4. **Lexical representation.** The BM25 input, tokenizer, length and postings can have a different context policy.
5. **Ranking.** Semantic, lexical and hybrid ranking are separate components; fusion and hard constraints should not be confused with representation.
6. **Result presentation.** The UI should show the original passage, source headings and the retrieval input separately.
7. **Source verification.** A user or auditor should be able to reach the exact source lines and the current approved document. Retrieval relevance is not authorization.

This separation has practical consequences:

- **Enterprise document search.** A search result should expose the source section and whether the passage was enriched. The system should not imply that a heading prefix was written by the document owner. Document-level duplicate grouping and metadata filters are natural next steps.
- **Manufacturing quality systems.** A retrieved procedure can contain a requirement, a warning or an approval condition. Procedural completeness and exact identifiers are more operationally meaningful than document relevance alone. A quality system would also need revision status, approval, applicability and authorization; this prototype does not implement those controls.
- **Operational knowledge bases.** Short emergency-stop and quarantine sections can be independently useful. Merging all short passages would be unsafe; tail balancing must preserve section boundaries and naturally short sections. The evaluation's span-based procedural metric is one way to make that visible.
- **Technical support systems.** Heading terms can disambiguate equipment (Pump A versus Pump B) and timing (Before versus After maintenance). The same terms can promote a broad introduction or a long section over a direct answer, so support quality needs query-level review, duplicate awareness and source verification.
- **Local information retrieval.** Deterministic heading context has low computational complexity and no external service. It is a good fit for a local, offline-friendly system where reproducibility and source traceability matter. It does not remove the need to evaluate the local collection.
- **Retrieval-augmented generation.** The experiment does not evaluate generative answer quality. A RAG system would need to keep the source passage separate from the retrieval input, cite the source lines, handle duplicates and evaluate answer faithfulness. A heading prefix that improves ranking is not evidence that a generated answer is true.
- **Source-grounded information systems.** The exact identifier map is an example of a deliberate source-grounding rule: an identifier mentioned only in inherited context is not promoted to exact evidence. The same design discipline should apply to revision IDs, document numbers, limits and authorization claims.

The separation also lets teams experiment without compromising source integrity. A semantic policy can be tested while the lexical channel remains unchanged, and vice versa. A tail balancing change can be evaluated independently of context. The cost of the separation is metadata, storage and the need to keep the representations consistent. The experiment measures both the benefits and that cost. It does not evaluate a production deployment, security, access control, load, latency at scale or generative answer quality.

## 21. Reproducibility guide

This guide is complete for the public evidence. It does not require the private development collection tree. The private section is optional and is not a public reproduction target. The commands were checked against the actual CLI and environment variable names; the harness and chart generator were rerun during Phase 13A verification.

### 21.1 Checkout and revisions

The complete Phase 13 tree is at `037e6c8`; the benchmark artifact's `tested_git_revision` is `9b014aa`:

```sh
git clone https://github.com/jroneil/SemanticBench-RS.git
cd SemanticBench-RS
git checkout 037e6c8
```

For the exact tested evidence revision, use `git checkout 9b014aa`. The harness code and public data are the same at both revisions; a rerun records the checked-out revision in `tested_git_revision`. The Phase 13 implementation commit is `0fa8a58`. The public artifact is `benchmarks/chapter-13-contextual-enrichment.json`. The private sanitized artifact is `benchmarks/chapter-13-raw/private-acceptance.json`.

### 21.2 Dependencies and model cache

Requirements: Rust and Cargo (tested with rustc 1.100.0 and Cargo 1.100.0), Node.js 20.9 or newer with npm for the frontend, Git, a browser for the UI, and network access for the first dependency/model download. Python is optional and is used by the chart generator (standard library only).

```sh
cargo fetch --manifest-path backend/Cargo.toml --locked
export HF_HOME="$PWD/reference-python/.cache/huggingface"
unset HF_HUB_OFFLINE
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example simple
export HF_HUB_OFFLINE=1
(cd frontend/semanticbench-ui && npm ci)
```

The `simple` example downloads the pinned `sentence-transformers/all-MiniLM-L6-v2` revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41` into the cache. Do not substitute a different model or revision. The benchmark and tests use the cached files with `HF_HUB_OFFLINE=1`. The public datasets are `datasets/contextual-enrichment/` and `datasets/chunking/`. The supplemental dataset has eight documents and 33 queries; the label hash is recorded in its README.

### 21.3 Primary configuration commands

The primary settings are the actual environment variables used by the binary. The following `run_search` shell function runs one configuration at a time; each call uses a separate cache and the same public supplemental collection. The server binds to the default port; stop it with Ctrl-C between configurations. The function is a convenience for manual comparison; the controlled harness in 21.4 evaluates all configurations in one process and is the primary reproduction.

```sh
run_search() {
  local tail="$1" sem="$2" bm25="$3" label="$4"
  DOCUMENT_SOURCE=directory \
  DOCUMENT_ROOT=datasets/contextual-enrichment/docs \
  DATASET_NAME=contextual-enrichment-v1 \
  DOCUMENT_CHUNK_STRATEGY=heading \
  DOCUMENT_CHUNK_TOKENS=128 \
  DOCUMENT_CHUNK_OVERLAP=0 \
  DOCUMENT_TAIL_BALANCING="$tail" \
  DOCUMENT_MINIMUM_TAIL_TOKENS=32 \
  DOCUMENT_SEMANTIC_CONTEXT="$sem" \
  DOCUMENT_SEMANTIC_CONTEXT_TOKENS=48 \
  DOCUMENT_BM25_CONTEXT="$bm25" \
  DOCUMENT_BM25_CONTEXT_TOKENS=48 \
  DIRECTORY_INDEX_DIR="/tmp/phase13-$label-cache" \
  DIRECTORY_INDEX_MODE=auto \
  cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
}
run_search false none none A
run_search true  none none B
run_search false heading-hierarchy none C
run_search false none heading-hierarchy D
run_search false heading-hierarchy heading-hierarchy E
run_search true  heading-hierarchy heading-hierarchy F
```

The six calls match A-F exactly. The tail values are `false`/`true`; semantic and BM25 context values are `none` or `heading-hierarchy`; the minimum tail is 32; the budget is 48. The secondary policies use the same function with both channels set to the policy and tail disabled:

```sh
run_secondary() {
  local policy="$1" label="$2"
  DOCUMENT_SOURCE=directory \
  DOCUMENT_ROOT=datasets/contextual-enrichment/docs \
  DATASET_NAME=contextual-enrichment-v1 \
  DOCUMENT_CHUNK_STRATEGY=heading \
  DOCUMENT_CHUNK_TOKENS=128 \
  DOCUMENT_CHUNK_OVERLAP=0 \
  DOCUMENT_TAIL_BALANCING=false \
  DOCUMENT_MINIMUM_TAIL_TOKENS=32 \
  DOCUMENT_SEMANTIC_CONTEXT="$policy" \
  DOCUMENT_SEMANTIC_CONTEXT_TOKENS=48 \
  DOCUMENT_BM25_CONTEXT="$policy" \
  DOCUMENT_BM25_CONTEXT_TOKENS=48 \
  DIRECTORY_INDEX_DIR="/tmp/phase13-$label-cache" \
  DIRECTORY_INDEX_MODE=auto \
  cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
}
run_secondary current-heading S-current
run_secondary heading-hierarchy S-heading
run_secondary title-and-heading-hierarchy S-title
```

### 21.4 Controlled evaluation harness

The harness validates both public label sets, builds and reloads each configuration in isolated caches, and writes the report:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_contextual_enrichment -- \
  --output /tmp/chapter-13-contextual-enrichment.json
```

The optional sanitized private section is merged with:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_contextual_enrichment -- \
  --private-acceptance benchmarks/chapter-13-raw/private-acceptance.json \
  --output /tmp/chapter-13-contextual-enrichment.json
```

The harness does not read a private collection. The second command only serializes the sanitized file. The committed evidence is `benchmarks/chapter-13-contextual-enrichment.json`. The Phase 11 baseline reproduction and the single 47-byte representation difference are recorded in `phase11_baseline_reproduction`; they are expected, not a failure of the run.

### 21.5 Interpreting the JSON report

Top-level fields include `tested_git_revision`, `git_worktree_dirty`, `model`, `environment`, `methodology`, `collections`, `configurations`, `primary_experiments`, `secondary_experiments`, `comparisons`, `phase11_baseline_reproduction`, `private_real_world_acceptance`, `peak_rss_kb`, `primary_experiments`' metrics/passage_statistics/costs/initialization/query objects, and the raw per-query results. The `passage_statistics` fields distinguish `semantic_omitted_passages`, `semantic_truncated_passages`, `total_embedding_input_tokens`, `bm25_unique_terms`, `semantic_index_json_bytes` and `persisted_index_bytes`. The `initialization` object has `built`, `warm`, `cache_parity` and `query_parity`. The `comparisons` object is keyed by collection and candidate configuration. The `context_identifier` object reports context-only counts separately from hybrid exact accuracy. `private_real_world_acceptance` is the sanitized exploratory section, not a public label set.

Do not compare raw semantic cosine scores and BM25 scores as if they were the same unit. The harness reports rankings and metrics in each method's own space. The MRR and Recall@K definitions are in section 2.8. The `top_k` is 10; the UI default top-five cards is a presentation setting. The `latency_repetitions` is 1, and the harness does not drop the OS page cache.

### 21.6 Charts and boundary data

Regenerate the seven Phase 13A figures from the committed artifacts:

```sh
python3 docs/whitepapers/charts/generate_contextual_enrichment_charts.py
```

The script uses only the Python standard library and reads `benchmarks/chapter-13-contextual-enrichment.json`, the sanitized `benchmarks/chapter-13-raw/private-acceptance.json`, and `docs/whitepapers/charts/contextual-boundaries.json`. The boundary JSON was produced from the actual chunker for public sections and verified against the Phase 13 guide. The figures are `fig-04-1-tail-boundaries.svg` through `fig-04-7-private-acceptance.svg`. The private figure is a visualization of the sanitized file; it does not make the private experiment reproducible.

### 21.7 Persistent index inspection

With a directory environment configured, inspect the cache generation and compatibility:

```sh
backend/target/release/semanticbench index inspect
```

Use `DIRECTORY_INDEX_MODE=cache-only` with the same configuration to require a compatible loaded index. Changing the tail threshold, a context policy or a context budget produces a different index ID; `auto` builds a new generation and `cache-only` refuses if no compatible generation exists. Do not edit cache files by hand. The Phase 12 guide documents `index rebuild`, `index remove`, locks, checksums and pointer replacement. The public A/F index IDs are in section 17.

### 21.8 Frontend retrieval-input inspection

Install dependencies once with `npm ci` from `frontend/semanticbench-ui`. Start the backend on the default port, then the frontend:

```sh
cd frontend/semanticbench-ui
cat > .env.local <<'EOF'
BACKEND_URL=http://127.0.0.1:8080
EOF
npm run build
BACKEND_URL=http://127.0.0.1:8080 PORT=3000 npm run start
```

Open `http://localhost:3000`, select a method and a public supplemental query such as `How do I inspect the Pump A gasket?` or `What must be done at the end of a real restore?`, then open **Retrieval context** on a result. The card's primary text is the original source; the source headings are labelled separately; the expandable view shows the semantic and BM25 prefixes, token counts and full retrieval inputs. `/api/info` shows the active tail/context settings and context statistics. The synthetic demonstration remains fixed 128/16 with no transforms when the `DOCUMENT_*` variables are unset.

### 21.9 Tests

From the repository root with the model cache available:

```sh
cargo test --manifest-path backend/Cargo.toml --release --locked --offline \
  --test contextual_enrichment
cargo test --manifest-path backend/Cargo.toml --release --locked --offline
cargo fmt --manifest-path backend/Cargo.toml --all -- --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline \
  --all-targets -- -D warnings
```

The focused target covers disabled-tail equivalence, rebalancing, source/line preservation, naturally short sections, metadata separation, token budgets, source-grounded identifiers, context-only diagnostics, changed tail/context cache rejection and fresh-build/cache-load parity. The full Rust suite includes the Phase 13 tests. Frontend verification uses the commands in `docs/RUN-AND-TEST.md`: `npm run typecheck`, `npm run lint`, `npm run build`, the fixture suite and the real-backend integration suite.

### 21.10 Private boundary

The private acceptance is not required for public reproduction. Its query text, source text, document titles, filenames, relative paths and filesystem root are not in the repository. The sanitized file contains counts, hashes, ranks, sparse scores, timings and booleans. A reader with an authorized copy of the private tree can run an equivalent A/F acceptance, but this paper does not distribute it. The six-query, single-session result is exploratory evidence; it should not be presented as a public benchmark. The private build times in `private_real_world_acceptance` were observed concurrently and are not a controlled speed claim.

## 22. Threats to validity

The study is deliberately small and controlled. Its limitations are part of the evidence, not caveats appended after the conclusion.

| Threat | Effect on interpretation | What remains unresolved |
|---|---|---|
| Limited evaluation collection size | Two small public collections (10 and 8 documents; 29 and 33 queries) cannot estimate population-level effect sizes. The private tree adds scale but only six unlabeled queries. | Larger independently labeled public collections and repeated samples |
| Single embedding model | All results use one pinned MiniLM model and one tokenizer; another model may rank context differently. | Multiple embedding models and dimensions |
| Manufacturing-oriented domain | The documents are fictional manufacturing procedures; terminology and heading conventions may not transfer to legal, medical or code documentation. | Cross-domain evaluation |
| Synthetic construction bias | The supplemental collection deliberately includes A/B equipment pairs, short tails, repeated headings and heading-only identifiers; it is designed to make the mechanisms visible, not to be a representative sample. | Natural document collections and production query logs |
| Relevance annotation limitations | Labels were authored during the project and frozen before candidate inspection; they are not independent human ground truth. | Independent annotation and inter-annotator agreement |
| Procedural annotation limitations | The 15 procedural spans were authored for this experiment; a span can be necessary without being sufficient for safe task execution. | Expert operational review and task-level validation |
| Absence of independent cross-annotation | The paper cannot estimate label noise or author expectation bias. | Multi-annotator protocols |
| Heading-label alignment | Passage labels use exact heading paths and the base chunker is heading-aware; this may favor heading-aware configurations and the enrichment mechanism. | Labeling at arbitrary passage or answer spans |
| Limited private acceptance coverage | Six historical categories, two identifier checks, no labels and one session; the private source cannot be redistributed. | A public, larger, authorized acceptance set |
| Configuration selection bias | F was selected from the public A-F matrix; the private acceptance was not used to tune it, but the public matrix itself was inspected. | Pre-registered configuration selection on a holdout |
| Duplicate-document effects | F increases top-five duplicate occurrences; the unique-relevant-document mean does not improve. | Document grouping, diversity and user impact |
| Unresolved PRIVATE-Q004 ranking | The secondary source remains rank 1 and the direct source leaves the top five; document purpose and authority are not encoded. | Document-type classification, authority metadata and reranking |
| No statistical significance testing | The paper reports point estimates from one deterministic run per configuration; it cannot quantify sampling uncertainty or test hypotheses. | Repeated runs, bootstrapping, multiple datasets |
| No operational task-completion measurement | Procedural completeness checks a source span, not whether a person completes a task correctly or safely. | Human factors and operational studies |
| No generative-answer-quality evaluation | The system retrieves passages; it does not generate answers. The paper cannot speak to RAG faithfulness or answer correctness. | Separate answer-level evaluation |

Several of these threats interact. A heading-aligned label scheme and a heading-aware chunker can make the measured heading benefit partly a measurement alignment effect. A small synthetic collection can make the selected context budget or tail threshold look better than it is on other documents. A private acceptance that reuses historical queries can make the candidate look better on those exact failures. The paper mitigates what it can by holding model, algorithms, labels and base chunking constant, by reporting unfavorable cells, by preserving the Phase 11 baseline and its 47-byte difference, by using source-grounded identifiers and by keeping the private raw sanitized and explicitly exploratory. Those mitigations do not remove the threats.

The negative PRIVATE-Q004 result is a good example of why the paper reports not only aggregate wins. It is a single category in a six-query acceptance, but it points to a general issue: retrieval relevance and document purpose are not the same. A larger evaluation would need to sample document types, authority levels and user intents, not just topic similarity. Until then, the paper's claims are conditional on the evaluated collections, model, labels and 48-token budget.

## 23. Future research

The following are separate research experiments, not implemented features. Each should be evaluated against the same source-provenance, label-freezing and negative-case discipline as Phase 13.

1. **Incremental indexing.** Can changed documents update only affected semantic and BM25 components without rebuilding the full generation? Measure correctness, partial-reuse boundaries and stale-component behavior.
2. **Document-level result grouping.** Does grouping top results by document improve unique coverage without hiding a relevant section? Measure unique relevant documents, reciprocal rank and user-visible repetition.
3. **Diversity-aware retrieval.** Compare MMR, per-document caps and clustering for duplicate reduction. Measure the effect on passage recall, procedural completeness and top-K diversity.
4. **Document-type classification and metadata filtering.** Can an audit finding be filtered or down-weighted for an operator query using document type, authority, revision or audience metadata? This directly targets the PRIVATE-Q004 negative.
5. **Cross-encoder reranking.** Does a local reranker improve top-rank precision and procedural selection after the first-stage retrieval? Measure both quality and CPU cost; do not assume a larger model is better.
6. **Alternative contextual enrichment policies.** Test current-heading, full hierarchy, title-plus-hierarchy, semantic-only prefixes, shortened ancestor paths and budget sweeps. Include a plain-text/title-not-H1 collection to separate title from hierarchy.
7. **Multiple embedding models.** Compare MiniLM with other local sentence models, including models with different token limits and pooling. Keep the tokenizer/model identity in compatibility.
8. **Domain-specific embedding fine-tuning.** Test whether a small labeled setup improves procedural retrieval without harming exact identifier or negative behavior. Fine-tuning is outside Phase 13A and would need a separate data/experiment plan.
9. **Larger independently annotated datasets.** Create public labels with multiple annotators, adjudication and inter-annotator agreement. Separate topic relevance, procedural span completeness and identifier correctness.
10. **Procedural retrieval evaluation.** Develop task-level metrics: does the top-five contain the complete conditional/warning/approval chain? Does a user complete a simulated task correctly? Separate retrieval from task execution.
11. **Retrieval effectiveness across technical domains.** Test software API docs, safety procedures, maintenance manuals and support knowledge bases. The manufacturing patterns may not transfer.
12. **Answer-level RAG evaluation.** If generative answers are introduced, evaluate source faithfulness, citation correctness, coverage and refusal separately from retrieval. Phase 13 does not evaluate these.

Other promising directions include duplicate-aware fusion, heading-term weighting, BM25 stopword handling and document-length calibration. Each is a hypothesis, not a recommendation to change the default. The evaluation matrix would need to be expanded rather than reusing the A-F cells; in particular, tail-plus-one-channel cells are missing from the current design.

## 24. Exercises for the reader

These exercises are intended to be run on a separate checkout or in a temporary cache. They investigate a question; they do not prescribe an expected conclusion.

1. **Reproduce the A-F comparison.** Run the harness from section 21.4 and verify that the A/F values match tables 9.4-9.6. Investigate the 47-byte Phase 11 baseline difference rather than assuming an exact match.
2. **Compare semantic and hybrid MRR.** Build a table of C/E/F semantic and hybrid passage MRR. Explain why the strongest semantic cell is not the strongest hybrid cell.
3. **Investigate the strongest semantic versus hybrid configuration.** Compare E and F query by query. Identify the queries whose top results change. Because E and F differ only in tail balancing, ask what part of the pipeline changed for those queries.
4. **Create a document containing a short trailing passage.** Add a section ending in a one-line verification instruction. Compare A and B token counts and line ranges. Does the boundary move? Does the source text change?
5. **Compare balanced and unbalanced retrieval.** Create a public-labeled query whose required span crosses the split. Measure Recall@K, MRR and procedural completeness separately.
6. **Place identical instructions under different headings.** Put the same paragraph under two equipment headings. Query one heading. Does context disambiguate? Does it also change the duplicate-document count?
7. **Investigate contextual BM25 term-frequency changes.** Add a repeated title/heading term and inspect the audit's document frequency and total frequency before and after. Does the ranking change because of the term, the IDF, or length?
8. **Measure contextual token overhead.** Compute embedding input tokens and persisted bytes for A, C, D, E and F. Separate metadata growth from BM25 term growth. Confirm that embedding dimensions and passage counts are unchanged.
9. **Inspect context-only identifier matches.** Add an identifier only to a heading-only parent. Query it. Check exact hybrid found/absent, semantic/BM25 context-only results and the source line ranges.
10. **Compare procedural completeness and ordinary passage relevance.** Find a query for which a passage is relevant by section label but incomplete by source span. Explain why the two metrics disagree.
11. **Measure duplicate-document retrieval.** Compute the top-five duplicate mean before and after context. Inspect which additional passages are relevant sections and which appear redundant. Do not infer user value from the duplicate count alone.
12. **Compare persisted index sizes.** Build A, C, D, E and F in separate caches. Inspect `index inspect`. Explain the difference between the semantic JSON estimate and the persisted cache footprint.
13. **Evaluate a small collection of your own technical documents.** Write labels before running candidates, include negatives/identifiers/procedural spans, and measure the cost of each configuration. Do not use the private development collection tree without authorization.
14. **Propose an alternative contextual enrichment strategy and test it.** Examples: use only the current heading for BM25, use a smaller prefix budget, deduplicate repeated title terms, or add a document-type policy. Report both improvements and regressions.

## 25. Conclusion

The evidence supports the following conclusions, at the scale and conditions tested:

- **Passage construction materially affects retrieval usefulness.** A relevant section can be split into a high-scoring short tail and an incomplete body. Procedural completeness detects a failure that ordinary passage relevance does not.
- **Deterministic heading context can improve retrieval without generative inference.** The semantic and BM25 channels can use actual source headings, with token-budget checks and source provenance, without a hosted generation service.
- **Semantic and lexical retrieval can benefit from different representations.** C and E reach semantic passage MRR 0.804; D/E/F reach BM25 passage MRR 0.899. Independent channel settings are justified by the observed differences.
- **The strongest individual retrieval configuration is not necessarily the strongest combined one.** F has the strongest hybrid MRR and procedural completeness, but C/E have stronger semantic MRR. Tail balancing changes the semantic/hybrid balance.
- **Procedural completeness adds information beyond ranking metrics.** The hybrid top-five rate rises from 0.800 to 1.000; B alone already reaches 1.000, so the improvement is primarily a tail effect.
- **Retrieval improvements introduce measurable costs.** F adds 9.9%/18.6% embedding input tokens and 33.7%/34.6% persisted bytes on the public collections and 40.2% persisted bytes in the private acceptance. The added storage is mostly context metadata, not larger embeddings.
- **Context can increase duplicate-document retrieval.** Hybrid duplicate means rise from 2.152 to 2.394; unique relevant document coverage does not improve. Some additional passages are complementary, some are redundant.
- **Exact-identifier correctness needs explicit source grounding.** The source-only exact map keeps accuracy at 1.000 on the public labels while context-only matches remain visible; the heading-only `VLV-310` case is the clearest boundary.
- **Improved controlled benchmarks do not eliminate real-world relevance problems.** The private PRIVATE-Q001 and PRIVATE-Q002 regressions improve, but the PRIVATE-Q004 secondary source remains rank 1 and the direct source leaves the top five.
- **Configuration selection should follow the objective and local evidence.** A remains the default; F is an experimental hybrid/procedural candidate; E is a semantic-priority alternative; C is a simpler semantic-only option. Better experimental numbers do not justify a universal default.

These conclusions are bounded by the small authored collections, the single pinned model, the 48-token budget, the 32-token tail threshold, the lack of independent annotation and the absence of statistical or task-completion studies. The paper supports a careful, measurable approach to passage preparation. It does not claim that contextual enrichment universally improves information retrieval.

## 26. References and supporting evidence

### 26.1 Repository evidence

The empirical claims in this paper are based on the following committed materials. The numerical source is the benchmark artifact; the implementation guide is explanatory, not a substitute for the artifact.

- [Phase 13 benchmark artifact](../../benchmarks/chapter-13-contextual-enrichment.json)
- [Phase 13 sanitized private acceptance](../../benchmarks/chapter-13-raw/private-acceptance.json)
- [Phase 13 implementation guide](../13-contextual-passage-enrichment.md)
- [Phase 13 evaluation harness](../../backend/examples/evaluate_contextual_enrichment.rs)
- [Phase 13 context implementation](../../backend/src/context.rs)
- [Phase 13 tail-balancing and chunking implementation](../../backend/src/chunking.rs)
- [Semantic index and retrieval](../../backend/src/search.rs)
- [BM25 implementation](../../backend/src/bm25.rs)
- [Hybrid RRF and identifier map](../../backend/src/hybrid.rs)
- [Phase 13 directory and persistence compatibility](../../backend/src/directory_index.rs)
- [Phase 13 tests](../../backend/tests/contextual_enrichment.rs)
- [Supplemental dataset README](../../datasets/contextual-enrichment/README.md)
- [Supplemental queries](../../datasets/contextual-enrichment/queries.json)
- [Phase 11 chunking benchmark](../../benchmarks/chapter-11-chunking.json)
- [Phase 11 guide](../11-heading-aware-chunking.md)
- [Phase 12 persistence benchmark](../../benchmarks/chapter-12-persistence.json)
- [Phase 12 guide](../12-persistent-directory-indexes-and-performance.md)
- [Run, test and environment guide](../RUN-AND-TEST.md)
- [Chart and diagram generator](charts/generate_contextual_enrichment_charts.py)
- [Boundary verification data](charts/contextual-boundaries.json)
- [Phase 13A white paper register](README.md)

### 26.2 Previous SemanticBench-RS papers

- [*Numerical Parity Does Not Guarantee Retrieval Accuracy*](semantic-search-paraphrase-sensitivity.md) — the earlier paraphrase-sensitivity white paper (Chapters 4–5); its file is not number-prefixed in the repository.
- [*The Impact of Document Structure and Chunking Strategy on Semantic, Lexical and Hybrid Information Retrieval*](02-document-structure-and-chunking-strategy.md) — Paper 02, Phase 11A.
- *Searching for meaning, words and identity: SemanticBench: A local retrieval research platform for manufacturing documents* — unnumbered Word research-baseline overview (`SemanticBench-White-Paper.docx`).
- *Searching for meaning versus matching text: A SemanticBench case study in retrieval behavior and identifier accuracy* — unnumbered Word case study (`SemanticBench-Retrieval-Behavior.docx`).

No Markdown white paper numbered `03` is committed in this repository. The Phase 12 persistence findings are documented in the Phase 12 guide and benchmark; this paper does not invent a missing paper. The Phase 13A paper retains the requested identifier `04`.

### 26.3 Tutorial chapters

The tutorial provides the implementation background for readers who wish to build the system: [Chapter 04](../../tutorial/04-embedding-correctness-and-parity.md) (embedding parity), [Chapter 05](../../tutorial/05-semantic-document-search.md) (semantic search), [Chapter 06](../../tutorial/06-bm25-keyword-search.md) (BM25), [Chapter 07](../../tutorial/07-axum-rest-api.md) (API), and [Chapter 08](../../tutorial/08-nextjs-search-interface.md) (frontend). The phase guides [09](../09-identifier-aware-hybrid-retrieval.md), [10](../10-configurable-document-directory.md), [11](../11-heading-aware-chunking.md), [12](../12-persistent-directory-indexes-and-performance.md) and [13](../13-contextual-passage-enrichment.md) extend beyond the numbered chapters. The [tutorial index](../../tutorial/README.md) records the observed environment and chapter instructions.

### 26.4 External technical references

The following external works provide background for the algorithms and evaluation concepts used in the paper. They were not used to fabricate project measurements.

- Vaswani, A., Shazeer, N., Parmar, N., Uszkoreit, J., Jones, L., Gomez, A. N., Kaiser, Ł., and Polosukhin, I. (2017). *Attention Is All You Need.* NeurIPS 2017. arXiv:1706.03762.
- Devlin, J., Chang, M.-W., Lee, K., and Toutanova, K. (2018). *BERT: Pre-training of Deep Bidirectional Transformers for Language Understanding.* arXiv:1810.04805; NAACL 2019.
- Reimers, N., and Gurevych, I. (2019). *Sentence-BERT: Sentence Embeddings using Siamese BERT-Networks.* arXiv:1908.10084; EMNLP-IJCNLP 2019.
- Robertson, S., and Zaragoza, H. (2009). *The Probabilistic Relevance Framework: BM25 and Beyond.* Foundations and Trends in Information Retrieval, 3(4), 333–389.
- Cormack, G. V., Clarke, C. L. A., and Buettcher, S. (2009). *Reciprocal Rank Fusion outperforms Condorcet and individual Rank Learning Methods.* SIGIR 2009, 758–759.
- Carbonell, J., and Goldstein, J. (1998). *The Use of MMR, Diversity-Based Reranking for Reordering Documents and Producing Summaries.* SIGIR 1998, 335–336.
- Voorhees, E. M. (1999). *The TREC-8 Question Answering Track Report.* TREC 1999, NIST.
- Manning, C. D., Raghavan, P., and Schütze, H. (2008). *Introduction to Information Retrieval.* Cambridge University Press.
- Hugging Face. [Model card: sentence-transformers/all-MiniLM-L6-v2](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2), pinned revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`; [Tokenizers](https://huggingface.co/docs/tokenizers); [Candle](https://github.com/huggingface/candle).

### 26.5 Revision links

The Phase 13 implementation, accepted evidence and final documentation are available at the tested revisions:

- [Starting revision `e1a8fc6`](https://github.com/jroneil/SemanticBench-RS/tree/e1a8fc6)
- [Implementation revision `0fa8a58`](https://github.com/jroneil/SemanticBench-RS/tree/0fa8a58)
- [Accepted evidence revision `9b014aa`](https://github.com/jroneil/SemanticBench-RS/tree/9b014aa)
- [Final Phase 13 documentation revision `037e6c8`](https://github.com/jroneil/SemanticBench-RS/tree/037e6c8)

The benchmark artifact records `tested_git_revision: 9b014aa` and `git_worktree_dirty: false`. The artifact and Phase 13 guide were committed at `037e6c8`. This Phase 13A white paper, its charts and the documentation links are committed after that revision; the paper's own commit is not one of the five Phase 13 completion revisions.

## 27. Publication and organization

This paper is registered in the [white paper register](README.md) as Paper 04 with its title, publication date, abstract, related tutorial chapters, supporting benchmark artifacts and reproducibility instructions. The register also records the existing Paper 02 and the earlier unnumbered papers, and states that no Markdown paper numbered `03` is committed. The two unnumbered Word overviews remain in the repository as research-baseline and case-study documents; they are not renumbered or replaced.

The new paper is linked from:

- the root [README](../../README.md), within the project's three complementary learning paths;
- the [tutorial index](../../tutorial/README.md), so readers moving from implementation to research can find it;
- the [Phase 13 implementation guide](../13-contextual-passage-enrichment.md), as the standalone analysis of its evidence;
- the [benchmark methodology](../BENCHMARK-METHODOLOGY.md), as the research write-up associated with the Phase 13 protocol.

Existing links to the paraphrase-sensitivity paper, Paper 02, the Phase 11/12 guides and the historical artifacts are preserved. The root README continues to explain the three paths: building through the tutorial, reproducing development through preserved prompts and investigating through white papers and reproducible experiments. The [Phase 13A research prompt](../../prompts/13a-contextual-passage-enrichment-whitepaper.md) is preserved with the paper. The paper does not change the application default, the synthetic demonstration, any historical benchmark result, the relevance labels or the Phase 13 implementation behavior.

The paper was written for independent GitHub publication. It includes the tested revisions, artifact links, reproducibility commands, reproduction boundaries for the private acceptance, negative findings and limitations. It does not include private query text, source text, document titles, filenames, relative paths or absolute paths.

## 28. Verification and revision provenance

### 28.1 Completion revisions

| Role | Revision | Evidence |
|---|---|---|
| Starting revision | `e1a8fc6` | Phase 12 benchmark evidence |
| Phase 13 implementation | `0fa8a58` | Implementation, dataset, tests and harness |
| Accepted evidence | `9b014aa` | Sanitized private acceptance and guide updates |
| Benchmark tested revision | `9b014aa` | Benchmark artifact `tested_git_revision`; `git_worktree_dirty: false` |
| Final Phase 13 documentation | `037e6c8` | Benchmark artifact and Phase 13 guide |
| Phase 13A white paper | New commit after `037e6c8` | This paper, charts, register and links |

The benchmark artifact's `tested_git_revision` is `9b014aaeb2c88875a4650f3dcfe1e1549b5f8d36`; the implementation feature code was introduced at `0fa8a58`; the final Phase 13 artifact and guide are at `037e6c8`. The Phase 13A paper is a separate documentation phase and is not part of the five reported Phase 13 completion revisions.

### 28.2 Discrepancy and clarification notes

The paper checked its numbers against the committed artifact and raw sanitized evidence. The following items are recorded explicitly:

1. **Phase 11 baseline representation.** The Phase 13 baseline reproduces every Phase 11 retrieval metric and query result, but `semantic_index_json_bytes` differs by 47 bytes (384,640 historical versus 384,687 current). This is the Phase 12 SHA-256 fingerprint representation change; the historical artifact is preserved. The baseline is not reported as an exact byte match.
2. **Relative-improvement rounding.** The approximate 10.5% semantic and 12.7% BM25 relative changes in the study summary come from the three-decimal display values. Using unrounded artifact values gives 10.42% and 12.75% (which would round to 10.4% and 12.8% at one decimal). The tables report both. The hybrid (16.32%) and procedural (25.00%) values agree at the shown precision.
3. **PRIVATE-Q004 private row.** The Phase 13 guide's accepted-evidence table originally printed the F PRIVATE-Q004 direct-source rank as `2→2`. The sanitized raw records A rank 2 and F rank `null`, with `baseline_rank2_in_candidate_top5: false`; F leaves the direct source out of the top five while a secondary source remains rank 1. This paper uses the raw values, and the guide entry is corrected. The negative finding is stronger, not weaker.
4. **Naturally short example.** The Phase 13 guide originally mentioned a `Call the shift lead.` naturally short example alongside Pump emergency stop. That one-line fixture is in the implementation tests, not in the public supplemental collection. The public naturally short examples used in section 4 are Pump emergency stop and Quarantine. The guide wording was corrected in Phase 13A so the test fixture is identified as such.
5. **White paper register.** The repository had no `docs/whitepapers/README.md` at the start of Phase 13A. It is created to register Paper 04 and the existing papers, including the absence of a numbered `03`. The existing papers and links are preserved.
6. **Identifier outside-section counts.** The Phase 13 guide's context-audit bullets originally printed 0 BM25 outside-section results for D/E/F. The artifact records 1 for BM25 and hybrid in every supplemental configuration, and semantic outside-section counts of 0 for A/D and 1 for B/C/E/F. The outside count includes identifier-bearing results that are not context-only; it is distinct from the context-only count. The guide paragraph and this paper's Table 9.13 were corrected from the artifact. The context-only counts themselves were unchanged (5 semantic for C/E/F, 5 BM25 for D/E/F, 0 hybrid).

### 28.3 Verification performed

- The Phase 13A verification reran the public `evaluate_contextual_enrichment` harness at the Phase 13 code state (HEAD `037e6c8`) with Phase 13A documentation changes in the worktree. It compared the deterministic primary and secondary metrics, passage statistics, context identifier audits, duplicate counts, Phase 11 baseline reproduction and the sanitized private section; these matched. The rerun's costs, timings, source-load timings, `tested_git_revision` and `git_worktree_dirty` were expected to differ and were not treated as equality checks. The rerun wrote a temporary artifact; the committed artifact remains tested at `9b014aa`. (The exact rerun command and revision are recorded in the Phase 13A completion report.)
- The chart generator was rerun from the committed benchmark, sanitized private file and boundary JSON; the seven SVGs were regenerated and visually checked for label overlap and layout.
- The focused contextual enrichment tests (4) and the full Rust suite (71 tests) passed at the Phase 13 code state; `cargo fmt --check` and Clippy passed. The specific test counts and commands are in [docs/RUN-AND-TEST.md](../RUN-AND-TEST.md) and the Phase 13 guide.
- The commands in section 21 use the actual environment variable names, harness flags, test targets and chart script. The controlled harness is the primary public reproduction; the manual A-F server function is a convenience for UI comparison. The private acceptance requires authorized source access and is not a public reproduction target.
- No application behavior, retrieval algorithm, chunking behavior, context behavior, default configuration, relevance label or historical benchmark result was changed by Phase 13A. Only the white paper, its charts and reproducibility data, the white paper register, documentation links/corrections and the Phase 13A development prompt were added. The pre-existing relocation of the Phase 11A prompt (identical content) was committed separately; it did not change application behavior.
- No push was performed. Phase 14 was not started.

### 28.4 Remaining questions

The paper leaves the following as open research questions rather than answered claims: whether the effects hold on a larger independently annotated collection; whether the semantic-versus-hybrid trade-off persists across embedding models and context budgets; whether document-type and authority metadata can resolve the PRIVATE-Q004 failure; whether duplicate grouping improves unique coverage without losing procedural completeness; whether a local reranker improves operational usefulness enough to justify its cost; and whether any of these changes improve a real user's task completion or a RAG system's answer faithfulness. Those are Phase 14+ questions and are not implemented or claimed here.
