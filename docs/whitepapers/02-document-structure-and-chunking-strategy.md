# The Impact of Document Structure and Chunking Strategy on Semantic, Lexical and Hybrid Information Retrieval

## An Experimental Study Using Rust, Hugging Face, Candle and Technical Manufacturing Documentation

**Author:** Joe ONeil  
**Project:** SemanticBench-RS  
**Publication date:** December 15, 2026  
**Tested Git revision:** `e3b546f0452452107f6122e5c40c5cd076ecfadb` (Phase 11)  
**Paper version:** 1.0  
**Status:** Technical white paper — Phase 11A  
**Repository:** [https://github.com/jroneil/SemanticBench-RS](https://github.com/jroneil/SemanticBench-RS)

## Abstract

A retrieval system can return the right document while missing the passage that contains the answer. This paper examines whether document chunking—the process of dividing a source document into embedded and indexed passages—changes that outcome. Using SemanticBench-RS, a native Rust, CPU-only retrieval application built on Hugging Face tokenizers and Candle, we compare five chunking configurations on a 10-document, 29-query fictional manufacturing documentation collection. Two strategies are evaluated: fixed-token windows (128 content tokens, with 0 or 16 tokens of overlap) and Markdown heading-aware sections (128 content tokens with 0 or 16 overlap, and 254 content tokens with 32 overlap). The embedding model, query labels and semantic (embedding), BM25 (keyword) and hybrid retrieval algorithms are held constant.

Heading-aware chunking at 128 tokens with no overlap produced the strongest controlled passage-level results. Passage Recall@1—the fraction of labeled sections represented by the top-ranked result—increased from 0.500 to 0.910 for semantic retrieval, 0.350 to 0.820 for BM25 and 0.430 to 0.870 for hybrid retrieval. Hybrid MRR@10—the mean reciprocal rank of the first relevant result within the top ten—rose from 0.660 to 0.960. Document-level Recall@1 was already at or near 1.000 in most configurations; the lowest observed value was 0.920. Identifier detection accuracy was 1.000 for every configuration, but fixed-token configurations returned identifier-bearing passages outside their labeled sections more often; heading-aware configurations returned none. Overlap did not improve passage retrieval in this dataset. Fixed-token 128/16 reduced exact-identifier passage Recall@1 to 0.000 and exposed an implementation-level boundary interaction that produced eleven 6–16-token near-duplicate passages in one document.

The main trade-off is indexing cost. On the 10-document collection, heading-aware 128/0 increased index build time from 3,204 ms to 3,628 ms and estimated passage payload from 129,128 to 150,295 bytes. In a separate read-only acceptance run on a 1,126-document private technical documentation tree, chunking only took about 22 times longer for heading-aware than fixed-token (232.8 s versus 10.6 s), and the selected candidate produced 19,369 passages instead of the historical 16,612. The real-world acceptance observed relevant material in the top five for all six queries, but also top-rank regressions, including a 13-token trailing passage ranking first for a reversal how-to query.

The study is small and its labels were not independently cross-annotated. It also uses section-level labels aligned with heading boundaries, and the heading-aware advantage may be partly a measurement alignment effect. The findings support treating document preparation as a first-class retrieval concern, measuring document-level and passage-level outcomes separately, and designing retrieval systems with explicit passage provenance. They do not establish that heading-aware chunking universally outperforms fixed-token chunking.

## 1. Introduction

This paper is both an experimental report and an educational resource for SemanticBench-RS, an open-source, tutorial-first reference implementation that runs a Hugging Face embedding model locally in Rust. It is intended to be readable by a software engineer who has not previously worked with SemanticBench-RS or with information-retrieval evaluation.

Technical documentation is operational infrastructure. A manufacturing team may rely on it to receive material, investigate a failed inspection, approve a stock count, restore a database or decide whether a production deployment is ready. Searching that documentation is not a toy problem: the answer may be a short procedure buried in a long Markdown page, a table row, a code example or a single record of an authorization decision.

Most retrieval systems do not index a whole document as one vector. They divide the document into smaller units and then embed, index and rank those units. This paper calls those units **passages**. Passage-level indexing has several practical motivations:

- An embedding model accepts a limited number of tokens, so long documents must be split.
- A single embedding over a long document averages many unrelated topics into one vector.
- Ranking a smaller unit lets the system return the relevant part of a document instead of an entire page.
- Smaller passages reduce the amount of text a person or downstream component must inspect after a hit.

The unit boundaries are a design decision. A fixed token window can end in the middle of a sentence, list, table or section. A heading-aware strategy can preserve a section's heading and body together, but it can also create very short trailing passages or lower-level fragments. Neither strategy is automatically correct. The choice changes which text is semantically and lexically coherent, how many competing passages exist, and what context accompanies each result.

Model input limits make the choice unavoidable. The model used in SemanticBench-RS is configured with a 256-token input window. The tokenizer also adds two special tokens. A passage can therefore contain at most 254 content tokens in the current implementation. A document longer than that must be divided, and every division creates a policy question about what belongs together.

Passage boundaries also affect exact references. An identifier such as `RCV-204` can be split into several subword tokens by the embedding tokenizer. The lexical tokenizer in SemanticBench-RS preserves the identifier as one lowercase token, but the semantic index does not know that it is an identity rather than a collection of word pieces. The hybrid retrieval layer in this project handles exact identifiers separately, but it can only constrain passages that actually contain the identifier. If a long identifier-bearing section is divided poorly, the system may find the identifier in a chunk that carries the wrong section context.

This distinction matters even when the document is found. A search can return the correct document while ranking the wrong passage first. Document-level evaluation records that success; passage-level evaluation records its limitation. In the controlled experiment reported here, fixed-token 128/0 semantic retrieval found the relevant document at Recall@1 = 1.000, but found the labeled section at Recall@1 = 0.500. Human readers would see the right document and still have to scan for the answer. The two evaluation levels are therefore measuring different user experiences.

### 1.1 Why this is separate from embedding correctness

An earlier SemanticBench-RS white paper, [*Numerical Parity Does Not Guarantee Retrieval Accuracy*](semantic-search-paraphrase-sensitivity.md), examined whether a native Rust implementation reproduced a Python Sentence Transformers reference and whether the resulting semantic search was stable under paraphrasing. The implementation achieved close numerical agreement, including exact tokenization agreement and a maximum embedding component difference of approximately 2.12 × 10⁻⁷ on the tested inputs. Yet two queries expressing a similar supplier-quality problem produced materially different rankings; the most directly applicable supplier-rejection procedure ranked first for one query and fell outside the top five for the other.

That study established a useful separation:

1. **Implementation correctness** asks whether the model produces the expected numerical vector for a given input.
2. **Retrieval effectiveness** asks whether the combined system—corpus, document preparation, embeddings, index, ranking and query formulation—returns the material a user needs.

Both matter, but they are not the same property. Numerically correct embeddings can be computed over poorly chosen passages. A model upgrade can improve a similarity score without recovering a heading, an identifier or a procedure step that was separated by an earlier boundary. This paper holds the embedding implementation fixed and changes only the document preparation policy. The resulting differences are therefore evidence about retrieval design, not about inference correctness.

The project's Phase 09 hybrid retrieval study is also relevant context. It combined semantic and BM25 rankings with reciprocal rank fusion and made exact identifiers a hard constraint on an 18-query exploratory set. In that earlier comparison, hybrid retrieval achieved Recall@1 = 0.864, Recall@5 = 0.939 and MRR@10 = 0.932, compared with semantic Recall@1 = 0.591 and BM25 Recall@1 = 0.682. Hybrid found every known identifier in the match set, while missing-identifier queries were not falsely reported as exact matches. Those results supported keeping the hybrid layer for the present study. They did not test document segmentation, because the earlier synthetic corpus represented each document as one passage.

Phase 10 then added in-memory directory indexing with a fixed-token, 128-token, zero-overlap policy. Its acceptance run indexed a private ForgeLogicWorks documentation tree into 16,612 passages and evaluated a small set of qualitative queries. That phase made the directory, file-type, source-path and safety rules concrete, but it did not compare alternative segmentation policies. Phase 11 introduced configurable fixed-token and heading-aware chunking, the passage-context metadata, and the controlled evaluation used in this paper. This white paper (Phase 11A) is a standalone analysis of that evidence.

### 1.2 Scope and hypotheses

The controlled study compares five configurations on one public, entirely fictional documentation collection. All five use the same model, the same tokenizer, the same 10 documents, the same 29 queries, the same relevance labels and the same semantic, BM25 and hybrid ranking implementations. The only changed variables are the chunking strategy, the content-token target and the overlap setting.

The study tests the following hypotheses:

- Preserving heading structure will improve passage-level retrieval while document-level retrieval remains close to its existing level.
- A small overlap may help when relevant text crosses a boundary.
- Semantic and lexical search may respond differently to heading-aware boundaries.
- Heading-aware chunking may improve the section context of exact-identifier results even when identifier detection is already correct.
- Structure-aware preparation will increase indexing cost.
- A controlled improvement may or may not transfer to a larger, unlabeled real-world documentation tree.

These are hypotheses, not conclusions. In particular, the sixth question cannot be answered definitively by this study: the real-world acceptance has no relevance labels, was run on one private collection, and had limited query coverage. The paper reports both the controlled gains and the real-world cases where the candidate's top result became less useful. It also describes a measurement issue that may make the controlled result more favorable to heading-aware chunking than a deployment would be: the public labels are section heading paths, which are the same structural unit the heading-aware strategy preserves.

The paper contributes:

1. A controlled comparison of fixed-token and heading-aware chunking across semantic, BM25 and hybrid retrieval.
2. Separate document-level and passage-level measurements, including exact-identifier context and duplicate-document behavior.
3. A worked, reproducible example of how the actual implementation divides two public fictional procedures.
4. An analysis of why overlap did not improve this dataset, including a concrete overlap cascade discovered by inspecting the chunks.
5. An exploratory real-world acceptance report that includes unfavorable outcomes.

The accompanying Phase 11 implementation guide is [docs/11-heading-aware-chunking.md](../11-heading-aware-chunking.md). The committed benchmark artifact is [benchmarks/chapter-11-chunking.json](../../benchmarks/chapter-11-chunking.json).

## 2. Technical background

This section introduces the retrieval components and measurements needed to interpret the results. Readers already familiar with sentence embeddings, BM25 and information-retrieval metrics may skip to the research questions and then return to the metric definitions in Section 2.6.

### 2.1 Tokenization and the model window

A tokenizer converts text into the sequence of integer identifiers expected by the model. The model does not see words as human readers see them. It sees a sequence of tokens, including special tokens that mark the beginning and end of a sequence.

SemanticBench-RS uses the tokenizer associated with `sentence-transformers/all-MiniLM-L6-v2`. For example, under the tokenizer used in this study, the identifier `RCV-204` is represented as:

```text
[CLS]  rc  ##v  -  204  [SEP]
```

The four content subword pieces are `rc`, `##v`, `-` and `204`. The `[CLS]` and `[SEP]` tokens are added by the tokenizer. The exact token sequence is a property of the fitted WordPiece vocabulary and can change between model revisions; the revision is pinned in the repository.

The project's BM25 tokenizer behaves differently. It lowercases Unicode alphanumeric runs and keeps an ASCII hyphen when it sits between alphanumeric characters. Under that tokenizer, `RCV-204` becomes the single token `rcv-204`. That difference is one reason semantic and lexical retrieval can disagree on identifier queries. The hybrid identifier layer adds an exact normalized-string constraint rather than relying on either tokenizer's view of identity.

The model's published sentence-transformer configuration specifies a maximum sequence length of 256 tokens. The tokenizer adds `[CLS]` and `[SEP]`, so a passage with the maximum content budget contains 254 content tokens. The underlying BERT configuration declares a larger positional capacity (512 positions), but this project uses the model's published sentence-embedding window of 256 and hard-codes that limit in the Rust loader. The 254-token content limit is therefore a deliberate application limit, not a claim that the model architecture cannot accept longer sequences. Changing the model window would be a separate model-configuration experiment and was not part of Phase 11.

When chunking, SemanticBench-RS clones the tokenizer and disables padding and truncation so it can inspect exact passage boundaries. During inference, padding and truncation are configured for the 256-token model window. The chunker checks candidates both without special tokens against the content budget and with special tokens against the model window. This is why a candidate with 254 content tokens is accepted while one with 255 content tokens is rejected.

### 2.2 Embeddings and cosine similarity

An embedding model maps a token sequence to a fixed-length vector. The MiniLM model used here produces a 384-dimensional vector. The Rust implementation obtains token hidden states, mean-pools them using the attention mask, and L2-normalizes the pooled vector. Queries undergo the same process.

Cosine similarity compares two vectors by the cosine of the angle between them:

```text
cosine(u, v) = (u · v) / (||u|| · ||v||)
```

Because both vectors are L2-normalized in this implementation, their norm is 1 and the cosine similarity simplifies to the dot product `u · v`. Semantic retrieval computes that dot product between the normalized query vector and every indexed passage vector, sorts the scores in descending order, and returns the top K. The scan is exact over the in-memory passages; there is no approximate nearest-neighbor index or reranking model.

The score is a similarity value, not a probability that a passage is correct. A score of 0.8 does not mean an 80% chance of relevance. The first white paper made the same point about the paraphrase experiments; the present paper uses rankings and labeled relevance rather than interpreting cosine values as confidence.

### 2.3 BM25

BM25 is a lexical ranking function. It rewards query terms that appear in a passage, weights rare terms more strongly, and normalizes for passage length. The implementation uses the standard BM25 form with `k1 = 1.2` and `b = 0.75`:

```text
score(D, Q) = Σ over query terms t:
    IDF(t) * f(t, D) * (k1 + 1)
    / ( f(t, D) + k1 * (1 - b + b * |D| / avgdl) )

IDF(t) = ln(1 + (N - df(t) + 0.5) / (df(t) + 0.5))
```

Here `D` is a passage, `Q` is the set of query terms, `f(t, D)` is the term frequency in the passage, `|D|` is the passage length, `avgdl` is the average passage length, `N` is the number of passages, and `df(t)` is the number of passages containing the term. The implementation sums the positive contributions of query terms and discards passages with a score of zero.

BM25 operates on tokenized text. It does not use the embedding model. Its interpretation of a term is exact after lowercasing and tokenization, which is useful for names, part numbers and procedure codes when the query uses the same spelling. It does not understand synonyms or paraphrases.

### 2.4 Hybrid retrieval

Semantic and BM25 scores use different scales. Adding a cosine similarity to a BM25 score would be arbitrary unless a calibrated combination had been validated. SemanticBench-RS instead uses reciprocal rank fusion (RRF):

```text
RRF(p) = Σ over component rankings r:
    1 / (k + rank_r(p))
```

The implementation uses `k = 60` and component rankings from the full semantic and full positive-score BM25 result lists. For example, a passage ranked second by semantic search and fifth by BM25 receives:

```text
1 / (60 + 2) + 1 / (60 + 5)
= 0.016129 + 0.015385
= 0.031514
```

The RRF value is not a cosine similarity and is not a BM25 score. It is a rank-fusion score. The implementation then sorts by fused score with deterministic tie-breaking.

Exact identifiers are a separate layer. A query containing an identifier-shaped token is classified as identifier-only or mixed. For an identifier-only query, only passages containing every requested identifier are eligible. If no passage contains the identifier, the hybrid result is explicitly empty and reports `found: false`; this is not an error and not a nearest-neighbor claim. For a mixed query, the identifier constraint still applies, but eligible passages are ordered using the fused semantic and BM25 evidence. The identifier map is built from passage text, document titles and document IDs. It does not change the semantic vectors or the BM25 indexed terms.

### 2.5 Chunking terminology

**Fixed-token chunking** cuts a document into windows of a chosen token budget. The implementation uses token offsets from the original document and prefers sentence or paragraph boundaries when a useful boundary lies near the end of a window. It then verifies that retokenizing the sliced text does not exceed the budget. A passage boundary can still land inside a long sentence, list or table.

**Overlap** repeats a tail of one window at the start of the next. If a window ends at token 128 and the overlap is 16, the next window starts at token 112. The intent is to keep context that would otherwise be separated by the boundary. The cost is duplicated content, more passages and more opportunities for the same document or identifier to appear in multiple top-K slots.

**Heading-aware chunking** uses Markdown structure. It parses headings, paragraphs, lists, tables and fenced code blocks. A top-level heading begins a section; deeper headings create nested sections and parent paths. The implementation keeps a section's heading and first body block together, packs subsequent blocks while they fit, and falls back to safe token or line boundaries when a block or section is too large. Heading-only sections are not emitted as standalone passages, but their headings remain in descendant heading paths. The chunk text is a slice of the original source; no generated summary or synthetic answer is inserted.

The heading-aware strategy can still split a long section. It does not have a minimum passage length. That is important because a short trailing fragment can look syntactically valid while carrying too little context to be useful on its own.

For plain-text documents, the implementation does not interpret Markdown headings. It treats blank-line-separated paragraphs as the structural units and produces passages deterministically with no heading hierarchy. The public labeled collection contains Markdown documents only; the plain-text fallback is covered by automated tests rather than by the main retrieval experiment.

### 2.6 Retrieval units and evaluation metrics

A **document-level** metric treats a document as retrieved if any returned passage belongs to it. A **passage-level** metric records whether the returned passage belongs to the specific labeled section. The two levels answer different questions:

- Document-level: "Did the system find the source document?"
- Passage-level: "Did the system find the part of the document that addresses the question?"

The controlled evaluation uses section-level relevance as the passage-level unit. A label is a pair `(document_id, heading_path)`. At runtime, a result is a section hit when its `document_id` matches and its stored heading path exactly equals the labeled heading path. The implementation uses heading paths, not text-overlap heuristics, to decide this match. This makes the measurement reproducible, but it also creates a construct-validity issue: a fixed-token passage might contain some of the relevant section's text while its heading path points at the previous section. Such a result is counted as a section miss even if the text is present. The consequences are discussed in Sections 7 and 14.

For each answerable query `q`, let `R(q)` be the set of labeled relevant items (documents or sections), and let `T_K(q)` be the unique relevant items represented in the top K results. Recall@K is:

```text
Recall@K(q) = |R(q) ∩ T_K(q)| / |R(q)|
```

The reported value is the macro-average across answerable queries:

```text
Recall@K = (1 / |Q|) * Σ_q Recall@K(q)
```

Queries without relevant labels (the two nonexistent-identifier queries and the two unrelated queries) are excluded from the denominator. The controlled experiment has 25 answerable queries for both document-level and passage-level metrics.

Mean Reciprocal Rank at K = 10 is:

```text
MRR@10(q) = 1 / r_q   if the first relevant item has rank r_q <= 10
            0         otherwise
MRR@10 = (1 / |Q|) * Σ_q MRR@10(q)
```

For a document-level MRR, the first result whose document ID is relevant determines `r_q`. For passage-level MRR, the first result whose section label matches determines `r_q`. The benchmark stores Recall@1, Recall@3, Recall@5 and MRR@10. The main text reports Recall@1, Recall@5 and MRR@10; Recall@3 is included in the complete tables.

A worked example makes the difference between the two levels concrete. Suppose a query labels two sections, A and B, both in document X. If the top result is from section A and the third result is from section B, passage Recall@1 is 1/2 = 0.5 and passage Recall@3 is 2/2 = 1.0. Document Recall@1 is 1.0 because both sections belong to the one relevant document. The document was found, but at rank 1 the user still saw only one of the two labeled sections. The same pattern appears in the measured fixed-token 128/0 results: semantic document Recall@1 was 1.000 while passage Recall@1 was 0.500.

The **duplicate-document** measure counts repeated document IDs in the top five. If the top five results belong to documents `[X, X, Y, Z, Z]`, there are two duplicate occurrences (five results minus three unique document IDs). The benchmark reports the mean number of such occurrences per query across all 29 queries. This is a descriptive measure, not a quality judgment by itself: two relevant sections from one long document may legitimately occupy two slots. The measure becomes more concerning when the repeated passages are near-duplicates created by overlap or when they displace another relevant section.

The **identifier accuracy** measure uses the 12 queries with an expected present or absent identifier. For an expected-present query, the hybrid result should report `found: true` and include the expected identifier in its detected set. For an expected-absent query, it should report `found: false`. Accuracy is the fraction of these 12 evaluations that meet the expectation. False positives count absent-expected queries reported as found; false negatives count present-expected queries not correctly found. The benchmark also records **identifier-bearing hybrid results outside labeled sections**: for the ten expected-present queries, it counts returned hybrid results whose identifier match is true but whose `(document_id, heading_path)` is not one of that query's labeled sections. This second measure is about context and provenance, not about whether the identifier exists.

All retrieval metrics use top K = 10. Query latency is measured separately. Index construction and model loading are measured separately from query latency. Section 5 defines those measurements precisely.

## 3. Research questions

The study investigates six questions. Each has a primary comparison or evidence source, summarized in Table 1. The table is a guide to the evidence, not a statement that every question will receive a definitive answer.

| RQ | Question | Primary comparison or evidence |
|---|---|---|
| RQ1 | Does preserving document structure improve passage-level retrieval? | Fixed 128/0 versus heading-aware 128/0, with the same model, documents, queries and retrieval methods |
| RQ2 | Does overlapping adjacent passages improve retrieval accuracy? | Zero-overlap versus 16-token overlap within each strategy; 254/32 heading configuration as a larger-budget case |
| RQ3 | Do semantic and lexical search benefit equally from heading-aware chunking? | Absolute and relative Recall@1 and Recall@5 changes for semantic, BM25 and hybrid retrieval |
| RQ4 | Does heading-aware chunking improve exact-identifier context? | Identifier detection accuracy, identifier-bearing results outside labeled sections, and the six exact-identifier queries |
| RQ5 | What is the computational cost of structure-aware preparation? | Passage counts, index build duration, estimated payload, and a separate chunking-only measurement |
| RQ6 | Do observed improvements transfer to a larger real-world technical collection? | Exploratory read-only acceptance on a private 1,126-document documentation tree; no labeled relevance judgments |

*Table 1. Research questions and their primary evidence.*

The expectations under test were that structure preservation would help passage-level retrieval, that overlap might help boundary-crossing evidence, that semantic and lexical methods might benefit differently, that identifier context would improve even if identifier detection was already perfect, and that structure-aware chunking would cost more. The real-world question was deliberately left open. A finding that heading-aware chunking did not improve, or that its benefits were confined to the controlled label construction, would have been an acceptable research result. The observed results are mixed enough that the paper does not treat RQ6 as resolved.

## 4. Chunking strategies

### 4.1 Implemented configurations

The five evaluated configurations are listed in Table 2. The requested 256-token heading-aware target was reduced to a 254-token content budget because the model's sentence-window limit is 256 tokens including the two tokenizer special tokens.

| ID | Strategy | Requested content target | Actual content budget | Overlap |
|---|---|---:|---:|---:|
| `fixed-128-0` | Fixed-token | 128 | 128 | 0 |
| `fixed-128-16` | Fixed-token | 128 | 128 | 16 |
| `heading-128-0` | Heading-aware | 128 | 128 | 0 |
| `heading-128-16` | Heading-aware | 128 | 128 | 16 |
| `heading-254-32` | Heading-aware | 256 | 254 | 32 |

*Table 2. Evaluated chunking configurations.*

The first four rows separate the effects of structure and overlap at a common 128-token budget. The final row asks whether a larger context window with a larger overlap changes the trade-off. It was not possible to keep the requested 256 content-token target: 256 content tokens plus the two tokenizer special tokens would exceed the 256-token sentence window. The evaluation record stores both the requested target and the actual budget, and `heading-254-32` appears in the benchmark as the adjusted form of the requested 256/32 condition.

The project's Rust `Embedder` constructor configures tokenizer truncation at 256 tokens. The tokenizer adds `[CLS]` and `[SEP]`; no additional generated heading text is prepended to the model input. The passage's heading lines, when present, are part of the source text. The parent heading hierarchy is stored as metadata and is not embedded into the vector. Thus the content budget is the only token-budget variable beyond those two special tokens.

### 4.2 How the two strategies split content

The fixed-token strategy follows the document's token stream. It chooses a window end near the token budget, prefers a nearby sentence or paragraph boundary, and then checks the actual retokenized length of the candidate slice. If the slice would exceed the limit, it reduces the token end rather than truncating or failing. Overlap moves the next start backward by the configured number of tokens. Because the window is token-based, a fixed passage can start in one section and continue into the next; its section metadata is the section that contains the passage start.

The heading-aware strategy parses Markdown with `pulldown-cmark`, including tables, task lists and strikethrough. It treats top-level block boundaries and headings as the structural source. A heading starts a section, and nested headings are represented through the heading hierarchy. A section's heading and first body block are kept together where possible. The remaining paragraphs, lists, tables and fenced code blocks are packed in source order. A section that exceeds the budget is split deterministically, preferring line and block boundaries before falling back to safe token boundaries. The implementation does not silently truncate or insert synthetic text.

For the heading-aware strategy, 16-token overlap is applied only within a section that has been split. It does not cross a heading boundary. That preserves the section identity of the repeated text and prevents a repeated identifier from being attached to a neighboring section. Fixed-token overlap, by contrast, is applied across the document's token stream and can cross section boundaries. Plain-text documents use a deterministic paragraph fallback with no Markdown heading hierarchy.

The two public worked-example documents used below are fictional Larkspur Works procedures from [datasets/chunking/](../../datasets/chunking/README.md). The serialized chunks were generated with `backend/examples/chunking_whitepaper.rs`, which calls the same `chunk_document` implementation as the directory indexer. The JSON files are [chunks-receiving.json](charts/chunks-receiving.json) and [chunks-inspection.json](charts/chunks-inspection.json). They are not benchmark result files; they show exact passage boundaries and source locations.

### 4.3 Worked example: one procedure, five boundaries

The first example is the 83-line public fictional procedure **Receiving and Receipt Reversal**. It has one H1 document title and four H2 sections: "Receiving workflow", "Receiving inspection", "Reversing a posted receipt" and "Returning rejected material". It contains paragraphs, numbered and bulleted lists, tables and exact identifiers. The text is entirely fictional and is part of the public evaluation collection.

Figure 1 shows the actual chunk boundaries produced by the five configurations. Each horizontal bar is one passage; its horizontal extent is its source line range. Translucent bars overlap where passages repeat text. The section boundaries are shown as vertical dashed lines.

![Chunk boundaries for the fictional Receiving and Receipt Reversal procedure](charts/fig-1-chunk-timelines.svg)

*Figure 1. Actual passage boundaries for the public fictional Receiving and Receipt Reversal procedure. Bars are passage line ranges; labels show passage index and content-token count. Fixed-token boundaries can cross the vertical section lines, while heading-aware passages start at section boundaries. The fixed 128/0 configuration ends with a 22-token passage. The heading-aware rows begin at line 3 because the H1-only title section is not emitted as a standalone passage.*

The figure illustrates several behaviors that are easy to describe abstractly and harder to see in a table:

- **Arbitrary fixed boundaries.** The fixed 128/0 row has a passage that starts at line 25 and ends at line 39, including the H2 heading at line 38. Later reading of that chunk includes the next section's heading; the section metadata still points at the section where the chunk starts.
- **Overlapping windows.** The fixed 128/16 row repeats tail text at the beginning of successive passages. The overlapping bands are visible as darker regions.
- **Heading-aware section boundaries.** The heading-aware rows concentrate their boundaries at the H2 lines. The H1 title remains an ancestor heading but does not become a standalone passage.
- **Short trailing passages.** The last fixed 128/0 passage contains 22 tokens, whereas the last heading-aware 128/0 passage contains 84. The difference is visible in the segment lengths; a short passage is not automatically useful, even when it is a valid slice of content.

Table 3 compares the actual chunk counts for the two worked-example documents. The inspection-failure document is examined in more detail in Section 8 because the fixed 128/16 configuration produced 17 passages from its 60 lines, including eleven passages of 6–16 tokens.

| Public document | Fixed 128/0 | Fixed 128/16 | Heading 128/0 | Heading 128/16 | Heading 254/32 |
|---|---:|---:|---:|---:|---:|
| Receiving and Receipt Reversal (83 lines) | 8 | 9 | 8 | 9 | 5 |
| Inspection Failures and CAPA (60 lines) | 6 | 17 | 7 | 8 | 6 |

*Table 3. Actual passage counts for the two public worked-example documents.*

The second example, the 60-line **Inspection Failures and CAPA** procedure, has a deeper hierarchy: an H1 title, an H2 section, three H3 children, and two further H2 sections. Figure 2 shows that hierarchy and a provenance card for one actual heading-128/0 passage. Table 4 lists the metadata shown in the card for that passage: document title, section heading, heading path, source line range, content-token count and chunking strategy.

![Heading hierarchy and passage provenance](charts/fig-2-heading-hierarchy-provenance.svg)

*Figure 2. The heading hierarchy of the public fictional Inspection Failures and CAPA procedure and the metadata carried by one actual heading-128/0 passage. The H1-only title section is not emitted as a standalone passage; its title remains in every descendant heading path.*

| Metadata field | Value for the example passage |
|---|---|
| Source path | `datasets/chunking/docs/quality/inspection-failures.md` |
| Document title | `Inspection Failures and CAPA` |
| Section heading | `Disposition options` |
| Heading hierarchy | `Inspection Failures and CAPA` › `Inspection failure response` › `Disposition options` |
| Source line range | L20–L28, 1-based and inclusive |
| Content tokens | 128 |
| Chunking strategy | `heading` |

*Table 4. Passage metadata for the example `Disposition options` chunk.*

The complete chunk text, including the source excerpt shown in Figure 2, is in [chunks-inspection.json](charts/chunks-inspection.json). The ordering and exact boundaries are deterministic for the pinned tokenizer, model revision and implementation.

These diagrams are illustrative of the mechanism, not additional benchmark samples. The public evaluation collection's 10 documents are the source of the controlled measurements in Section 6.

## 5. Experimental methodology

### 5.1 Environment and model

The controlled experiment uses one embedding model, one tokenizer, one Rust inference stack and one set of retrieval algorithms. Table 5 records the environment and software versions.

| Property | Configuration |
|---|---|
| Model | `sentence-transformers/all-MiniLM-L6-v2` |
| Pinned model revision | `1110a243fdf4706b3f48f1d95db1a4f5529b4d41` |
| Model dimensions | 384 |
| Tokenizer | Hugging Face Tokenizers 0.22.2 |
| Model sequence window | 256 tokens, including two special tokens |
| Maximum content tokens per passage | 254 |
| Rust | 1.100.0 |
| Local inference | Candle 0.11.1, CPU, float32 |
| Model access | `hf-hub` 0.4.3, pinned revision, cached locally |
| Pooling / normalization | Mean pooling over the attention mask; L2 normalization |
| Markdown parser | `pulldown-cmark` 0.13.6 |
| BM25 parameters | `k1 = 1.2`, `b = 0.75` |
| Hybrid fusion | Reciprocal rank fusion, `k = 60` |
| Search execution | In-memory exact semantic scan; exact BM25 inverted index; hybrid in memory |
| Machine | Dell Precision 5820 Tower, Intel Xeon W-2135, 6 cores / 12 threads, 123 GiB RAM |
| Operating system | Linux 7.0.0-48-generic, x86_64 |
| Rust build | Optimized release build |
| Node.js / npm | 24.18.0 / 12.1.0 (frontend verification only) |
| Python | 3.14.4 (chart generation only; standard library) |

*Table 5. Model, software and hardware environment.*

The model was loaded once for the controlled run. The ten-document corpus was loaded before the five indexes were built. Model loading, corpus loading and index construction are recorded separately. The benchmark artifact records `model_load_ms = 112.36` and `corpus_load_ms = 0.81` for the committed run. Index build durations in the result tables start after those steps. No GPU or remote inference service was used.

The sentence-transformer configuration publishes a 256-token maximum sequence length. The underlying BERT configuration declares 512 positions, but the project deliberately uses the published 256-token sentence window and encodes that policy in the Rust model loader. This study does not evaluate a larger window.

### 5.2 Evaluation collection and labels

The public evaluation collection is [`datasets/chunking/`](../../datasets/chunking/README.md). It contains 10 fictional Markdown documents and 29 queries. It was written for Phase 11 and is not a copy of ForgeLogicWorks or any other private documentation. The documents deliberately include nested headings, paragraphs, ordered and unordered lists, tables, fenced code blocks, exact identifiers, similar but unrelated procedures and long sections that require multiple passages.

Table 6 summarizes the query categories. Table 7 summarizes the label structure.

| Category | Queries | Example query |
|---|---:|---|
| Conceptual | 4 | `What happens when an inspection fails?` |
| Procedure | 6 | `How do I reverse a posted receipt?` |
| Section context | 5 | `Under Disposition options, who approves rework?` |
| Exact identifier | 6 | `RCV-204` |
| Mixed identifier | 4 | `What approval is required to reverse a receipt under RCV-204?` |
| Nonexistent identifier | 2 | `ZX-404` |
| Unrelated | 2 | `What is the boiling point of water at sea level?` |

*Table 6. Evaluation query categories and examples.*

The 29 queries divide as follows:

| Label property | Count | Notes |
|---|---:|---|
| Total queries | 29 | All seven categories represented |
| Answerable document queries | 25 | One labeled relevant document per answerable query |
| Answerable passage queries | 25 | Exact `(document_id, heading_path)` labels |
| No-relevant-document queries | 4 | Two nonexistent identifiers and two unrelated questions |
| Identifier-expectation queries | 12 | 10 expected present, 2 expected absent |
| No-identifier queries | 17 | Category examples and unrelated queries |
| Queries with one labeled section | 23 | Includes the 25 answerable queries except the two multi-section cases |
| Queries with more than one labeled section | 2 | One has four sections, one has two |

*Table 7. Evaluation label structure and counts.*

The relevance labels are binary at both levels. A query has explicit relevant document IDs and zero or more relevant sections. A section label is the exact heading path, including the H1 title. A query can therefore have more than one labeled section in the same document, and recall is the fraction of those labeled sections represented in the top K. No graded relevance levels or nDCG measurements are used.

The labels were written during Phase 11 by inspecting the fictional documents. They were frozen before the chunking experiments and are not adjusted for a particular configuration. The same labels were used for all five configurations and all three retrieval methods. The labels were not independently cross-annotated by a second reviewer, and no inter-annotator agreement statistic exists. The controlled results should be read with that limitation.

The public collection contains Markdown documents only. The plain-text fallback is covered by automated tests, but the labeled evaluation does not measure retrieval quality on plain-text files.

### 5.3 Retrieval and indexing

Every configuration indexes the same ten documents with the same retrieval code. The real differences are the passage boundaries, passage counts and, where relevant, the attached heading metadata. The semantic and BM25 indexes use the same passages. If a passage contains no BM25-searchable token, the BM25 builder retains it as an aligned entry with no positive terms rather than dropping it and shifting the remaining passage indices.

The semantic index stores the 384-dimensional normalized embedding for each passage. BM25 stores term frequencies, document frequencies, lengths and an inverted index. Hybrid retrieval builds the identifier map from document IDs, titles and passage text and uses the unchanged semantic and BM25 rankings to compute RRF scores. In identifier mode, the exact identifier set is a hard filter. The final results for each method are sorted deterministically. No reranking model, learning-to-rank stage, query expansion or synonym dictionary is applied.

The test harness reads the full corpus, validates all query labels against the document headings and identifier expectations, and only then builds indexes. The label validation checks that every referenced document exists, every section path exists, every identifier expectation matches the query text and every required category is represented. This keeps labels and implementation in sync.

### 5.4 Measurement definitions and timing

The harness records the following measurements for every configuration:

- **Passage-level metrics:** Recall@1, Recall@3, Recall@5 and MRR@10 over the 25 answerable queries.
- **Document-level metrics:** the corresponding document Recall@1, Recall@3, Recall@5 and MRR@10.
- **Identifier metrics:** accuracy, false positives, false negatives, missing extractions, unexpected identifier detections, identifier-mismatch results and identifier-bearing results outside labeled sections.
- **Duplicate behavior:** total duplicate occurrences in the top five, queries with at least one duplicate, mean duplicate occurrences per query, and mean over queries that returned results.
- **Collection size:** passage count, average content tokens per passage and average passage-text bytes.
- **Index cost:** in-memory index build duration, estimated passage payload and serialized semantic index size.
- **Query latency:** median, p95, minimum, maximum and sample count per retrieval method.

Index build starts after model loading and corpus loading. It includes passage construction, embedding generation, BM25 index construction and hybrid index construction. The estimate of passage payload is the sum of passage text bytes, `384 × 4` bytes of float32 embedding values per passage, and serialized passage metadata. The serialized semantic index size is the length of the JSON serialization of the full immutable semantic index. Neither figure is a process RSS measurement. Directory mode in Phase 11 does not persist a directory index; the serialized size is a useful storage estimate, not a file that the directory backend wrote.

Query latency uses top K = 10 and five timed repetitions after one untimed warm-up call per query and per method. That yields 145 samples per method per configuration (29 queries × 5). The semantic and hybrid measurements include query embedding; the BM25 measurement does not. The hybrid identifier-not-found path returns without embedding the query, so those two absent-identifier queries contribute short hybrid samples. The median and p95 are reported across all samples. Model loading and index loading are not part of query latency.

No statistical significance tests, confidence intervals or power calculations were performed. The results are descriptive measurements on a small, single-annotated collection. Terms such as "improved" or "regressed" in this paper refer to observed differences, not to statistically established effects.

### 5.5 Controls and scope

The variables held constant were:

- the pinned embedding model and tokenizer;
- the 10 documents and 29 queries;
- the relevance labels and identifier expectations;
- the semantic, BM25 and hybrid ranking algorithms and parameters;
- top K = 10 and the five-repetition latency protocol;
- the machine, build configuration, and single-process sequential execution.

The variables changed were:

- the chunking strategy (fixed or heading-aware);
- the content-token budget (128 or 254);
- the overlap setting (0, 16 or 32).

The measurement does not isolate heading-aware chunking from every related design choice. The labels are heading paths, the chunker uses headings, and the evaluation compares a heading-preserving segmentation with a heading-ignoring one. This alignment is a central threat to construct validity and is analyzed in Sections 7 and 14. It is not hidden by the fact that the heading metadata is not embedded: the labels and the passage boundaries both derive from the same heading structure.

The controlled study also does not evaluate the effect of changing the embedding model, reranking algorithm, query expansion, hybrid weights or persistence strategy. Those are separate variables. The single model limits claims about model-independent behavior.

## 6. Controlled experimental results

This section reports the complete measured results for the five configurations. The source of every numeric value is the committed [chapter-11-chunking.json](../../benchmarks/chapter-11-chunking.json). Values are rounded for readability; the benchmark retains full precision. Recall and MRR values are macro-averages over the 25 answerable queries. Duplicate-document means are computed over all 29 queries. The retrieval rank depth is 10, and the duplicate metric uses the top five.

### 6.1 Passage-level retrieval

Table 8 reports passage-level Recall@1, Recall@3, Recall@5 and MRR@10 for every configuration and retrieval method. Figure 3 displays the same Recall@1, Recall@5 and MRR@10 results as grouped bars.

| Configuration | Method | Recall@1 | Recall@3 | Recall@5 | MRR@10 |
|---|---|---:|---:|---:|---:|
| `fixed-128-0` | Semantic | 0.500 | 0.860 | 0.860 | 0.713 |
| `fixed-128-0` | BM25 | 0.350 | 0.710 | 0.830 | 0.585 |
| `fixed-128-0` | Hybrid | 0.430 | 0.790 | 0.790 | 0.660 |
| `fixed-128-16` | Semantic | 0.260 | 0.640 | 0.730 | 0.496 |
| `fixed-128-16` | BM25 | 0.150 | 0.650 | 0.730 | 0.451 |
| `fixed-128-16` | Hybrid | 0.190 | 0.570 | 0.570 | 0.424 |
| `heading-128-0` | Semantic | 0.910 | 0.950 | 0.980 | 0.973 |
| `heading-128-0` | BM25 | 0.820 | 0.960 | 0.970 | 0.903 |
| `heading-128-0` | Hybrid | 0.870 | 0.970 | 0.980 | 0.960 |
| `heading-128-16` | Semantic | 0.870 | 0.970 | 0.980 | 0.953 |
| `heading-128-16` | BM25 | 0.860 | 0.930 | 0.970 | 0.930 |
| `heading-128-16` | Hybrid | 0.870 | 0.970 | 0.970 | 0.960 |
| `heading-254-32` | Semantic | 0.830 | 0.930 | 0.980 | 0.923 |
| `heading-254-32` | BM25 | 0.820 | 0.960 | 0.970 | 0.903 |
| `heading-254-32` | Hybrid | 0.870 | 0.970 | 0.970 | 0.960 |

*Table 8. Passage-level retrieval over the 25 answerable queries. Recall and MRR are macro-averages; MRR is computed at depth 10.*

![Passage-level retrieval quality for the five configurations](charts/fig-3-passage-quality.svg)

*Figure 3. Passage-level Recall@1, Recall@5 and MRR@10 for semantic, BM25 and hybrid retrieval. Metrics are averaged over the 25 answerable queries. Source: [chapter-11-chunking.json](../../benchmarks/chapter-11-chunking.json).*

The main controlled result is visible in every method. Heading-aware 128/0 has the strongest overall passage-level profile: recall is higher than fixed 128/0 at every reported depth and MRR is higher for all three methods. The improvement is not limited to the identifier category. For example, semantic passage Recall@1 rises from 0.500 to 0.910 even though the answerable document labels were one per query; the improvement is about locating the labeled section, not finding a different document.

Fixed 128/16 is substantially worse than fixed 128/0. That direction is the opposite of the hypothesis that overlap would improve retrieval. Heading-aware 128/16 is mixed relative to heading-aware 128/0: BM25 Recall@1 rises from 0.820 to 0.860, while semantic Recall@1 falls from 0.910 to 0.870; hybrid Recall@1 is unchanged at 0.870, and hybrid Recall@5 falls from 0.980 to 0.970. The heading 254/32 configuration does not improve the main ranking outcomes: it uses fewer passages but gives lower semantic and BM25 recall than heading 128/0 and does not exceed its hybrid results.

### 6.2 Document-level retrieval

Table 9 reports document-level results. The document-level label for each answerable query is a single source document; 25 queries are answerable. Document-level retrieval is already close to ceiling, leaving little room for chunking to change it.

| Configuration | Method | Recall@1 | Recall@3 | Recall@5 | MRR@10 |
|---|---|---:|---:|---:|---:|
| `fixed-128-0` | Semantic | 1.000 | 1.000 | 1.000 | 1.000 |
| `fixed-128-0` | BM25 | 0.960 | 1.000 | 1.000 | 0.980 |
| `fixed-128-0` | Hybrid | 1.000 | 1.000 | 1.000 | 1.000 |
| `fixed-128-16` | Semantic | 1.000 | 1.000 | 1.000 | 1.000 |
| `fixed-128-16` | BM25 | 0.960 | 1.000 | 1.000 | 0.980 |
| `fixed-128-16` | Hybrid | 1.000 | 1.000 | 1.000 | 1.000 |
| `heading-128-0` | Semantic | 1.000 | 1.000 | 1.000 | 1.000 |
| `heading-128-0` | BM25 | 0.960 | 1.000 | 1.000 | 0.980 |
| `heading-128-0` | Hybrid | 1.000 | 1.000 | 1.000 | 1.000 |
| `heading-128-16` | Semantic | 1.000 | 1.000 | 1.000 | 1.000 |
| `heading-128-16` | BM25 | 1.000 | 1.000 | 1.000 | 1.000 |
| `heading-128-16` | Hybrid | 1.000 | 1.000 | 1.000 | 1.000 |
| `heading-254-32` | Semantic | 0.920 | 1.000 | 1.000 | 0.953 |
| `heading-254-32` | BM25 | 0.920 | 1.000 | 1.000 | 0.960 |
| `heading-254-32` | Hybrid | 1.000 | 1.000 | 1.000 | 1.000 |

*Table 9. Document-level retrieval over the 25 answerable queries.*

Most configurations have document Recall@1 of 1.000 for semantic and hybrid retrieval. BM25 is 0.960 for three configurations and 1.000 for heading 128/16. The larger-budget heading 254/32 configuration loses document Recall@1 for semantic and BM25, while its hybrid result remains at ceiling. Document Recall@5 and MRR are at or near 1.000 throughout.

Document-level success therefore does not imply passage-level success. Fixed 128/0 semantic retrieval has perfect document Recall@1 = 1.000 while its passage Recall@1 is only 0.500. The same document can provide a semantically similar passage from the wrong section. The user experience is different even though the top-line document hit rate looks strong.

### 6.3 Overlap results

Figure 4 compares the four 128-token conditions across the overlap change. The left panel shows the percentage-point change in passage Recall@1 when 16-token overlap is added to the same strategy; the right panel shows mean duplicate-document occurrences in the top five for all five configurations.

![Measured effect of 16-token overlap](charts/fig-4-overlap-effects.svg)

*Figure 4. Left: change in passage Recall@1 when 16-token overlap is added to fixed-token and heading-aware 128-token chunking. Right: mean duplicate-document occurrences in the top five. Source: [chapter-11-chunking.json](../../benchmarks/chapter-11-chunking.json).*

For fixed-token chunking, adding overlap reduced passage Recall@1 by 24.0 percentage points for semantic, 20.0 for BM25 and 24.0 for hybrid. Recall@5 fell by 13.0, 10.0 and 22.0 percentage points respectively, and MRR fell for all three. The mean duplicate count rose for all three methods, and the number of identifier-bearing results outside labeled sections rose from 5 to 10. These are adverse changes, not merely a redistribution of ranks among equally useful passages.

For heading-aware chunking, the overlap effect was small and mixed. Passage Recall@1 changed by −4.0 percentage points for semantic, +4.0 for BM25 and 0.0 for hybrid. Recall@5 did not change for semantic or BM25 and fell by 1.0 point for hybrid. MRR changed by −2.0, +2.7 and 0.0 points. Heading overlap increased the passage count from 69 to 73 and slightly increased duplicate means, but it did not create outside-labeled identifier results. This is more consistent with a small, boundary-specific effect than with a general retrieval gain.

The 254/32 heading configuration is not a pure overlap comparison: it also changes the token budget from 128 to 254 and the overlap from 0 to 32. It produced the fewest passages (48) and the smallest estimated payload, but its semantic and BM25 passage Recall@1 were lower than heading 128/0's. Its main advantage is structural compactness, not measured retrieval quality.

The fixed-token overlap result is especially important because the eligible overlap was not only a ranking trade-off. Direct inspection of the chunk output found an implementation-level cascade: on one document, a single chosen boundary was reached repeatedly and the 16-token overlap reduced the advance to a few tokens, producing eleven passages of 6–16 tokens. Figure 6 in Section 8 shows that cascade. It accounts for most of the passage-count increase from 57 to 71 for fixed 128/16 and is a serious confound for any general claim about overlap. The heading-aware strategy did not exhibit the same cascade in the controlled corpus, but it still produced short passages and a 13-token tail in the real-world acceptance. Overlap cannot be evaluated as an abstract idea independently of the boundary-selection algorithm that applies it.

### 6.4 Identifier and duplicate results

Table 10 combines the identifier and duplicate summaries. All five configurations had identifier accuracy 1.000, zero false positives and zero false negatives across the 12 expected-present or expected-absent queries. There were no missing extractions, no unexpected identifier detections and no identifier-mismatch results. The table also shows the number of identifier-bearing hybrid results whose section was outside the labeled section(s), and the mean number of duplicate document IDs in the top five.

| Configuration | Identifier accuracy | False positives | False negatives | Identifier results outside labeled sections | Duplicate mean: Semantic | Duplicate mean: BM25 | Duplicate mean: Hybrid |
|---|---:|---:|---:|---:|---:|---:|---:|
| `fixed-128-0` | 1.000 | 0 | 0 | 5 | 2.62 | 1.62 | 1.72 |
| `fixed-128-16` | 1.000 | 0 | 0 | 10 | 3.00 | 1.86 | 1.93 |
| `heading-128-0` | 1.000 | 0 | 0 | 0 | 2.52 | 1.52 | 1.76 |
| `heading-128-16` | 1.000 | 0 | 0 | 0 | 2.55 | 1.55 | 1.83 |
| `heading-254-32` | 1.000 | 0 | 0 | 0 | 2.24 | 1.41 | 1.48 |

*Table 10. Identifier accuracy, identifier-bearing results outside labeled sections, and mean duplicate-document occurrences in the top five. Duplicate means are over all 29 queries; identifier measures use the 12 expected-present or expected-absent queries.*

The identifier and duplicate columns measure different phenomena. Accuracy says whether the hybrid layer correctly determined that an identifier was present or absent. It does not say whether the best passage containing that identifier was ranked first. Fixed 128/0 and fixed 128/16 both detected all identifiers correctly, yet they returned identifier-bearing passages whose section context was not the labeled section: 5 and 10 result occurrences respectively. The heading-aware configurations returned none of these outside-labeled results in the controlled set. Section 8 examines this distinction at query level.

Duplicate document counts are high for semantic retrieval because top-five semantic results can repeatedly come from the same document, especially when that document has several long sections. They are lower for BM25 and hybrid because those methods tend to spread their top ranks across documents. The count is not a direct quality score. It becomes a concern when the duplicate passages are near-duplicates produced by overlap. Overlap increased duplicate means in both strategies, though the increase for heading-aware 128/16 was modest. The number of queries with at least one duplicate ranged from 17 to 29 out of 29, depending on configuration and method.

### 6.5 Collection size, index build and footprint

Table 11 reports the passage and index measurements. The semantic and BM25/hybrid indexes share the same passage set. Build time includes chunk construction, embedding generation, BM25 construction and hybrid index construction, but not model loading or corpus loading. The payload estimate covers passage text, 384 float32 embedding values per passage and serialized metadata. The serialized semantic index is the full JSON serialization of the immutable semantic index for footprint comparison; Phase 11 directory mode does not write that file to disk.

| Configuration | Passages | Avg content tokens | Avg passage bytes | Index build (ms) | Estimated payload (bytes) | Serialized semantic index (bytes) |
|---|---:|---:|---:|---:|---:|---:|
| `fixed-128-0` | 57 | 101.4 | 496.9 | 3,204 | 129,128 | 322,744 |
| `fixed-128-16` | 71 | 94.2 | 463.3 | 3,574 | 158,861 | 400,051 |
| `heading-128-0` | 69 | 83.1 | 405.4 | 3,628 | 150,295 | 384,640 |
| `heading-128-16` | 73 | 84.6 | 413.2 | 3,936 | 159,530 | 407,527 |
| `heading-254-32` | 48 | 121.4 | 593.2 | 4,648 | 113,564 | 276,944 |

*Table 11. Collection size and index construction measurements on the 10-document evaluation collection. Model loading is excluded.*

![Collection size and index construction cost](charts/fig-5-index-cost.svg)

*Figure 5. Passage count, index build time and estimated passage payload for the five configurations. Payload is text plus float32 embeddings plus serialized metadata. Source: [chapter-11-chunking.json](../../benchmarks/chapter-11-chunking.json).*

Heading-aware 128/0 creates 69 passages compared with 57 for fixed 128/0, a 21.1% increase. Its average passage is 18.1% shorter in content tokens and 18.4% shorter in bytes. Its index build is 13.2% longer (3,628 ms versus 3,204 ms) and its estimated payload is 16.4% larger. These are modest increases on the 10-document collection. They do not represent the large-directory case, where repeated boundary searches and many more documents can amplify preparation cost.

The largest-budget heading configuration (254/32) produces the fewest passages and the smallest payload, but the highest index build time in this run. The experiment does not decompose which part of index construction is responsible, so it would be unsafe to attribute that difference to one implementation detail. The same caution applies to the larger real-world build differences discussed in Section 11.

### 6.6 Query latency

Table 12 reports median and p95 query latency. Each method was called five times per query after one warm-up call, producing 145 samples per method per configuration. The timings include query processing, query embedding where applicable, retrieval ranking and response assembly. Model loading and index loading are excluded.

| Configuration | Semantic median / p95 (ms) | BM25 median / p95 (ms) | Hybrid median / p95 (ms) |
|---|---|---:|---:|
| `fixed-128-0` | 68.54 / 81.59 | 0.01 / 0.02 | 70.77 / 82.02 |
| `fixed-128-16` | 70.73 / 83.85 | 0.01 / 0.02 | 70.58 / 83.28 |
| `heading-128-0` | 67.66 / 82.77 | 0.01 / 0.02 | 68.91 / 82.20 |
| `heading-128-16` | 69.07 / 82.54 | 0.01 / 0.03 | 71.07 / 83.98 |
| `heading-254-32` | 69.48 / 81.73 | 0.01 / 0.02 | 70.39 / 82.03 |

*Table 12. Query latency over five repetitions per query after one warm-up. Each row has 145 samples per method; values are median / p95.*

Query latency is dominated by local CPU inference for the semantic and hybrid methods. BM25, which does not use the embedding model, is two orders of magnitude faster in this single-process run. The configuration differences are small relative to the spread and should not be treated as a reliable ranking of query speed without a controlled, repeated experiment. The two absent-identifier hybrid queries return before embedding and contribute short hybrid samples; that choice is visible in the benchmark but does not change the overall interpretation.

### 6.7 Absolute and relative changes for the primary comparison

Table 13 separates absolute percentage-point changes from relative changes for the main comparison, fixed 128/0 to heading-aware 128/0. An absolute change is the arithmetic difference between two proportions, expressed in percentage points (pp). A relative change divides that difference by the fixed-token baseline value. The two numbers answer different questions: for example, BM25 Recall@1 gains 47.0 percentage points, which is a 134.3% increase relative to its lower starting value.

| Method | Metric | Fixed 128/0 | Heading 128/0 | Absolute change | Relative change |
|---|---|---:|---:|---:|---:|
| Semantic | Recall@1 | 0.500 | 0.910 | +41.0 pp | +82.0% |
| Semantic | Recall@5 | 0.860 | 0.980 | +12.0 pp | +14.0% |
| Semantic | MRR@10 | 0.713 | 0.973 | +26.0 pp | +36.4% |
| BM25 | Recall@1 | 0.350 | 0.820 | +47.0 pp | +134.3% |
| BM25 | Recall@5 | 0.830 | 0.970 | +14.0 pp | +16.9% |
| BM25 | MRR@10 | 0.585 | 0.903 | +31.8 pp | +54.3% |
| Hybrid | Recall@1 | 0.430 | 0.870 | +44.0 pp | +102.3% |
| Hybrid | Recall@5 | 0.790 | 0.980 | +19.0 pp | +24.1% |
| Hybrid | MRR@10 | 0.660 | 0.960 | +30.0 pp | +45.5% |

*Table 13. Absolute percentage-point and relative changes from fixed 128/0 to heading-aware 128/0. Baseline values are passage-level macro-averages.*

The nominal gains are large relative to the scale of the metric and consistent across methods. They are still descriptive results from 25 answerable queries with a single set of annotations. The study does not perform a significance test or estimate a confidence interval. The word "improvement" in this table means an observed increase, not a demonstrated population effect.

## 7. Analysis of heading-aware chunking

### 7.1 Measured findings

RQ1 asked whether preserving document structure improves passage-level retrieval. In the controlled collection, the answer is yes for every retrieval method. The fixed 128/0 to heading 128/0 comparison in Table 13 shows increases of 41.0 percentage points for semantic Recall@1, 47.0 for BM25 and 44.0 for hybrid. Recall@5 also increased for all three methods, and MRR@10 increased for all three. The direction is consistent across every reported cut-off and every method; it is not driven by a single ranking threshold.

RQ3 asked whether semantic and lexical search benefit equally. Both benefit, but not in an identical way. BM25 has the largest relative Recall@1 gain (+134.3%) because its fixed-token baseline was lower. It still finishes below semantic retrieval at heading 128/0 (BM25 Recall@1 = 0.820 versus semantic = 0.910). At Recall@5, hybrid has the largest gain (+19.0 percentage points), while semantic and BM25 gain 12.0 and 14.0 points. At heading 128/0, hybrid category Recall@1 rose from 0.188 to 0.688 for conceptual questions, from 0.333 to 0.667 for procedure questions, from 0.600 to 1.000 for section-context questions, and from 0.500 to 1.000 for both exact-identifier and mixed-identifier questions. Those categories contain only two to six queries each, so they are not used as separate inferential claims, but the gain is not confined to a single query type.

Hybrid retrieval is not uniformly the best method in Table 8. At heading 128/0, semantic retrieval has higher overall passage Recall@1 (0.910 versus 0.870) and MRR@10 (0.973 versus 0.960), while hybrid has stronger exact-identifier results (1.000 versus 0.833 for semantic) and matches semantic's Recall@5. The earlier Phase 09 and paraphrase-sensitivity cautions still apply: combining methods changes the evidence available to the ranker, but it does not make one method universally superior.

Document-level retrieval does not show the same story. Table 9 is near the maximum for almost every configuration. If the only question were "did the system find the right document?", most chunking choices would look equivalent. The controlled differences are visible at the passage and section level, where the user actually needs to read.

The larger 254/32 configuration does not improve the primary quality metrics. It has the fewest passages and the smallest footprint, but lower semantic and BM25 passage Recall@1 than heading 128/0 and no hybrid advantage. That result argues against treating a larger context window as an automatic quality improvement. It does not establish that 254/32 is worse in every conceivable domain.

### 7.2 Proposed explanations

The measured data cannot by itself identify the mechanism behind the heading-aware gain. The following explanations are consistent with the implementation and the observed results; they are hypotheses for further testing, not individually proven causes.

- **Preservation of procedural context.** The heading-aware chunker keeps a section's heading with its first body block and packs later blocks from the same section. That can keep a procedure step together with the heading that gives it meaning. Fixed windows can begin inside a list or table and end after the next heading, separating the label from the content.
- **Reduced mixing of unrelated sections.** When a fixed window crosses a heading, a single passage can contain the end of one procedure and the beginning of an unrelated one. A heading-aware passage is less likely to mix sections. That may improve both semantic similarity and lexical concentration.
- **More coherent boundaries.** Paragraph, list, table and code-block boundaries are meaningful units. A passage that ends at a block boundary can contain a complete instruction rather than a prefix of one. The chunker still falls back to token boundaries for oversized blocks, so this benefit is not universal.
- **Improved concentration of relevant terms.** BM25's larger relative gain is consistent with headings and section-specific terms being kept together. This is a plausible explanation, but the paper does not measure term distributions or run a term-level ablation.
- **Alignment with the label unit.** The labels are exact heading paths, and the heading-aware strategy preserves those paths. A fixed chunk can contain the relevant text while its heading metadata points to the previous section. The metric then records a miss. This is not a retrieval mechanism; it is an evaluation-design effect, and it likely contributes to the size of the measured advantage.

The first four factors are reasons to expect benefit in domains where headings carry real semantic structure. The fifth is a warning about how strongly the result licenses a universal claim. The controlled experiment deliberately holds the retrieval algorithms constant, which makes the comparison clean but also means the effect of changing the ranking strategy or model is untested.

### 7.3 What the evidence does and does not support

The controlled evidence supports the following statement:

> On the 10-document, 29-query Larkspur Works collection, with this model and these retrieval methods, heading-aware 128/0 achieved higher passage-level recall and MRR than fixed-token 128/0 and was the best measured configuration.

It does not support the stronger statement that heading-aware chunking always produces better retrieval. The result is tied to:

- a small synthetic collection;
- section-based relevance labels;
- one embedding model and one tokenizer;
- one implementation of each chunker;
- one set of 29 queries and one annotation pass;
- no statistical significance test;
- the current CPU environment.

A production system would need to reproduce the result on its own documents and its own judgments before treating heading-aware 128/0 as a default. The later real-world acceptance in Section 10 shows both improvements and regressions, which is consistent with that cautious reading.

## 8. The unexpected effects of overlap

### 8.1 Why overlap is commonly used

Overlap is a familiar retrieval technique. When a document is divided into adjacent passages, a sentence or term at a boundary can be split. Repeating the last few tokens at the start of the next passage can preserve that context. If a query needs an instruction that begins near the end of one window and continues in the next, overlap may make either passage more self-contained.

RAG systems and text-search pipelines often use overlap for this reason. It is not a bad default in every setting. The question is whether the benefit survives the costs: more passages, more near-duplicate vectors, more duplicate document slots in the top K, and more chances for an identifier or a section heading to be attached to the wrong context.

### 8.2 Measured overlap effects

The fixed-token results, already shown in Section 6.3, are unusual in their direction. Adding 16 tokens of overlap reduced passage Recall@1 by 24.0 percentage points for semantic retrieval, 20.0 for BM25 and 24.0 for hybrid. It reduced MRR for all three methods, increased duplicate-document means, and increased identifier-bearing results outside labeled sections from 5 to 10. Fixed 128/16 had 71 passages instead of 57.

The heading-aware overlap results are much less dramatic. Heading 128/16 has 73 passages instead of 69, and its Recall@1 changes are −4.0 points for semantic, +4.0 for BM25 and 0.0 for hybrid. Recall@5 is nearly unchanged, and identifier-bearing results outside labeled sections remain at zero. This is consistent with overlap having a small and mixed boundary value when the overlap is restricted to a section. It still does not show a quality benefit in this dataset.

The fixed overlap result was not only a ranking trade-off. Direct inspection of the new 17-passage output for the 60-line inspection-failure document showed that 11 of those passages were 6–16 tokens long. The same document yields 6 passages under fixed 128/0. The full difference in passage count between fixed 128/0 and fixed 128/16 across the ten-document collection is 14; this one document contributes 11 of it.

### 8.3 The overlap cascade

Figure 6 shows the affected windows. The horizontal axis is the byte offset in the inspection-failure file. The affected region is lines 16–21. Chunks C1 through C12 all end at byte 831, the start of the table after the "Disposition options" heading. Chunk C1 is 50 content tokens. Chunks C2 through C12 are the eleven short windows, with content-token counts 16, 15, 14, 13, 12, 11, 10, 9, 8, 7 and 6.

![The overlap cascade in fixed-token 128/16](charts/fig-6-overlap-cascade.svg)

*Figure 6. The fixed-token 128/16 overlap cascade on the public fictional Inspection Failures and CAPA procedure. Every displayed window ends at the same paragraph boundary; the starts move forward narrowly while the token count falls from 16 to 6. Source: actual chunk output in [chunks-inspection.json](charts/chunks-inspection.json).*

The source code explains a mechanism consistent with this output. The fixed-window chunker chooses an end boundary near the current token budget, preferring a sentence or paragraph boundary. It then sets the next start to `end - overlap`, with a floor that forces at least one token of progress. If the chosen end is only a short distance beyond the start, subtracting a 16-token overlap can leave a next start that advances by only one token. The next window can select the same end boundary again, producing another short suffix. Repeating that state produces the C2–C12 sequence.

This is a plausible code-level explanation, not a profiled root cause. The white paper did not instrument the tokenizer or boundary search. What is measured is the output: twelve windows around one source boundary, eleven of them tiny and highly redundant. It is a concrete implementation-level failure mode that a larger overlap parameter or a different document can make visible. It should be fixed or guarded before overlap is judged as a retrieval technique in this codebase.

The cascade is also a caution about interpreting the passage-count increase. The fixed 128/16 condition did not simply add 14 genuinely new context passages. One document contributed 11 short near-duplicates of a small region. The corpus-level result that fixed 128/16 performed poorly is therefore partly a statement about this implementation's overlap behavior, not purely about overlap in the abstract.

### 8.4 What happened to exact-identifier retrieval?

Section 6.4 showed that every configuration detected all expected identifiers and rejected both nonexistent identifiers. The identifier layer remained correct. The section-ranking result is different. For the six exact-identifier queries, the hybrid passage Recall@1 for fixed 128/16 is 0.000; for fixed 128/0 it is 0.500; for heading 128/0 it is 1.000. Semantic and BM25 show the same categorical pattern: all methods lose exact-identifier passage Recall@1 under fixed 128/16.

Table 14 lists the six hybrid exact-identifier queries and the section returned at rank 1 under fixed 128/16. The six identifiers were found in every configuration; the table is about whether the top passage carried the labeled section context.

| Query | Labeled section | Fixed 128/0 passage R@1 | Fixed 128/16 passage R@1 | Heading 128/0 passage R@1 | Fixed 128/16 top-1 section |
|---|---|---:|---:|---:|---|
| `RCV-204` | Reversing a posted receipt | 1.000 | 0.000 | 1.000 | Receiving inspection |
| `CAPA-301` | Opening a CAPA | 0.000 | 0.000 | 1.000 | Disposition options |
| `OPS-512` | Restore drill | 1.000 | 0.000 | 1.000 | Backup schedule |
| `TS-620` | Barcode scanner not recognized | 0.000 | 0.000 | 1.000 | Labels print blank |
| `CFG-701` | Configuration file example | 0.000 | 0.000 | 1.000 | Work Center Configuration |
| `CAL-880` | Out-of-tolerance instruments | 1.000 | 0.000 | 1.000 | Calibration schedule |

*Table 14. The six hybrid exact-identifier queries, their labeled sections, and passage Recall@1 for three configurations. The final column is the section heading of the fixed 128/16 top-1 result. Identifier detection was `found: true` for every query in every configuration.*

The cases differ in a useful way. For `RCV-204`, `OPS-512` and `CAL-880`, fixed 128/0 ranked the labeled section first and fixed 128/16 did not. Those three are direct overlap-sensitive regressions: the identifier-bearing passage in the 128/16 index appears in a window whose start belongs to the preceding section. For `CAPA-301`, `TS-620` and `CFG-701`, fixed 128/0 already failed to rank the labeled section first. Those failures are due to fixed-token boundaries more generally, not solely to overlap. The aggregate exact-identifier result is therefore a compound of two effects: bad boundaries and overlap-amplified boundaries.

The identifier numbers illustrate a general distinction that applies beyond this experiment:

1. **Finding the identifier.** The hybrid layer recognizes the identifier and knows that at least one passage contains it.
2. **Finding the correct document.** The document-level metric can be correct even if the section is wrong.
3. **Finding the correct section.** The passage's stored section path must match the relevant section.
4. **Finding the most useful passage.** Even a correct section can have a short, redundant or otherwise unhelpful passage at the top.

Identifier accuracy in this benchmark is a measure of step 1. Identifier-bearing results outside labeled sections measure steps 3 and 4 from a provenance perspective. The two can diverge sharply: the system can be 100% correct about existence and 0% correct about top passage context for a particular query category.

### 8.5 Interpretation of the overlap result

The fixed-token overlap result in this experiment is negative. A reasonable interpretation is that, for this implementation and corpus, repeating a tail created more redundancy and more cross-section competition than boundary context was worth. The heading-aware overlap result is close to neutral, with small positive and negative changes depending on method. Neither result shows a general benefit.

There are several reasons the result may be specific to this setup:

- The query set has section-level labels, and fixed overlap can move identifier or procedure text into a chunk whose heading path points to another section.
- The embedding and BM25 indexes contain all passages. More near-duplicate passages can occupy multiple top-K slots and push a distinct relevant section lower.
- The fixed-window boundary policy can choose an end that is close to the start, which produced the tiny-window cascade.
- The heading-aware strategy confines overlap within a section, reducing (but not eliminating) cross-section contamination.
- The corpus has few long sections and short sections that fit within 128 tokens. Overlap may be more useful in a corpus with longer procedural steps that need to be split mid-instruction.

These are explanations, not measured causal factors. A proper overlap study would hold the boundary algorithm fixed, prevent degenerate progress, use multiple corpora and measure both section recall and answer usefulness. This paper should not be read as a claim that overlap is universally harmful. It should be read as a warning that overlap has costs and that an overlap result can be dominated by the implementation of the boundary policy.

## 9. Exact identifiers and passage provenance

### 9.1 Why identifiers are different from words

Manufacturing and technical documentation uses identifiers as stable references: equipment codes, specification numbers, procedure identifiers, audit finding identifiers, inspection records, part numbers and revision labels. A query such as `RCV-204` is usually not asking for documents that are semantically similar to the string. It is asking for the object or record that has that identifier. A system that returns a passage about receipt reversal but confuses `RCV-204` with `RCV-240` has failed the task even if the embedding similarity is high.

The hybrid layer addresses this with an exact identifier grammar. A recognized identifier is an ASCII alphanumeric token with at least two hyphen-separated segments, beginning with a letter and containing at least one digit. Extraction is case-insensitive and normalized to uppercase. Matching compares complete tokens, not substrings. Queries with identifiers become identifier-only or mixed. In identifier-only mode, every requested identifier must occur in the candidate passage; in mixed mode the same constraint applies while semantic and BM25 evidence order the eligible passages. A query whose identifier is absent returns `found: false` and no hybrid results.

That mechanism separates two questions that embeddings and BM25 both blur:

- Does this passage contain the exact identifier?
- Which passage containing that identifier is most useful?

The first is an identity constraint. The second is a ranking problem. A retrieval system can answer the first correctly while doing a poor job on the second.

### 9.2 Detection accuracy is not section accuracy

Table 10 shows the apparent paradox: all five configurations had identifier accuracy 1.000 with zero false positives and zero false negatives, yet fixed-token configurations returned identifier-bearing results outside the labeled sections. The explanation is that the two measures refer to different steps.

The identifier-accuracy calculation is query-level. It checks whether the hybrid layer found the requested identifier when it was present and correctly rejected it when absent. If the identifier is present anywhere in the index, the result is `found: true`. The accuracy calculation does not inspect whether the top result came from the section where the identifier normally appears. It can therefore be correct while section-level ranking is wrong.

The outside-labeled measure is result-level. It counts passages returned by hybrid retrieval for expected-present queries when the identifier match is true but the stored heading path does not match any labeled section. Fixed 128/0 had 5 such results and fixed 128/16 had 10; every heading-aware configuration had 0. The overlap results show one reason: a window begins in the previous section and extends far enough to include the identifier, so the identifier is genuinely present in the passage while the passage's heading path describes the previous section. The identifier layer is doing its job; the chunk boundary is not providing the right context.

The aggregate exact-identifier passage Recall@1 numbers make the effect visible in retrieval metrics:

- Fixed 128/0: semantic 0.500, BM25 0.500, hybrid 0.500.
- Fixed 128/16: semantic 0.000, BM25 0.000, hybrid 0.000.
- Heading 128/0: semantic 0.833, BM25 1.000, hybrid 1.000.

Figure 7 shows the hybrid exact-identifier Recall@1 and the outside-labeled result counts for all five configurations. The chart title and the left panel refer to hybrid retrieval; the category-level values for semantic and BM25 are in the benchmark artifact.

![Identifier detection and identifier-bearing provenance](charts/fig-7-identifier-context.svg)

*Figure 7. Hybrid exact-identifier passage Recall@1 and identifier-bearing hybrid results outside labeled sections. Identifier detection accuracy was 1.000 for every configuration. Source: [chapter-11-chunking.json](../../benchmarks/chapter-11-chunking.json).*

The comparison is not always about overlap alone. Fixed 128/0 already had 5 outside-labeled identifier results because a fixed window can contain an identifier from a section other than the one where it starts. Overlap made that problem worse for fixed 128/16, but it was present before overlap. The heading-aware strategy's 0 outside-labeled results in this small set is evidence that its section boundaries and within-section overlap align better with the labeled unit.

### 9.3 Four different outcomes

It is useful to keep four outcomes distinct:

1. **Identifier detected.** The hybrid layer recognized an identifier-shaped query and found at least one candidate containing it. In the controlled evaluation, this was correct for all 12 expected-present or expected-absent cases in every configuration.
2. **Correct document.** A document-level hit may come from any passage in the document. In this collection, most configurations had document Recall@1 near 1.000, so this level cannot distinguish chunking strategies well.
3. **Correct section.** The top passage's stored heading path matches the section where the answer belongs. This is what passage-level recall measures. It was sensitive to chunking, especially for exact identifiers.
4. **Most useful passage.** The top passage is readable, complete enough to act on and not a tiny fragment or redundant duplicate. The benchmark does not formally score "usefulness," but the real-world acceptance exposed cases where this differed from section correctness.

The controlled evaluation supports statements about the first three outcomes. The fourth is qualitative and deserves more direct evaluation in future work, for example with graded passage quality or a human task-success measurement.

### 9.4 Passage provenance as a product feature

The Phase 11 implementation adds provenance fields to directory passages:

| Field | Purpose |
|---|---|
| Stable document ID | Joins a passage to its source document and supports evaluation |
| Passage ID and sequence | Orders passages within a document and provides a stable reference |
| Relative source path | Lets a user locate the source without exposing an absolute filesystem path |
| Document title | Gives the broad document context without opening the source |
| Section heading | Identifies the immediate section |
| Parent heading hierarchy | Shows the full section path, including H1 and enclosing headings |
| Source line range | Gives the one-based inclusive line extent in the original file |
| Content token count | Shows the passage's size relative to the model window |
| Chunking strategy | Explains which boundary policy produced the passage |

The first two fields and the document title already existed in the passage model. The remaining fields were added or exposed for directory content. The API returns them as optional `passage_metadata`; synthetic passages have no such metadata, so the synthetic demonstration shape remains unchanged.

The Next.js interface shows the source path, heading breadcrumb, one-based line range and token count on directory result cards. The active chunking configuration is shown in **About this lab**. The interface still displays the complete source document through the existing document browser and still applies the existing Markdown safety restrictions. It does not expose a chunking editor or an arbitrary filesystem browser.

Provenance helps in three ways:

- **Verification.** A person can open the source at the reported line range and check that the passage is current, authorized and applicable.
- **Diagnosis.** When a result is wrong, the heading path shows whether the failure came from the wrong document, the wrong section or a short fragment.
- **Evaluation.** Section labels are checkable structural references, so metrics can distinguish document success from passage success.

Provenance is not a substitute for correctness. A precise line range can still point at a passage whose ranking is poor or whose content is obsolete. It also depends on source stability. A line range computed for one file revision can become misleading if the file changes. Phase 11's directory mode rebuilds in memory at startup, so it always uses the current files. A persisted directory index would need a source fingerprint and model/chunking configuration as part of its cache key to avoid serving stale metadata; that is Phase 12 work.

## 10. Real-world technical documentation evaluation

### 10.1 What was accepted, and what was not measured

The repository's Phase 11 acceptance also ran against a private, read-only ForgeLogicWorks technical documentation tree. That collection is not part of the public repository. The acceptance was exploratory: it used the six prompt-derived queries from Phase 10, the exact identifier `RR-P0-01`, and the `CAL-002` collection-isolation negative test. It did not have relevance labels, did not compute recall or MRR on that tree, and did not run a controlled paired comparison of every experimental configuration. This section reports what was observed; it does not claim a general real-world retrieval score.

The historical Phase 10 baseline had indexed the same tree with fixed-token 128/0 chunking. Phase 11's selected candidate used heading-aware 128/0. The fixed 128/0 count was re-verified with the Phase 11 code and still produced exactly 16,612 passages. The candidate produced 19,369 passages. Table 15 compares the reported observations.

| Observation | Phase 10 baseline: fixed 128/0 (historical) | Phase 11 candidate: heading 128/0 |
|---|---:|---:|
| Documents | 1,126 | 1,126 |
| Passages | 16,612 | 19,369 |
| Unsupported file entries skipped | 414 | 414 |
| Discovery | 129.37 ms | 138.87 ms |
| In-memory index build | 682,763.78 ms | 1,132,825.14 ms |
| Startup total, excluding discovery | 682,872.32 ms | 1,132,930.97 ms |

*Table 15. ForgeLogicWorks collection and startup observations. The baseline is historical; only the candidate was built for this acceptance. The candidate build ran alongside other local verification work and is not a controlled performance comparison.*

The candidate had 2,757 more passages than the historical baseline, a 16.6% increase. Its measured in-memory index build was about 18.9 minutes versus the historical 11.4 minutes, a 66% increase, but those two builds were not performed under a controlled, identical-workload protocol. The candidate build in particular ran while other verification tasks were active. The meaningful comparison for the chunking cost is the separate chunking-only measurement in Section 11, not the full-tree wall-clock difference.

### 10.2 The six query observations

Each query was issued through the compare-all endpoint with top K = 5, and the returned source material was inspected read-only. The table uses document descriptions rather than full private paths. "Baseline" is the historical Phase 10 fixed 128/0 result; "candidate" is the Phase 11 heading 128/0 result.

| Query theme | Baseline hybrid top source | Candidate hybrid top source | Observed change |
|---|---|---|---|
| How do I reverse a receipt? | Procurement receiving UAT procedure: a complete step-by-step reversal workflow | A receipt-reversal implementation document, section **Receipt reversal** | Regression at rank 1: the candidate's top passage was a 13-token trailing UI bullet; the complete UAT procedure was rank 2. Relevant material remained in the top five. |
| What happens when an inspection fails? | Inspection-receiving implementation slice with direct failure handling | Receiving-inspection and acceptance implementation report, section **Manufacturing inspection lifecycle** | Mixed/regression: candidate top passage concerned lifecycle gating and reinspection; the baseline's direct inspection-failure source was absent from the candidate hybrid top five. |
| How are user permissions assigned? | Operational-baseline implementation document discussing built-in role read domains | Backend architecture guide, section **6.3 Authentication and authorization** | Improvement in explanatory context: the candidate top passage described role-derived permissions and domain/site scope checks. The earlier top source fell out of the top five. |
| How do I approve a stock count? | Inventory-screen UAT procedure documenting the operational approval workflow | Authorization findings register, section **Stock-count approve** | Regression at rank 1: an authorization audit finding ranked above the direct operational procedure, which moved to rank 2. |
| How do I restore the database? | Deployment-foundation implementation slice with a recovery procedure | Same implementation slice, now section-labeled **Backup and restore** | Top source preserved; section provenance improved. The backup/restore runbook remained in the top five at rank 3. |
| What work remains before production deployment? | Manufacturing UI summary | Release-readiness executive summary, section **What must be completed before shipment?** | Improvement: the candidate top passage directly listed production-readiness blockers; the earlier top summary moved to rank 3. |

*Table 16. Descriptions of six real-world hybrid top-result observations. Historical Phase 10/11 records and prompts retain some private source paths and query text; full private document text is not reproduced. The private-collection material requires owner review before redistribution (see Phase 16 privacy review).*

The candidate's top five contained relevant material for all six queries under manual inspection. The more important nuance is at rank 1. Heading-aware chunking improved explanatory context for authentication and production readiness, and it preserved the restore source with better provenance. It also produced three unfavorable top-rank outcomes: a very short receipt-reversal tail ranked above the complete UAT procedure, an authorization audit finding ranked above the stock-count procedure, and the inspection query lost the historical direct implementation source from the hybrid top five.

The reverse-receipt case deserves emphasis because it is easy to miss in aggregate metrics. The candidate's top-1 passage was a 13-token tail containing a single user-interface bullet from a longer receipt-reversal implementation section. The full procurement UAT procedure, which contains the step-by-step workflow, was rank 2. The tail was a valid slice of source text and a semantically plausible hit, but it was a worse answer to a "how do I" question than a complete procedure. A metric that counts any passage with the same heading path as relevant would treat the tail as a section hit if the heading path matched; a reader would still find it unhelpful. This is the clearest example in the acceptance of why passage length and context completeness matter separately from section recall.

The stock-count case is a different failure mode. The candidate's top result was an authorization audit finding about stock-count approval; the direct inventory-screen procedure was rank 2. The audit finding may be useful to a developer or auditor, but an operator asking "how do I approve a stock count?" is better served by the operational screen procedure. Heading-aware chunking did not make the audit finding relevant by itself; it created a shorter, section-coherent passage that the semantic and lexical rankers preferred. The result is a reminder that chunk quality and query intent are not the same thing.

The inspection case concerns coverage more than an individual fragment. The baseline's most direct inspection-receiving implementation source did not appear in the candidate hybrid top five. The candidate placed a receiving-inspection lifecycle report first and retained other inspection-related material, but the specific source that had been most useful previously dropped out. The acceptance does not establish whether that is a repeatable regression or an artifact of one query's ranking; it does mean the candidate cannot be described as an across-the-board improvement.

The authentication and production-readiness cases show why a short-passage strategy can sometimes be better. The candidate surfaced a technical-guide section stating that permissions are role-derived and domain/site scoped, and a release-readiness section that lists the work required before shipment. Those sections are more direct explanatory units than long implementation slices that mix several topics. The backup/restore query retained its top source, but the section label now made the recovery content easier to verify.

### 10.3 Identifier, isolation and UI checks

The exact identifier `RR-P0-01` produced `identifier.mode=identifier_only`, `found=true` and passages from the expected release-findings register. The negative control `CAL-002` produced `found=false`, no hybrid results and the explicit message that no exact identifier match exists in the collection. This confirms that the collection was the ForgeLogicWorks directory and not the synthetic demonstration collection. No absolute filesystem paths appeared in `/api/info` or the captured search responses; public source paths are relative.

A temporary production frontend pointed at the candidate backend displayed the collection name, 1,126 documents, 19,369 passages and the active chunking value `heading · 128 tokens · overlap 0`. A compare-all search rendered 15 result cards, all with passage-context metadata. The first card displayed a heading path and `L17–L18 · 13 tokens`; opening a result displayed the complete-source view. This verified the UI path for provenance, but it also made the tiny-tail problem visible to a human reader.

This acceptance was qualitative, read-only and limited to six queries plus two identifier checks. It did not produce the labeled metrics required for a formal benchmark. That limitation is intentional: the public controlled collection is the source for numerical claims, and the private collection is evidence about behavior outside the controlled setting.

A formal, labeled ForgeLogicWorks benchmark remains Phase 13 work.

## 11. Computational performance and scalability

### 11.1 Where the time goes

The first cost is passage generation. The Phase 11 acceptance measured chunking only on the same ForgeLogicWorks tree: approximately **10.6 seconds** for fixed-token 128/0 and **232.8 seconds** for heading-aware 128/0. The ratio is about **22.0×**.

That ratio must be interpreted carefully. It was measured once, on one private tree, with a process that was not profiled. The heading-aware implementation performs Markdown parsing, section construction, block packing, boundary checks and tokenizer calls; the exact contribution of each component is not known. The fixed-window path tokenizes the document and checks candidate boundaries; the heading-aware path can perform multiple token checks per section and can revisit candidate boundaries. A profile is required before attributing the ratio to one of those steps. The ratio is also a property of the current implementation, not an unavoidable cost of structure-aware chunking.

The second cost is embedding and index construction. The candidate had 19,369 passages instead of 16,612, a 16.6% increase. More passages require more embedding work, more BM25 postings and a larger hybrid identifier map. On the public 10-document collection, heading 128/0 increased index build time by 13.2% and estimated payload by 16.4% relative to fixed 128/0. The full-tree candidate build was 1,132,825.14 ms versus the historical 682,763.78 ms, but that comparison is not controlled and should not be used as a clean performance ratio. The candidate build ran alongside other verification work, while the baseline is a historical observation.

The third cost is query execution. In the controlled collection, median semantic and hybrid query times were around 68–71 ms, while BM25 was around 0.01 ms. The semantic and hybrid paths include CPU query embedding, which dominates. The benchmark does not measure throughput, batching or multi-user concurrency. It also does not prove that passage-count differences have no effect on larger collections; ranking cost scales with the number of passages, even if it is small at this scale.

### 11.2 Real-world query timing observations

The six-query real-world acceptance produced the following single-run observations. The candidate run performed one warm-up request before recording; the baseline is a separate historical session. They are not paired experiments and should not be treated as a controlled latency benchmark.

| Measurement | Baseline range / median | Candidate range / median |
|---|---:|---:|
| Semantic total | 70.76–92.58 / 80.14 ms | 66.23–78.80 / 71.64 ms |
| BM25 total | 0.84–1.26 / 1.11 ms | 0.63–1.39 / 1.13 ms |
| Hybrid total | 78.00–100.23 / 90.41 ms | 81.94–99.82 / 92.17 ms |
| Compare-all total | 152.70–197.24 / 170.44 ms | 151.95–174.50 / 168.41 ms |

*Table 17. Single-run, six-query timing observations on the private ForgeLogicWorks collection. These are not controlled latency measurements.*

The candidate did not show a large query-latency penalty in this sample; semantic and compare-all medians were slightly lower, while hybrid was slightly higher. The differences are small relative to the ranges and were measured in separate sessions. The dominant practical cost of the candidate is index construction, not per-query execution at this corpus size.

### 11.3 Persisted indexes and rebuilding

In Phase 11, directory indexes are rebuilt in memory on every backend startup. That design is simple and avoids stale-on-disk state, but it means the 22× chunking-only ratio and the embedding cost are repeated on every restart. For a 1,126-document internal technical library, an 11–19 minute startup is a material operational cost. The private acceptance could not avoid that startup because it intentionally tested the in-memory path.

The practical implication is straightforward: if the corpus, model revision and chunking configuration have not changed, the expensive work should not be repeated. A persisted directory index should be keyed by at least:

- source fingerprint (for example, a hash over relative paths and file content);
- model identifier and pinned revision;
- chunking strategy, content-token budget and overlap;
- an indication of any retrieval-input preprocessing that could change the index.

The cache must validate all of those fields and invalidate or rebuild on a mismatch. It must also separate the semantic, BM25 and hybrid/identifier structures rather than persisting only the embeddings. This is Phase 12 work. It would make the measured quality-cost trade-off operational: users could keep heading-aware 128/0 for retrieval quality without paying the repeated indexing cost on every start.

This paper does not measure the cold-start cost of loading a persisted index or the trade-off between a slightly stale cache and a rebuild. Those measurements belong with the persistence design. The current data does show that the indexing path is the right place to optimize first: query latency is in the tens of milliseconds, while full-tree preparation is in the minutes.

## 12. Architectural implications

### 12.1 Document preparation is a retrieval concern

The controlled experiment holds the model constant and changes only the passage boundaries. That decision produces large passage-level differences. The practical lesson is not that heading-aware chunking is always the answer; it is that document preparation is part of the retrieval system, not a neutral preprocessing step. A team that selects a model and a ranking method but never evaluates its segmentation policy has left a major quality variable unmeasured.

This also limits the value of a model-only upgrade story. A better embedding model may improve how well a passage is represented, but it cannot restore a heading that was split into another passage or guarantee that an identifier's useful context appears with it. A larger window may reduce the pressure to split, but it can also dilute a document or produce longer passages that are less precise. The 254/32 configuration in this study illustrates the second risk: fewer, longer passages did not produce better recall.

### 12.2 Enterprise document search and technical knowledge bases

Enterprise search systems often index heterogeneous documentation with headings, procedures, tables, code blocks and reference identifiers. The study suggests that preserving document structure is worthwhile when the structure corresponds to the units users search for. That condition is not always present. A PDF exported without heading semantics, a Confluence page with inconsistent hierarchy, or a terse plain-text log has different structure. A deployment should inspect its own documents and measure the effect rather than assume the Markdown result generalizes.

Technical knowledge bases also need an evaluation that separates "found the article" from "found the section." A knowledge-base search team may see high document recall and assume the search is working, while users are still scrolling to the right subsection. The document/passage distinction in this paper is a warning against reporting only one level.

### 12.3 Manufacturing quality systems

Manufacturing quality systems carry revision, authorization, inspection and identifier obligations. A retrieved procedure must be the current applicable one; a retrieved identifier must not be confused with a similar identifier; and a user must be able to reach the approved source and see why it is relevant. In this setting, provenance is not only a convenience. A section heading, parent heading path, relative source path and source line range let an operator or auditor verify that the passage is the controlled document they expected.

The reverse-receipt and stock-count acceptance cases show that section-coherent retrieval can still surface the wrong kind of evidence. An implementation fragment or an audit finding may be semantically close to a question while a complete operational procedure is more useful. A production quality system should combine retrieval quality with document-control rules: revision status, approval, applicability, authorized audience and change history. This prototype does not implement those controls, and the experiments are not a validation of procedural safety.

### 12.4 Local semantic search

For local semantic search, the cost profile matters as much as the ranking profile. A small CPU model can make query embedding cheap enough to use interactively, but rebuilding a full directory index at every startup is expensive. The Phase 11 architecture intentionally favors a simple, fresh, in-memory index. That is appropriate for a tutorial and for read-only documentation, but it does not scale operationally to large trees. The next architectural step is persistence with explicit invalidation, not a larger in-memory rebuild on every request sequence.

### 12.5 Retrieval-augmented generation systems

Retrieval-augmented generation systems are particularly sensitive to passage preparation because every retrieved passage becomes part of a downstream context window. Near-duplicate overlapping passages can consume context slots; very short trailing fragments can provide a sentence without the procedure it belongs to; a passage that carries the wrong section metadata may still contain usable text but fail to support citation. The metadata and provenance fields in this project are useful for a RAG pipeline, but they do not guarantee that a generated answer is correct.

This project did not evaluate generative answer quality. No generative model, chatbot or RAG answer pipeline was part of the Phase 11 experiments. Any claim that better retrieval automatically yields better generated answers would require a separate end-to-end study. The defensible statement is narrower: retrieval quality is an upstream constraint on RAG, and document preparation affects retrieval quality.

### 12.6 Search systems requiring source traceability

Search systems used for operations, audit, quality or regulated documentation need to show the passage's origin. The implemented metadata supports that:

- stable document and passage identifiers for joining results to records;
- relative source paths for locating the file without exposing the host's absolute path;
- section heading and parent hierarchy for showing the section context;
- one-based inclusive line ranges for source inspection;
- content-token counts for interpreting fit against the model window;
- chunking strategy for explaining the boundary policy that produced the passage.

The same metadata can help diagnose retrieval errors. If a result has the right identifier but the wrong heading path, the problem is likely chunking or context; if it has the right heading but poor content, the problem may be the ranking method or the chunk's granularity. Separating those cases is more useful than treating every poor result as "the model was wrong."

### 12.7 Separate concerns

This study supports an architecture that keeps four concerns separate:

1. **Document preparation.** Parsing, section detection, boundary selection, overlap, token limits and deterministic chunk generation.
2. **Retrieval.** Embedding, lexical indexing and ranking functions.
3. **Ranking policy.** Hybrid fusion, identifier constraints, tie-breaking and any future reranking.
4. **Provenance and presentation.** Section context, source location, chunking configuration and source-document inspection.

Each concern has its own failure modes and its own tests. Combining them into one opaque pipeline makes it difficult to tell whether a poor answer came from a missing heading, a fragmented section, a lexical tokenizer, an identifier constraint, an embedding, or a ranking weight. The Phase 11 evaluation kept the retrieval and ranking layers constant while varying document preparation. That is why it can attribute the measured quality difference to the chunking configuration, subject to the label-alignment caveat.

For this repository, the Phase 11 evaluation supported setting directory mode to heading-aware 128/0 while keeping the synthetic demonstration on its original fixed 128/16 configuration. That is a local default choice based on the evidence in this paper. It is not a universal standard for all documentation, and the real-world acceptance makes the conditions of applicability explicit.

## 13. Reproducibility guide

### 13.1 Public and private evidence

The controlled experiments in Sections 6–9 are reproducible from the public repository. They require the pinned model, the 10 public fictional documents and the 29 public queries. They do not require the private ForgeLogicWorks collection.

The ForgeLogicWorks acceptance in Section 10 is not reproducible without read-only access to that collection. It is reported as contextual evidence, not as a public benchmark. No private document text or complete private filesystem path is included in this paper or in the public chart artifacts.

### 13.2 Checkout and dependencies

From a machine with Git:

```sh
git clone https://github.com/jroneil/SemanticBench-RS.git
cd SemanticBench-RS
```

The controlled results correspond to tested revision:

```sh
git checkout e3b546f0452452107f6122e5c40c5cd076ecfadb
```

The basic tools are:

- Rust and Cargo 1.100.0 (the tested toolchain);
- Python 3.14.4 or another Python 3 version for the chart generator (standard library only);
- Node.js 24.18.0 and npm 12.1.0 for the frontend checks;
- a Chrome/Chromium executable for the Playwright tests;
- network access for the first Cargo fetch and first model download, then the local cache for offline operation.

The Phase 11A illustration example and chart generator are additions in the repository revision containing this paper. They call the same `chunk_document` implementation and read the same benchmark data; they do not change retrieval behavior. If you check out only `e3b546f`, the controlled benchmark can still be reproduced with `evaluate_chunking`. Use the paper's revision for the illustration and chart commands.

### 13.3 Dependencies and model cache

From the repository root:

```sh
cargo fetch --manifest-path backend/Cargo.toml --locked
export HF_HOME="$PWD/reference-python/.cache/huggingface"
unset HF_HUB_OFFLINE
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example simple
export HF_HUB_OFFLINE=1
```

`--offline` on the Cargo command disables Cargo network access. The Hugging Face downloader is still allowed to use the network because `HF_HUB_OFFLINE` is unset. The `simple` example downloads `config.json`, `tokenizer.json` and `model.safetensors` for the pinned revision into the cache. The cache is about 88 MB. No Hugging Face account or token is required.

After the model is cached, every retrieval command can run with:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
```

The model revision is validated by the backend; substituting a different revision is a different experiment.

### 13.4 Dataset and environment variables

The public labeled collection is:

```text
datasets/chunking/
├── queries.json
├── README.md
└── docs/
    ├── configuration/work-centers.md
    ├── operations/backup-restore.md
    ├── operations/receiving.md
    ├── operations/returns-and-credits.md
    ├── operations/stock-counts.md
    ├── quality/calibration.md
    ├── quality/inspection-failures.md
    ├── reporting/dashboard-metrics.md
    ├── security/authorization.md
    └── troubleshooting/labels-and-scanners.md
```

The relevant environment variables are:

| Variable | Purpose | Value used here |
|---|---|---|
| `HF_HOME` | Shared Hugging Face cache | `$PWD/reference-python/.cache/huggingface` |
| `HF_HUB_OFFLINE` | Prohibit model downloads | `1` after caching |
| `DOCUMENT_SOURCE` | Select synthetic or directory collection | `directory` for the controlled directory experiment |
| `DOCUMENT_ROOT` | Directory to index | `$PWD/datasets/chunking/docs` |
| `DATASET_NAME` | Collection name reported by the API | `larkspur-works-docs-v1` |
| `DOCUMENT_CHUNK_STRATEGY` | Boundary strategy | `fixed` or `heading` |
| `DOCUMENT_CHUNK_TOKENS` | Content-token budget | `128` or `254` |
| `DOCUMENT_CHUNK_OVERLAP` | Overlap tokens | `0`, `16` or `32` |
| `PORT` | Backend listening port | `18080` in the directory examples |
| `BACKEND_URL` | Frontend server-side backend address | `http://127.0.0.1:18080` |
| `TEST_BASE_URL` | Playwright frontend target | `http://127.0.0.1:13000` |
| `CHROME_PATH` | Playwright browser executable | `/usr/bin/google-chrome` on the test machine |

### 13.5 Starting each chunking configuration

The following template starts directory mode against the public collection. The API does not bind its port until the model and indexes are ready.

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1

DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT="$PWD/datasets/chunking/docs" \
DATASET_NAME=larkspur-works-docs-v1 \
DOCUMENT_CHUNK_STRATEGY=heading \
DOCUMENT_CHUNK_TOKENS=128 \
DOCUMENT_CHUNK_OVERLAP=0 \
PORT=18080 \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

Use the values in Table 18 for the five measured configurations. Change only the three `DOCUMENT_CHUNK_*` values for the corresponding row. The default directory configuration in the Phase 11 code is heading 128/0; the synthetic demonstration collection is unaffected and remains on fixed 128/16.

| Configuration | `DOCUMENT_CHUNK_STRATEGY` | `DOCUMENT_CHUNK_TOKENS` | `DOCUMENT_CHUNK_OVERLAP` |
|---|---|---:|---:|
| `fixed-128-0` | `fixed` | 128 | 0 |
| `fixed-128-16` | `fixed` | 128 | 16 |
| `heading-128-0` | `heading` | 128 | 0 |
| `heading-128-16` | `heading` | 128 | 16 |
| `heading-254-32` | `heading` | 254 | 32 |

*Table 18. Directory environment settings for the five measured configurations.*

Verify readiness and the active configuration from another terminal:

```sh
curl -sS http://127.0.0.1:18080/api/health
curl -sS http://127.0.0.1:18080/api/info
```

`/api/info` reports the active collection, document and passage counts, index build time and the `chunking` object. For the controlled public collection, the expected counts are 10 documents and 57/71/69/73/48 passages for the five rows, depending on configuration.

### 13.6 Running the controlled evaluation

The evaluation harness builds all five configurations in one process and writes the committed report:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_chunking
```

To avoid overwriting the committed artifact, pass a temporary output path:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_chunking -- /tmp/chapter-11-chunking.json
```

The harness exits before indexing if the query labels are inconsistent with the documents or identifier expectations. A successful run prints a summary per configuration and a report path. The default report is `benchmarks/chapter-11-chunking.json`.

### 13.7 Interpreting the JSON report

The report has this top-level shape:

| Field | Meaning |
|---|---|
| `dataset_id`, `query_count` | Evaluation collection identifier and query count |
| `model`, `revision`, `dimensions` | Model identity and embedding size |
| `environment` | Architecture, OS, device, precision and execution mode |
| `top_k`, `latency_repetitions` | Retrieval depth and timed repetitions |
| `configurations` | One object per chunking configuration |

Each configuration contains:

- `configuration` (`strategy`, `requested_max_tokens`, `max_tokens`, `overlap`, optional `note`);
- `passage_count`, `average_passage_tokens`, `average_passage_bytes`;
- `index_build_ms`, `estimated_passage_payload_bytes`, `semantic_index_json_bytes`;
- `latency_ms` (median, p95, minimum, maximum, sample count per method);
- `metrics.overall` and `metrics.by_category`;
- `queries` with per-query top-ten results, section flags, identifier information and per-method metrics.

For example:

```sh
jq '.configurations[] |
    {id: .configuration.id,
     passages: .passage_count,
     build_ms: .index_build_ms,
     hybrid_passage: .metrics.overall.hybrid.passage}' \
  benchmarks/chapter-11-chunking.json
```

In `.queries`, the per-query `document` and `passage` sub-objects can be `null` for the four no-relevant-label queries. Query IDs in the report correspond to `datasets/chunking/queries.json`; the report's top-ten results include the result-level `relevant_document` and `relevant_section` flags, while the full label paths are in the query file.

### 13.8 Reproducing the charts and worked examples

The chunk JSON files are generated by the actual implementation, not by a separate chunker:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1

cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example chunking_whitepaper -- \
  datasets/chunking/docs/operations/receiving.md \
  > docs/whitepapers/charts/chunks-receiving.json

cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example chunking_whitepaper -- \
  datasets/chunking/docs/quality/inspection-failures.md \
  > docs/whitepapers/charts/chunks-inspection.json
```

Then regenerate all seven SVG figures from the committed benchmark and chunk data:

```sh
python3 docs/whitepapers/charts/generate_chunking_charts.py
```

The outputs are `fig-1-chunk-timelines.svg` through `fig-7-identifier-context.svg` in [docs/whitepapers/charts/](charts/). The script uses only the Python standard library. It reads the benchmark artifact and the two chunk JSON files; it does not infer values from the paper prose.

### 13.9 Testing the frontend passage-context display

The frontend fixture tests do not need a running Rust backend because they mock the browser's API routes. Start a production Next.js server from one terminal:

```sh
cd frontend/semanticbench-ui
npm ci
npm run build
PORT=13000 npm run start
```

From another terminal, run the fixture and unit tests:

```sh
cd frontend/semanticbench-ui
TEST_BASE_URL=http://127.0.0.1:13000 \
CHROME_PATH=/usr/bin/google-chrome \
npm run test:fixtures
```

The directory-collection fixture renders a mocked result with `passage_metadata` and asserts that the card shows the heading breadcrumb and `L5–L9`; the application-information test asserts the active chunking row. The suite has 11 tests.

For a real directory UI check with the public data, start the backend using Section 13.5 with `heading`, 128, 0 on port 18080. Then start the frontend with the same build:

```sh
cd frontend/semanticbench-ui
BACKEND_URL=http://127.0.0.1:18080 \
PORT=13000 \
npm run start
```

Open `http://127.0.0.1:13000`, select **Compare all three**, and search for `RCV-204` or `How do I reverse a posted receipt?`. Expected: result cards show the relative source path, heading breadcrumb, one-based line range and token count; **About this lab** shows `heading · 128 tokens · overlap 0`; the synthetic example buttons are hidden. Clicking a result title opens the complete source document. This manual check is about the public collection; it is not the private ForgeLogicWorks acceptance.

### 13.10 Private real-world reproduction boundary

The ForgeLogicWorks acceptance is not part of the public reproduction sequence. To repeat it, an operator would need read-only access to that tree and would use the same directory environment variables with `DOCUMENT_ROOT` pointing to it, heading 128/0, and the six queries plus `RR-P0-01` and `CAL-002`. The results in Section 10 are qualitative observations, not a public benchmark. The chart and table numbers in Sections 6–9 do not depend on that private collection.

## 14. Threats to validity and limitations

### 14.1 Evaluation collection and labels

- **Small synthetic collection.** The controlled experiment uses 10 documents and 29 queries, of which 25 are answerable. The collection is too small for stable category-level estimates or for a claim about enterprise documentation in general. The large nominal differences are evidence for this collection and this implementation, not a population estimate.
- **No independent relevance annotation.** The labels were authored during Phase 11 by inspecting the documents. They were frozen before the experiments, but they were not produced by an independent annotation team and there is no inter-annotator agreement measure. Label errors or the author's expectations can influence every configuration in the same direction, and the paper cannot estimate that error.
- **Dataset construction bias.** The collection was deliberately populated with procedures, nested headings, exact identifiers, similar-but-unrelated sections, long sections and section-context questions. That makes it a useful stress test for document structure, but it is not a random sample of user questions or documents. The measured advantage may be larger in a heading-rich collection than in a collection of short, heading-free records.
- **Alignment between heading boundaries and relevance labels.** This is the central threat. Passage-level labels are exact heading paths, and the heading-aware strategy preserves those paths. A fixed-token passage can contain useful text from a section while its heading metadata points at the previous section, causing a section miss under the exact-match rule. The metric therefore measures content retrieval and section-metadata alignment together. The real-world acceptance, where no heading-path labels exist, showed mixed top-rank outcomes. The controlled advantage should not be read as proof that fixed-token chunks contain no useful text.
- **Document-level saturation.** Every answerable query has one relevant document, and most configurations found it with document Recall@1 = 1.000. The document-level metric is therefore not a strong discriminator. This is a property of the dataset construction as well as of the retrieval system.
- **No graded relevance.** All labels are binary. The evaluation does not measure whether a useful procedure is short, complete, current or easy to act on. A 13-token tail and a complete procedure can both count as a section hit if their heading path matches.
- **No plain-text labeled evaluation.** The labeled collection contains only Markdown files. The plain-text fallback is covered by tests, but not by a retrieval-quality measurement. The behavior on heading-free text is therefore less established.

### 14.2 Model, format and domain scope

- **Single embedding model.** Only one model and tokenizer version were tested. The interaction between chunking and model choice, model size, tokenizer vocabulary or a different maximum window is unknown. The study can say that chunking matters with this model; it cannot rank chunking policies independently of the model.
- **Limited document formats.** The directory loader supports `.md` and `.txt` only. PDF, Word, HTML, OCR and complex document pipelines are out of scope. A format with implicit hierarchy but no Markdown headings would exercise different chunking decisions.
- **Limited domains.** All public documents are fictional manufacturing and quality procedures. The exact categories and the amount of procedural structure may not represent legal, medical, software, financial or general enterprise corpora.
- **Limited query types.** The 29 queries cover seven intended categories, but real users also issue ambiguous, multi-hop, comparative, typographical-error and conversational queries. Those were not systematically represented.
- **Limited real-world query coverage.** The ForgeLogicWorks acceptance used six prompt-derived queries plus two identifier checks. There are no relevance labels, no category coverage analysis and no repeated trials. It is exploratory evidence about behavior, not an estimate of real-world retrieval quality.
- **No model for query intent.** Chunking and ranking can favor a technically relevant audit finding over a direct operational procedure, as the stock-count acceptance showed. The study did not test user-intent classification, task-aware ranking or result diversification.

### 14.3 Real-world, timing and operational evidence

- **Uncontrolled full-tree timing observations.** The historical fixed baseline and the candidate build were separate runs. The candidate build ran while other local verification work was active, and the baseline is historical rather than paired. The 18.9-minute versus 11.4-minute comparison is an observed cost, not a controlled speed ratio. The chunking-only 22× ratio is more isolated but still a single observation on one private tree.
- **Real-world top-ranking regressions.** The candidate's top result was less useful for reverse-receipt and stock-count queries and the inspection source coverage regressed. A controlled synthetic gain does not guarantee a top-1 improvement on a larger collection.
- **Short trailing passages.** The fixed 128/0 example ended with a 22-token passage; fixed 128/16 produced eleven 6–16-token windows in one document; a real-world heading-aware top result was 13 tokens. Neither the token-budget constraint nor section preservation guarantees a minimum useful passage length. The current metrics do not penalize short fragments directly.
- **Implementation-specific overlap cascade.** The fixed 128/16 exact-identifier and passage-count results are partly a consequence of the overlap/boundary interaction shown in Figure 6. That makes the fixed-overlap result an implementation case study, not a clean estimate of the general value of overlap. A different boundary policy or a guard could change it.
- **No persisted directory indexes.** Directory mode rebuilds in memory at startup. The measured startup cost is repeated every time the process starts, and the paper does not measure cold/warm persisted-index behavior, invalidation or cache disk footprint. The current startup cost is therefore not representative of a production persisted-index deployment.
- **No parent-heading context in embedding inputs.** The section hierarchy is stored as metadata and displayed, but it is not prepended to the text embedded or indexed by BM25. A short passage may lack the heading context in its vector. The study did not test heading-prefixed embeddings or a separate heading index, and it cannot say whether one would improve these results.
- **Identifier grammar limits.** The hybrid layer recognizes a specific ASCII identifier shape. Numeric-only codes, codes with spaces, non-ASCII identifiers, composite references and identifiers inside prose punctuation may not be recognized in the same way. The public labels use identifier-shaped codes; a different identifier grammar could change detection and ranking behavior.

### 14.4 Measurement and inference

- **No statistical significance testing.** The paper reports descriptive differences and does not compute confidence intervals or p-values. With 25 answerable queries and single-source labels, the appropriate inferential methods are not obvious, but the absence of inference limits conclusions about population effects.
- **No multiple-run build protocol for index times.** Query latency was repeated, but each configuration's index build time was recorded once. Absolute build times are sensitive to machine load and process state. Build-time comparisons should be treated as local timing observations.
- **No RAG answer-quality evaluation.** The project did not evaluate generative answer quality. A better retrieval layer may still produce poor generated answers, and a generated answer can be wrong even when the retrieved passage is relevant. The architecture discussion makes no claim otherwise.
- **No production security or load testing.** The implementation is a local demonstration. It has no authentication, multi-tenancy, access control, audit logging, concurrent-user throughput measurement or production security model. The identifier and provenance results should not be interpreted as a validation of any regulated process.
- **Label alignment is also a design risk.** The repository chose heading-aware 128/0 as the directory default based on this evaluation. If the labels favor heading structure more than real users' information needs do, that default could overfit the evaluation. The mixed real-world results are the reason to keep monitoring this decision and to revisit it on a larger labeled corpus.

### 14.5 What would strengthen the evidence

The next useful validation would include:

- an independently annotated evaluation set with multiple reviewers;
- labels that include both heading-path relevance and content-overlap relevance, so fixed-chunk recall is not judged only by its starting heading;
- a larger and more diverse document collection, including headings-free and poorly structured documents;
- multiple embedding models and input windows;
- multiple chunkers or a fixed-boundary implementation without the overlap cascade;
- a blind human task-success evaluation for top-ranked passage usefulness;
- a controlled, paired full-tree build and startup benchmark, including persisted-index cold and warm runs.

These are follow-up studies, not claims made by the present paper.

## 15. Conclusion

This study asked whether document structure and chunking strategy change retrieval quality when the embedding model, query labels and retrieval algorithms are held constant. The answer on the public controlled collection is yes, with important qualifications.

- **RQ1: Does preserving structure improve passage-level retrieval?** Yes on this collection. Heading-aware 128/0 improved passage Recall@1 by 41.0 percentage points for semantic, 47.0 for BM25 and 44.0 for hybrid retrieval relative to fixed 128/0. Recall@5 and MRR@10 also improved. Document-level retrieval was already near ceiling and did not show the same effect.
- **RQ2: Does overlap improve accuracy?** It did not improve this dataset. Fixed 128/16 was worse than fixed 128/0 on all main passage metrics and increased duplicate and outside-labeled identifier results. Heading-aware overlap was small and mixed. A direct chunk inspection found an eleven-passage near-duplicate cascade that makes the fixed-overlap result partly an implementation case study. The finding is not a universal verdict on overlap.
- **RQ3: Do semantic and lexical methods benefit equally?** Both benefited, but not identically. BM25 had the largest relative Recall@1 gain (+134.3%) because it started lower; semantic finished higher in absolute Recall@1 and MRR at heading 128/0. Hybrid was not uniformly superior at passage retrieval, though it retained its advantage for exact-identifier category results.
- **RQ4: Does heading-aware chunking improve exact-identifier context?** Yes in the controlled section-level measurement. Identifier detection was already perfect for all configurations, but fixed-token results returned identifier-bearing passages outside their labeled sections more often. Every heading-aware configuration returned no such outside-labeled results. The improvement is about context and section ranking, not detection.
- **RQ5: What is the computational cost?** Structure-aware preparation was slower: about 22 times slower for chunking only on the real tree, with more passages and a larger payload. Query latency was dominated by CPU inference and did not show a large practical difference in the available observations. The full-tree build comparison is uncontrolled and should not be used as a clean speed ratio.
- **RQ6: Do improvements transfer to a larger real collection?** The evidence is mixed. The candidate found relevant material in the top five for all six acceptance queries, improved some explanations, and preserved provenance, but also produced several worse top-ranked results, including a 13-token receipt-reversal tail above a complete UAT procedure. The private acceptance is qualitative and unlabeled, so it cannot quantify a real-world gain.

The broader conclusion is that document preparation deserves the same experimental attention as model selection and ranking. An embedding can be numerically correct and still be computed over a passage that splits a procedure from its heading, folds an identifier into the wrong section, or reduces a relevant section to a tiny suffix. A better model may improve representation within a passage; it does not automatically choose better passage boundaries.

For SemanticBench-RS, the controlled evidence supported heading-aware 128/0 as the directory default, while the synthetic demonstration remained on its original fixed 128/16 configuration. That is a local, evidence-based choice. The real-world regressions and the label-alignment issue are reasons to keep measuring that choice on more documents and more independently labeled queries.

The highest-value next steps are concrete:

1. Repair the overlap boundary interaction that produced the tiny near-duplicate windows and investigate minimum-useful-length handling for trailing passages.
2. Profile document parsing, boundary search and tokenizer work so that the 22× chunking-only ratio can be attributed to specific components.
3. Persist directory indexes keyed by source fingerprint, model revision and chunking configuration, and measure cold and warm startup.
4. Build a larger, independently annotated evaluation set that distinguishes section-metadata alignment from content usefulness.
5. Test parent-heading context in embedding input, a different overlap policy, larger input windows and additional embedding models under controlled conditions.
6. Evaluate downstream RAG answer quality only after retrieval and provenance have been measured on their own.

The study does not show that heading-aware chunking universally outperforms fixed-token chunking. It does show that chunking is a measurable, material retrieval variable and that a system claiming to return the answer—not merely the document—should be evaluated at the passage level.

## References and repository evidence

The empirical claims in this paper are based on the following repository materials. No external literature results are used for the measurements. The model revision and retrieval code are pinned.

- Phase 11 implementation, design, results and acceptance record: [docs/11-heading-aware-chunking.md](../11-heading-aware-chunking.md)
- Machine-readable controlled benchmark: [benchmarks/chapter-11-chunking.json](../../benchmarks/chapter-11-chunking.json)
- Public fictional evaluation collection: [datasets/chunking/README.md](../../datasets/chunking/README.md) and [datasets/chunking/queries.json](../../datasets/chunking/queries.json)
- Chunking implementation: [backend/src/chunking.rs](../../backend/src/chunking.rs)
- Controlled evaluation harness: [backend/examples/evaluate_chunking.rs](../../backend/examples/evaluate_chunking.rs)
- Worked-example chunk generator: [backend/examples/chunking_whitepaper.rs](../../backend/examples/chunking_whitepaper.rs)
- Semantic index and retrieval: [backend/src/search.rs](../../backend/src/search.rs)
- BM25 implementation: [backend/src/bm25.rs](../../backend/src/bm25.rs)
- Hybrid identifier and RRF implementation: [backend/src/hybrid.rs](../../backend/src/hybrid.rs)
- Model loader, tokenizer and embedding implementation: [backend/src/lib.rs](../../backend/src/lib.rs)
- Directory source configuration: [backend/src/source.rs](../../backend/src/source.rs)
- Phase 09 hybrid retrieval guide: [docs/09-identifier-aware-hybrid-retrieval.md](../09-identifier-aware-hybrid-retrieval.md)
- Phase 09 benchmark artifact: [benchmarks/chapter-09-comparison.json](../../benchmarks/chapter-09-comparison.json)
- Phase 10 directory guide and acceptance observations: [docs/10-configurable-document-directory.md](../10-configurable-document-directory.md)
- Earlier paraphrase-sensitivity white paper: [semantic-search-paraphrase-sensitivity.md](semantic-search-paraphrase-sensitivity.md)
- Chart and diagram generator: [docs/whitepapers/charts/generate_chunking_charts.py](charts/generate_chunking_charts.py)
- Worked-example chunk data: [chunks-receiving.json](charts/chunks-receiving.json) and [chunks-inspection.json](charts/chunks-inspection.json)
- Operational run, test and environment guide: [docs/RUN-AND-TEST.md](../RUN-AND-TEST.md)
The private ForgeLogicWorks documentation tree used for the Section 10 acceptance is not distributed as a source tree. Historical records and prompts retain some private source descriptors, identifiers and query text; they are not approved for redistribution without owner review. The Phase 16 privacy review records this as a blocker.
