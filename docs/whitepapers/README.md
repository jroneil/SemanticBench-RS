# SemanticBench-RS white papers

SemanticBench-RS has three complementary learning paths: building through the
[tutorial](../../tutorial/README.md), reproducing development through preserved
prompts, and investigating through technical white papers and reproducible
experiments. This register lists the committed papers and the unnumbered companion
documents. The numbered papers include conceptual introductions and research
reports, not implementation guides; each links to the code, data and benchmark
artifacts that support its claims. Readers unfamiliar with practical AI
architecture should start with Paper 00.

## Numbered papers

| Paper | Title | Phase | Publication date | File |
|---|---|---|---|---|
| 00 | AI Where It Matters: Integrating Neural Networks with Traditional Software Engineering | Conceptual introduction, written after Phase 14 | December 15, 2026 (retrospective) | [00-ai-where-it-matters.md](00-ai-where-it-matters.md) |
| 02 | The Impact of Document Structure and Chunking Strategy on Semantic, Lexical and Hybrid Information Retrieval | Phase 11A | December 15, 2026 | [02-document-structure-and-chunking-strategy.md](02-document-structure-and-chunking-strategy.md) |
| 03 | The Computational Cost of Local Semantic Search: Index Persistence, Startup Performance and Retrieval Correctness | Phase 12A | December 15, 2026 (retrospective; published after Paper 04) | [03-index-persistence-and-performance.md](03-index-persistence-and-performance.md) |
| 04 | Beyond Token Boundaries: The Effects of Contextual Enrichment and Passage Balancing on Information Retrieval | Phase 13A | December 15, 2026 | [04-contextual-passage-enrichment.md](04-contextual-passage-enrichment.md) |
| 05 | Beyond Full Rebuilds: Incremental Indexing, Computational Reuse and Retrieval Correctness in Local Information Retrieval | Phase 14A | December 16, 2026 | [05-incremental-indexing.md](05-incremental-indexing.md) |

No committed Markdown white paper numbered `01` is present in this repository.
The earlier preliminary paper and the two Word overviews are listed below as
unnumbered documents rather than retroactively assigned numbers. Paper 01 is
therefore **not** marked complete. The planned title “Semantic retrieval and
paraphrase sensitivity” corresponds most closely to the unnumbered preliminary
study; Phase 14C does not retroactively promote it to a numbered paper.

Paper 05 is now committed as the Phase 14A incremental-indexing study. It uses
the [Phase 14 guide](../14-incremental-document-indexing.md),
[chapter-14 benchmark](../../benchmarks/chapter-14-incremental-indexing.json) and
public dataset as its evidence. It was written after Phase 14C reconciled the
tutorial and documentation; it does not change the application or close the
separate Paper 01 gap.

The numeric order of the numbered papers is not publication order. Paper 04
(Phase 13A) was published first. Paper 03 (Phase 12A) is a retrospective
publication released after Paper 04; it fills the missing Phase 12 position
without changing Paper 04's publication-time record. Paper 04's own text noted
that no Markdown paper numbered `03` was committed when it was published; that
statement is preserved as part of Paper 04's history, and Paper 03 is the later
retrospective paper. Paper 05 (Phase 14A) follows the Phase 14 implementation and the Phase 14C
documentation reconciliation; it is a later research write-up, not a Phase 14
implementation change. It is the fifth committed numbered paper (00, 02, 03, 04,
05), while Paper 01 remains uncommitted.

Paper 00 is a retrospective conceptual introduction written after Phase 14. It
is numbered 00 for reading order, not chronology; it does not alter the
publication-time record above. It is the recommended starting point for readers
unfamiliar with practical AI architecture. The Phase 12 persistence work is documented by Paper 03,
[docs/12-persistent-directory-indexes-and-performance.md](../12-persistent-directory-indexes-and-performance.md)
and [benchmarks/chapter-12-persistence.json](../../benchmarks/chapter-12-persistence.json).

## Suggested reading order

Start with [Paper 00](00-ai-where-it-matters.md), then progress through the
technical research papers:

1. [Paper 00 — AI Where It Matters](00-ai-where-it-matters.md) — conceptual introduction.
2. [Paper 02 — Document Structure and Chunking Strategy](02-document-structure-and-chunking-strategy.md).
3. [Paper 03 — The Computational Cost of Local Semantic Search](03-index-persistence-and-performance.md).
4. [Paper 04 — Beyond Token Boundaries](04-contextual-passage-enrichment.md).
5. [Paper 05 — Beyond Full Rebuilds](05-incremental-indexing.md).
6. The implementation guides for [Phase 09](../09-identifier-aware-hybrid-retrieval.md), [Phase 10](../10-configurable-document-directory.md), [Phase 11](../11-heading-aware-chunking.md), [Phase 12](../12-persistent-directory-indexes-and-performance.md), [Phase 13](../13-contextual-passage-enrichment.md) and [Phase 14](../14-incremental-document-indexing.md).

