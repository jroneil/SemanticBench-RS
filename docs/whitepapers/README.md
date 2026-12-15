# SemanticBench-RS white papers

SemanticBench-RS has three complementary learning paths: building through the
[tutorial](../../tutorial/README.md), reproducing development through preserved
prompts, and investigating through technical white papers and reproducible
experiments. This register lists the committed research papers and the
unnumbered companion documents. The papers are research reports, not
implementation guides; each links to the code, data and benchmark artifacts
that support its claims.

## Numbered papers

| Paper | Title | Phase | Publication date | File |
|---|---|---|---|---|
| 02 | The Impact of Document Structure and Chunking Strategy on Semantic, Lexical and Hybrid Information Retrieval | Phase 11A | December 15, 2026 | [02-document-structure-and-chunking-strategy.md](02-document-structure-and-chunking-strategy.md) |
| 04 | Beyond Token Boundaries: The Effects of Contextual Enrichment and Passage Balancing on Information Retrieval | Phase 13A | December 15, 2026 | [04-contextual-passage-enrichment.md](04-contextual-passage-enrichment.md) |

No committed Markdown white paper numbered `01` or `03` is present in this
repository. The earlier preliminary paper and the two Word overviews are listed
below as unnumbered documents rather than retroactively assigned numbers. The
Phase 12 persistence work is documented in
[docs/12-persistent-directory-indexes-and-performance.md](../12-persistent-directory-indexes-and-performance.md)
and [benchmarks/chapter-12-persistence.json](../../benchmarks/chapter-12-persistence.json);
there is no separately committed numbered Phase 12 white paper. The Phase 13A
requested identifier `04` is retained and the gap is recorded explicitly.

## Paper 04 — Beyond Token Boundaries

**Paper number:** 04  
**Title:** Beyond Token Boundaries: The Effects of Contextual Enrichment and Passage Balancing on Information Retrieval  
**Subtitle:** A Reproducible Experimental Study of Semantic, Lexical and Hybrid Retrieval Using Rust, Hugging Face and Candle  
**Author:** Joe ONeil  
**Project:** SemanticBench-RS  
**Publication date:** December 15, 2026  
**Paper version:** 1.0  
**Status:** Technical white paper — Phase 13A  
**Implementation revision:** `0fa8a58`  
**Tested implementation revision:** `9b014aaeb2c88875a4650f3dcfe1e1549b5f8d36` (benchmark artifact; `git_worktree_dirty: false`)  
**Phase 13 starting revision:** `e1a8fc6`  
**Phase 13 final documentation revision:** `037e6c8`  
**Paper file:** [04-contextual-passage-enrichment.md](04-contextual-passage-enrichment.md)

### Abstract

A retrieval system can return a relevant document while returning a passage
that is too small, ambiguous or detached from its procedure to be useful. This
paper studies pair-local tail balancing and deterministic heading-context
enrichment in a CPU-only Rust retrieval platform built on Hugging Face
tokenizers and Candle. On a new eight-document, 33-query fictional collection
with 15 procedural source-span annotations, configuration F raises semantic
passage MRR from 0.714 to 0.789, BM25 passage MRR from 0.798 to 0.899, hybrid
passage MRR from 0.724 to 0.842 and hybrid top-five procedural completeness
from 0.800 to 1.000. C and E reach a higher semantic passage MRR of 0.804,
showing that the strongest semantic and hybrid configurations differ. F
increases embedding input tokens by 9.9%/18.6% and persisted bytes by
33.7%/34.6% on the public collections, while embedding dimensions and passage
counts are unchanged. Exact hybrid identifier accuracy remains 1.000 because
the exact map reads only source evidence; context-only identifier matches
remain visible. Context increases duplicate-document occurrences. A sanitized
1,126-document acceptance improves reverse-receipt and inspection cases but
does not resolve the stock-count audit-finding regression. The study is small,
authored and not independently annotated; it does not establish universal
retrieval improvement or evaluate generative answer quality. See the paper for
the full abstract, tables, negative findings and limitations.