This is reading order, not publication order. The chronology above records the
earlier publication relationships; Paper 00 was written after Phase 14.

## Paper 00 — AI Where It Matters

**Paper number:** 00  
**Title:** AI Where It Matters: Integrating Neural Networks with Traditional Software Engineering  
**Subtitle:** A Practical Study of Local Artificial Intelligence Using Hugging Face, Rust and Candle  
**Author:** Joe ONeil  
**Project:** SemanticBench-RS  
**Publication date:** December 15, 2026 (retrospective; written after Phase 14)  
**Paper version:** 1.0  
**Status:** Technical white paper — retrospective introductory paper  
**Referenced repository revision:** `7f44f29e22a5e07efaadd594618a2113e09e01fa`  
**Phase 14 implementation revision:** `400dd96a938a706e64b30d5742788acdba23451f`  
**Paper file:** [00-ai-where-it-matters.md](00-ai-where-it-matters.md)

### Abstract

Modern AI-powered applications do not necessarily require conversational large
language models, autonomous agents or hosted AI services. They can use a
pretrained neural network for one bounded capability while conventional software
handles preparation, retrieval, persistence, validation and application
behavior. SemanticBench-RS illustrates this architecture with a local
`all-MiniLM-L6-v2` embedding model, Rust Candle inference, semantic and BM25
retrieval, hybrid rank fusion, persistent indexes and Phase 14 incremental
indexing. The paper explains why AI is an architectural component rather than
the whole architecture, distinguishes learned inference from deterministic
processing, examines computational reuse and local deployment, and argues for
deterministic verification. It treats AI-assisted development as separate from
AI-powered runtime behavior. It does not introduce a new benchmark or change
application behavior.

### Related tutorials

- [Chapter 01 — Hugging Face fundamentals](../../tutorial/01-hugging-face.md)
- [Chapter 02 — Python reference embeddings](../../tutorial/02-python-reference.md)
- [Chapter 03 — Rust and Candle inference](../../tutorial/03-rust-candle-inference.md)
- [Chapter 04 — Embedding correctness and parity](../../tutorial/04-embedding-correctness-and-parity.md)
- [Chapter 05 — Semantic document search](../../tutorial/05-semantic-document-search.md)
- [Chapter 06 — BM25 keyword search](../../tutorial/06-bm25-keyword-search.md)
- [Chapter 07 — Axum REST API](../../tutorial/07-axum-rest-api.md)
- [Chapter 08 — Next.js frontend](../../tutorial/08-nextjs-search-interface.md)
- [Phase 09 — Identifier-aware hybrid retrieval](../09-identifier-aware-hybrid-retrieval.md)
- [Phase 10 — Configurable document directories](../10-configurable-document-directory.md)
- [Phase 11 — Heading-aware chunking](../11-heading-aware-chunking.md)
- [Phase 12 — Persistent directory indexes](../12-persistent-directory-indexes-and-performance.md)
- [Phase 13 — Contextual passage enrichment](../13-contextual-passage-enrichment.md)
- [Phase 14 — Incremental document indexing](../14-incremental-document-indexing.md)

### Related research papers

- [Paper 02 — Document Structure and Chunking Strategy](02-document-structure-and-chunking-strategy.md)
- [Paper 03 — The Computational Cost of Local Semantic Search](03-index-persistence-and-performance.md)
- [Paper 04 — Beyond Token Boundaries](04-contextual-passage-enrichment.md)
- [Paper 05 — Beyond Full Rebuilds](05-incremental-indexing.md)
- [Preliminary paraphrase study](semantic-search-paraphrase-sensitivity.md) (unnumbered)

### Supporting artifacts

- [Paper 00 file](00-ai-where-it-matters.md)
- [Paper 00 diagram generator](charts/generate_paper00_diagrams.py)
- [Paper 00 figure source data](charts/paper00-sources.json)
- [Phase 14 benchmark artifact](../../benchmarks/chapter-14-incremental-indexing.json)
- [Phase 14 guide](../14-incremental-document-indexing.md)
- [Paper 00 prompt](../../prompts/14b-introductory-ai-architecture-whitepaper.md)
- [White paper register](README.md)

### Reproducibility

The paper uses committed repository evidence and verified public literature. It
runs no new benchmark. Its seven conceptual SVG figures are generated by:

```sh
python3 docs/whitepapers/charts/generate_paper00_diagrams.py
```

The script uses the Python standard library and the existing shared SVG helpers;
it reads `paper00-sources.json` and the Phase 14 benchmark artifact. The figures
are conceptual and should not be read as experimental measurements. The paper's
project-specific values are cited to committed guides, papers and benchmark
artifacts. The author-reported 98% execution estimate is not an independent
productivity measurement. The project records owner review and automated
verification; no formal independent peer review is claimed. No private source
content is added by Paper 00, and no application behavior, model inference,
retrieval algorithm, persistence schema, default configuration, relevance label
or historical benchmark artifact is changed.

## Paper 03 — The Computational Cost of Local Semantic Search

**Paper number:** 03  
**Title:** The Computational Cost of Local Semantic Search: Index Persistence, Startup Performance and Retrieval Correctness  
**Subtitle:** A Reproducible Performance Engineering Study Using Rust, Hugging Face, Candle and Local Technical Document Collections  
**Author:** Joe ONeil  
**Project:** SemanticBench-RS  
**Publication date:** December 15, 2026 (retrospective; published after Paper 04)  
**Paper version:** 1.0  
**Status:** Technical white paper — Phase 12A (retrospective publication)  
**Historical tested implementation revision:** `bdc0bf20056ba3ef2c65a84a49ca1fcad6ecbf85` (benchmark artifact; `git_worktree_dirty: false`)  
**Phase 12 implementation revision:** `bdc0bf20056ba3ef2c65a84a49ca1fcad6ecbf85`  
**Phase 12 evidence/documentation revision:** `e1a8fc6`  
**Phase 12 starting revision:** `e3b546f0452452107f6122e5c40c5cd076ecfadb`  
**Phase 11A preparatory paper:** `f2cd69e1a4e6a0d82fd394149031cd0237d97561`  
**Related later papers:** [Paper 04 — Beyond Token Boundaries](04-contextual-passage-enrichment.md), published before this retrospective paper; [Paper 05 — Beyond Full Rebuilds](05-incremental-indexing.md), Phase 14A  
**Paper file:** [03-index-persistence-and-performance.md](03-index-persistence-and-performance.md)

### Abstract

A local semantic search system spends substantial CPU work before it can answer
a query: discovery, reading, normalization, chunking, embedding, lexical index
construction, validation and persistence. This retrospective paper studies the
Phase 12 evidence on a 1,126-document technical documentation collection and a
10-document public collection. A heading-aware chunker's repeated tokenization
was a confirmed bottleneck (666.9 MB of tokenized text and 98,849 tokenizer
calls in the private baseline); guarded token-offset optimizations reduced
private heading chunking from 246,290.03 ms to 16,148.89 ms (about 15.25×) with
identical passage digests, while the public full pipeline remained
embedding-dominated and showed no reliable speedup. Persistent schema-1
indexes reduced public process readiness from 3,818.99 ms cold to 152.79 ms
warm (about 25×) and private process readiness from 896,630 ms to 2,280 ms
(about 393×). The private cache was 70,701,410 bytes for a 6,120,020-byte
source; it stores embeddings, JSON documents/passages/BM25, metadata and source
text, and is not compressed. Correctness checks include a byte-equivalent
five-configuration snapshot, 58 tests, fresh/load and cross-process parity,
sanitized private cold/warm parity for six queries, 6/6 provenance, and the
`PRIVATE-ID-001`/`CAL-002` identifier outcomes. The Phase 9 regression is exact; the
Phase 11 regression differs only by +47 bytes in five semantic-index size
estimates because the source fingerprint moved from FNV to SHA-256. The study
is limited by a single CPU/model environment, single-run chunking profiles, no
query-latency benchmark, no incremental/partial reuse, no reader lease, no
cache eviction and an unlabeled private acceptance. It does not claim universal
speedups. See the paper for the full tables, negative findings and limitations.

### Related tutorial and phase chapters

- [Chapter 04 — Embedding correctness and parity](../../tutorial/04-embedding-correctness-and-parity.md)
- [Chapter 05 — Semantic document search](../../tutorial/05-semantic-document-search.md)
- [Chapter 06 — BM25 keyword search](../../tutorial/06-bm25-keyword-search.md)
- [Chapter 07 — Axum REST API](../../tutorial/07-axum-rest-api.md)
- [Chapter 08 — Next.js frontend](../../tutorial/08-nextjs-search-interface.md)
- [Phase 09 — Identifier-aware hybrid retrieval](../09-identifier-aware-hybrid-retrieval.md)
- [Phase 10 — Configurable document directories](../10-configurable-document-directory.md)
- [Phase 11 — Heading-aware chunking](../11-heading-aware-chunking.md)
- [Phase 12 — Persistent directory indexes](../12-persistent-directory-indexes-and-performance.md)
- [Phase 13 — Contextual passage enrichment and tail balancing](../13-contextual-passage-enrichment.md)