### Related tutorial and phase chapters

- [Chapter 04 — Embedding correctness and parity](../../tutorial/04-embedding-correctness-and-parity.md)
- [Chapter 05 — Semantic search](../../tutorial/05-semantic-document-search.md)
- [Chapter 06 — BM25 keyword search](../../tutorial/06-bm25-keyword-search.md)
- [Chapter 07 — Axum REST API](../../tutorial/07-axum-rest-api.md)
- [Chapter 08 — Next.js frontend](../../tutorial/08-nextjs-search-interface.md)
- [Phase 09 — Identifier-aware hybrid retrieval](../09-identifier-aware-hybrid-retrieval.md)
- [Phase 10 — Configurable document directories](../10-configurable-document-directory.md)
- [Phase 11 — Heading-aware chunking](../11-heading-aware-chunking.md)
- [Phase 12 — Persistent directory indexes](../12-persistent-directory-indexes-and-performance.md)
- [Phase 13 — Contextual passage enrichment and tail balancing](../13-contextual-passage-enrichment.md)

### Supporting benchmark artifacts

- [Phase 13 benchmark artifact](../../benchmarks/chapter-13-contextual-enrichment.json)
- [Phase 13 sanitized private acceptance](../../benchmarks/chapter-13-raw/private-acceptance.json)
- [Phase 13 evaluation harness](../../backend/examples/evaluate_contextual_enrichment.rs)
- [Phase 13 supplemental dataset](../../datasets/contextual-enrichment/README.md)
- [Phase 13 query labels](../../datasets/contextual-enrichment/queries.json)
- [Phase 11 chunking benchmark](../../benchmarks/chapter-11-chunking.json)
- [Phase 12 persistence benchmark](../../benchmarks/chapter-12-persistence.json)

### Reproducibility instructions

The complete walkthrough is [Section 21 of the paper](04-contextual-passage-enrichment.md#21-reproducibility-guide),
with the environment and test commands in [docs/RUN-AND-TEST.md](../RUN-AND-TEST.md).
The public reproduction needs only the repository, the pinned model cache and
the public datasets. The private acceptance is exploratory and requires
authorized access to a read-only external tree; it is not a public reproduction
target. The chart generator and boundary data are in
[docs/whitepapers/charts/](charts/).

## Unnumbered papers and companion documents

- [*Numerical Parity Does Not Guarantee Retrieval Accuracy*](semantic-search-paraphrase-sensitivity.md) — preliminary white paper for Chapters 4–5; it covers native-Rust/Python embedding parity and paraphrase sensitivity. It is not number-prefixed in the repository.
- *Searching for meaning, words and identity: SemanticBench: A local retrieval research platform for manufacturing documents* — Word research-baseline overview, [SemanticBench-White-Paper.docx](SemanticBench-White-Paper.docx).
- *Searching for meaning versus matching text: A SemanticBench case study in retrieval behavior and identifier accuracy* — Word case study, [SemanticBench-Retrieval-Behavior.docx](SemanticBench-Retrieval-Behavior.docx).

The two Word overviews and the preliminary Markdown paper are preserved
companions. They are not replacements for the numbered papers, and this
register does not invent a missing paper number.

## Research notes and provenance

The white papers use committed repository evidence as the numerical source.
They preserve historical artifacts rather than overwriting them; when a later
phase discovers a documentation or representation discrepancy, the paper or
the associated guide records it. The papers do not use generative model output
as measurement. The papers are independent of the implementation tutorial, but
they link to the tutorial chapters that explain the code.

The Phase 13A paper is a documentation and research phase. It does not change
retrieval algorithms, chunking, context enrichment, defaults, labels or the
synthetic demonstration. See its verification section for the checked
revisions, the 47-byte Phase 11 representation difference, relative-improvement
rounding and the corrected stock-count acceptance row. The preserved Phase 13A
research prompt is [prompts/13a-contextual-passage-enrichment-whitepaper.md](../../prompts/13a-contextual-passage-enrichment-whitepaper.md).