### Supporting benchmark artifacts

- [Phase 12 benchmark artifact](../../benchmarks/chapter-12-persistence.json)
- [Phase 12 public harness raw output](../../benchmarks/chapter-12-raw/evaluate-persistence-public.json)
- [Phase 12 raw evidence directory](../../benchmarks/chapter-12-raw/README.md)
- [Phase 12 evaluation harness](../../backend/examples/evaluate_persistence.rs)
- [Phase 12 persistence demonstration](../../backend/examples/persistence_demo.rs)
- [Phase 12 guide](../12-persistent-directory-indexes-and-performance.md)
- [Phase 11 chunking benchmark](../../benchmarks/chapter-11-chunking.json)
- [Phase 11 guide](../11-heading-aware-chunking.md)
- [Phase 9 comparison benchmark](../../benchmarks/chapter-09-comparison.json)
- [Paper 03 charts and generator](charts/)
- [Paper 03 historical chart data](charts/phase12-historical.json)

### Reproducibility instructions

The complete historical procedure is [Section 20 of the paper](03-index-persistence-and-performance.md#20-reproducibility-guide),
with the environment and test commands in [docs/RUN-AND-TEST.md](../RUN-AND-TEST.md).
The public reproduction needs only the repository, the pinned model cache and
the public datasets. The private acceptance requires authorized access to a
read-only external tree and is not a public reproduction target. The paper
records an isolated-worktree prerequisite: a fresh checkout does not contain
the generated synthetic indexes, so those must be built before the full test
suite. The chart generator and historical data are in
[docs/whitepapers/charts/](charts/).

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
**Related later paper:** [Paper 05 — Beyond Full Rebuilds](05-incremental-indexing.md), Phase 14A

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
1,126-document acceptance improves PRIVATE-Q001 and PRIVATE-Q002 cases but
does not resolve the PRIVATE-Q004 negative ranking. The study is small,
authored and not independently annotated; it does not establish universal
retrieval improvement or evaluate generative answer quality. See the paper for
the full abstract, tables, negative findings and limitations.

> **Sanitization note.** Private-collection references in Paper 04 and related artifacts use
> anonymous labels (`PRIVATE-Q###`, `PRIVATE-SOURCE-###`, `PRIVATE-ID-###`). Private source
> descriptions, section headings, paths, query text and identity metadata were removed or
> generalized; the private collection is not distributed. All measured counts, ranks, timings
> and conclusions are preserved.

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

## Paper 05 — Beyond Full Rebuilds

**Paper number:** 05  
**Title:** Beyond Full Rebuilds: Incremental Indexing, Computational Reuse and Retrieval Correctness in Local Information Retrieval  
**Subtitle:** A Reproducible Experimental Study Using Rust, Hugging Face and Candle  
**Author:** Joe ONeil  
**Project:** SemanticBench-RS  
**Publication date:** December 16, 2026  
**Paper version:** 1.0  
**Status:** Technical white paper — Phase 14A  
**Implementation revision:** `400dd96a938a706e64b30d5742788acdba23451f`  
**Benchmark tested revision:** `400dd96a938a706e64b30d5742788acdba23451f` (`git_worktree_dirty: false`)  
**Phase 14 starting revision:** `45be81b7ab572656371116843d3e798c8c8df472`  
**Phase 14 final documentation revision:** `7f44f29e22a5e07efaadd594618a2113e09e01fa`  
**Phase 14A starting revision:** `f96a7baa120fca62756ef5ab80dc626c6700ed95`  
**Paper file:** [05-incremental-indexing.md](05-incremental-indexing.md)

### Abstract

A local semantic index can avoid repeated embedding inference when a source
collection changes. Phase 14 implements document-level incremental indexing over
a validated schema-3 directory index: path-derived document identity, SHA-256
content fingerprints, conservative unique-content rename handling, full
processing compatibility checks, validated passage and embedding reuse, complete
BM25 reconstruction, final source revalidation and atomic publication. The
committed 15-scenario benchmark over a 20-document public fixture and a
100-document generated collection found measured speedups from 3.63× to 7.71×
for small-change workloads (7.86× for the no-change compatible load and 7.45× at
1% generated modification), falling to 1.41× at 50% modified and 0.96× at 100%
modified in the committed clean run; the Phase 14A verification rerun found the
100% ordering reversed near parity (1.08×). All scenarios reported equal retrieval results; the maximum embedding
difference was about 1.13 × 10⁻⁷ against a 10⁻⁵ tolerance. Incompatible and
corrupt fallbacks were slower than direct complete rebuilds, cache storage grew
because prior source-identity entries remain, and no adaptive rebuild policy,
eviction, watcher or filesystem snapshot isolation was implemented. The study
supports tested retrieval parity and measured reuse for these workloads; it does
not establish universal speedups, a general crossover or better search
relevance. See the paper for the full abstract, tables, negative findings and
limitations.

### Related tutorial and phase chapters

- [Chapter 11 — Heading-aware chunking](../../tutorial/11-heading-aware-chunking.md)
- [Chapter 12 — Persistent directory indexes and performance](../../tutorial/12-persistent-directory-indexes-and-performance.md)
- [Chapter 13 — Contextual passage enrichment](../../tutorial/13-contextual-passage-enrichment.md)
- [Chapter 14 — Incremental document indexing](../../tutorial/14-incremental-document-indexing.md)
- [Phase 14 implementation guide](../14-incremental-document-indexing.md)
- [Paper 03 — Index persistence and startup performance](03-index-persistence-and-performance.md)
- [Paper 04 — Contextual passage enrichment](04-contextual-passage-enrichment.md)

### Supporting benchmark and reproducibility artifacts

- [Phase 14 benchmark artifact](../../benchmarks/chapter-14-incremental-indexing.json)
- [Phase 14 benchmark harness](../../backend/examples/evaluate_incremental_indexing.rs)
- [Standalone incremental example](../../backend/examples/simple_incremental_index.rs)
- [Incremental tests](../../backend/tests/incremental.rs)
- [Public incremental dataset](../../datasets/incremental-indexing/README.md)
- [Phase 14A chart generator](charts/generate_incremental_indexing_charts.py)
- [Phase 14A research prompt](../../prompts/14a-incremental-indexing-whitepaper.md)

The complete commands are [Section 24 of the paper](05-incremental-indexing.md#24-reproducibility)
and [docs/RUN-AND-TEST.md](../RUN-AND-TEST.md). The public reproduction uses
the pinned model cache, the public dataset and temporary source/cache paths. The
private development collection acceptance was not rerun and is not a public reproduction
target. Timing values vary; structural and retrieval correctness should be
compared by the benchmark rules. The chart generator reads the committed
benchmark directly.

### Research limitations

The evidence is limited to one pinned model/tokenizer, one x86_64 CPU baseline,
15 scenarios, a 20-document authored fixture and a deterministic 100-document
generated collection. S0 and S2 use three timing samples; most other scenarios
use one. Measurements are in-process library times, not process startup; the OS
page cache was not dropped. There is no Phase 14 private acceptance, no adaptive
rebuild threshold, no passage-level reuse inside modified documents, no
watcher/eviction/reader lease, no filesystem snapshot isolation and no
production-scale certification. The correctness target is equivalence to an
independent complete rebuild, not relevance or user-task success.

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
rounding and the corrected PRIVATE-Q004 acceptance row. The preserved Phase 13A
research prompt is [prompts/13a-contextual-passage-enrichment-whitepaper.md](../../prompts/13a-contextual-passage-enrichment-whitepaper.md).

The Phase 12A paper is also retrospective documentation. It was published after
Paper 04; its number fills the Phase 12 position, and it does not change the
Phase 13A application or Paper 04. Its own verification section records the
Phase 12 evidence, the isolated reproduction, the +47-byte representation
difference, the negative public full-pipeline result and the unimplemented
scope. The preserved Phase 12A research prompt is
[prompts/12a-index-persistence-and-performance-whitepaper.md](../../prompts/12a-index-persistence-and-performance-whitepaper.md).

The Phase 14A paper is a research documentation phase. It was written after the Phase 14C documentation reconciliation and does not change the Phase 14 application, model, retrieval, persistence, incremental behavior, labels or benchmarks. It records the public 15-scenario evidence, the storage overhead, the S11 100%-modified point, the incompatible/corrupt fallbacks and the Paper 01/Paper 05 chronology. The preserved Phase 14A research prompt is [prompts/14a-incremental-indexing-whitepaper.md](../../prompts/14a-incremental-indexing-whitepaper.md).
