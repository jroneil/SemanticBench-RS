# The Computational Cost of Local Semantic Search: Index Persistence, Startup Performance and Retrieval Correctness

## A Reproducible Performance Engineering Study Using Rust, Hugging Face, Candle and Local Technical Document Collections

**Author:** Joe ONeil  
**Project:** SemanticBench-RS  
**Publication date:** December 15, 2026 (retrospective; published after Paper 04)  
**Paper version:** 1.0  
**Paper number:** 03  
**Status:** Technical white paper — Phase 12A (retrospective publication)  
**Historical tested implementation revision:** `bdc0bf20056ba3ef2c65a84a49ca1fcad6ecbf85`  
**Phase 12 implementation revision:** `bdc0bf20056ba3ef2c65a84a49ca1fcad6ecbf85`  
**Phase 12 evidence/documentation revision:** `e1a8fc6`  
**Historical Phase 12 starting revision:** `e3b546f0452452107f6122e5c40c5cd076ecfadb`  
**Phase 11A preparatory paper revision:** `f2cd69e1a4e6a0d82fd394149031cd0237d97561`  
**Repository:** [https://github.com/jroneil/SemanticBench-RS](https://github.com/jroneil/SemanticBench-RS)  
**Benchmark artifact:** [benchmarks/chapter-12-persistence.json](../../benchmarks/chapter-12-persistence.json)  
**Companion implementation guide:** [docs/12-persistent-directory-indexes-and-performance.md](../12-persistent-directory-indexes-and-performance.md)  
**Related white papers:** [Paper 02](02-document-structure-and-chunking-strategy.md), [Paper 04](04-contextual-passage-enrichment.md), [the earlier paraphrase-sensitivity paper](semantic-search-paraphrase-sensitivity.md)  
**Related tutorial chapters:** [Chapter 04](../../tutorial/04-embedding-correctness-and-parity.md), [Chapter 05](../../tutorial/05-semantic-document-search.md), [Chapter 06](../../tutorial/06-bm25-keyword-search.md), [Chapter 07](../../tutorial/07-axum-rest-api.md), [Chapter 08](../../tutorial/08-nextjs-search-interface.md), [Phase 09](../09-identifier-aware-hybrid-retrieval.md), [Phase 10](../10-configurable-document-directory.md), [Phase 11](../11-heading-aware-chunking.md), [Phase 12](../12-persistent-directory-indexes-and-performance.md), [Phase 13](../13-contextual-passage-enrichment.md)  
**Reproducibility:** [Section 20](#20-reproducibility-guide) and [docs/RUN-AND-TEST.md](../RUN-AND-TEST.md)  
**White paper register:** [docs/whitepapers/README.md](README.md)  
**Publication chronology note:** This is a retrospective Phase 12A publication. It is published after Paper 04 (Phase 13A); its number `03` reflects the Phase 12 position in the series, not publication order. Paper 04 was published first.  
**Keywords:** local information retrieval, index persistence, performance engineering, cache compatibility, source fingerprinting, embeddings, BM25, startup latency, retrieval correctness

## Abstract

A local semantic search system is more than a call to an embedding model. It must discover and read documents, normalize content, compute a source identity, segment passages, generate embeddings, build a lexical index, validate and load persisted state, start the application and execute queries. On a 1,126-document technical documentation collection, the Phase 11 heading-aware acceptance measured about 232.8 s for chunking-only against 10.6 s for fixed-token chunking, and an in-memory heading build of about 18.9 minutes against 11.4 minutes for the historical fixed baseline. This retrospective paper documents the Phase 12 profiling, optimization, persistence and correctness evidence.

Profiling confirmed that the heading chunker spent most of its time repeatedly tokenizing section prefixes and candidate windows. On the private tree the baseline heading run tokenized about 666.9 MB through 98,849 tokenizer calls and 24,533 fits checks. The Phase 12 optimizations compute section token offsets once, use a guarded offset-based fit check, bound tokenization for oversized pieces, cache the current window count and preserve the original boundary behavior. Private heading chunking fell from 246,290.03 ms to 16,148.89 ms (about 15.25×), with identical passage digests; fixed chunking was unchanged apart from run variance. Public heading profiling fell from 96.06 ms to 65.80 ms (about 1.46×), but the public full pipeline remained embedding-dominated and no public full-pipeline speedup is claimed.

Persistent indexes avoid document embedding generation, passage reconstruction and lexical index construction on a warm start. The public process-spawn-to-ready median fell from 3,818.99 ms cold to 152.79 ms warm (about 25×); the library readiness fell from 3,979.11 ms to 107.56 ms (about 37×). The sanitized private acceptance measured 896,630 ms cold and 2,280 ms warm process readiness (about 393×), with a startup total of 896,604.48 ms versus 1,203.91 ms (about 745×). The private cold build was 20.8% lower than the historical 1,132,825.14 ms heading build, which was observed while other verification work was active and is not a controlled comparison.

The public cache was 295,364 bytes for a 28,325-byte source; the private cache was 70,701,410 bytes for a 6,120,020-byte source. Embedding files were 106,008 and 29,750,808 bytes, matching the 384-dimensional raw vector size plus a 24-byte header. The cache is not compressed. The Phase 12 correctness evidence includes a byte-equivalent five-configuration public chunk snapshot, 58 Rust tests, fresh-build/cache-load tests, a cross-process demonstration, sanitized private cold/warm parity for six queries, 6/6 provenance checks, and the `PRIVATE-ID-001`/`CAL-002` identifier checks. The Phase 9 regression matched all non-timing fields; the Phase 11 regression differed only by +47 bytes in five semantic-index size estimates because of the SHA-256 source-fingerprint representation. Those differences are representation changes, not retrieval changes.

The study is retrospective, after Paper 04, and is limited by a single CPU/model environment, single-run chunking profiles, no query-latency benchmark, no incremental or partial component reuse, no filesystem watcher or cache eviction policy, no reader lease, weaker Windows pointer replacement, and a small unlabeled private acceptance. It supports a conventional engineering conclusion: measure the whole pipeline, separate one-time work from recurring work, preserve observable retrieval behavior, and treat cache compatibility as a correctness requirement. It does not establish universal speedups.

## 1. Introduction

Local semantic search is often described as "embed the documents and query the vector index." That description hides most of the work. A directory collection must be discovered, every supported file must be read and normalized, source identities must be computed, content must be segmented into passages with source provenance, each passage must be embedded through a transformer model, a semantic index must be assembled, BM25 statistics must be built, and the result must be validated and exposed to the application. Only then can a query be embedded and ranked. On CPU hardware, the document-embedding pass can take minutes or hours, while a query may take tens of milliseconds.

The repository's earlier research established why this pipeline deserves attention. [Paper 02](02-document-structure-and-chunking-strategy.md) showed that heading-aware segmentation changes retrieval quality and provenance, but that it also increases passage count and indexing work. The Phase 11 real-world acceptance produced 19,369 heading-aware passages and 16,612 fixed-token passages on the same 1,126-document tree. The heading-aware candidate was selected for quality, but its chunking stage was substantially more expensive. The question for Phase 12 was how to make a local system practical without changing what it retrieves.

This paper is the retrospective Phase 12A analysis of that work. It is published after Paper 04 (Phase 13A), which studied contextual enrichment and tail balancing. Paper 03 fills the missing third position in the white paper series; the number reflects the Phase 12 research position, not chronological publication order. Paper 04 was published first and remains unchanged; its own text accurately recorded that no Paper 03 was committed at the time it was written. This paper is the later retrospective publication that closes that gap. The project preserves the three learning paths: building through the tutorial, reproducing development through preserved prompts, and investigating through white papers and reproducible experiments.

### 1.1 The problem

Repeatedly producing embeddings for unchanged documents is computationally wasteful. A local AI application may spend most of its startup time doing work that does not change between restarts. Embedding generation is the largest repeated cost, but it is not the only one:

- document discovery and recursive traversal;
- file reading and UTF-8 normalization;
- source fingerprinting and line mapping;
- Markdown parsing and heading hierarchy construction;
- passage generation and provenance;
- semantic index construction;
- BM25 index construction;
- persistence, validation and loading;
- model initialization;
- application readiness;
- query embedding and ranking.

A persistent index can remove a large portion of the one-time work, but only if it can prove that the stored index still describes the current source and the same model, tokenizer, chunking, BM25 and format configuration. A fast cache that returns stale or differently embedded results is not an optimization; it is a correctness failure. The central question is therefore:

> How can a local information retrieval system avoid unnecessary computational work while preserving retrieval correctness, reproducibility and source provenance?

### 1.2 Relationship to the research series

The paper series is intentionally cumulative:

| Paper | Research question | Relationship to this paper |
|---|---|---|
| Earlier paraphrase-sensitivity paper (unnumbered) | Does a numerically correct Rust model produce stable retrieval? | Establishes that numerical agreement alone does not guarantee a stable answer; retrieval correctness must be checked at the result level. |
| Paper 02 | Does document chunking change retrieval usefulness? | Establishes the heading-aware segmentation quality and provenance that Phase 12 must preserve. |
| Paper 03 (this paper) | How can local retrieval avoid repeated work while preserving correctness? | Profiles the pipeline, optimizes heading chunking, persists validated indexes and documents the startup/correctness trade-offs. |
| Paper 04 | Do deterministic heading context and tail balancing improve retrieval? | Extends the same persistence architecture with schema-2 compatibility and context/tail metadata; published before this retrospective paper. |

The repository also contains two unnumbered Word overviews. Paper 03 does not retroactively renumber them. Its references distinguish historical Phase 12 evidence from the later Phase 13/13A work.

### 1.3 What Phase 12 implemented, and what it did not

Phase 12 implemented:

- a pre-optimization baseline profile and a `ChunkingProfile` instrumentation path;
- targeted heading-aware chunking optimizations that preserve passage boundaries;
- deterministic SHA-256 directory source fingerprints;
- an index compatibility identity and one complete bundle per identity;
- a schema-1 directory cache with documents, passages, metadata, BM25 and a binary embedding file;
- a temporary-build, validation, atomic-current-pointer, build-lock and last-valid-generation lifecycle;
- `auto`, `rebuild` and `cache-only` modes, `index inspect`, `index rebuild` and `index remove`;
- progress reporting and API/frontend lifecycle metadata;
- cold/warm, stale, corrupt, memory, storage, regression and private-acceptance measurements;
- focused tests and the Phase 12 guide.

It did not implement:

- incremental document-level indexing or a filesystem watcher (both were explicitly excluded by the Phase 12 constraints);
- independent semantic-only or BM25-only reuse; one complete bundle is built per identity;
- a reader lease or cross-dataset cache eviction/quota policy;
- a Windows atomic-replacement guarantee equivalent to Unix;
- a new database, vector store or hosted inference service;
- query-latency benchmarking; Phase 12 measured startup, storage and memory, not query latency;
- parent-heading enrichment or tail balancing; those became Phase 13 research.

The "separate semantic and BM25 compatibility requirements where practical" requirement is partially satisfied: the compatibility object has distinct semantic, BM25, model, chunking and format fields and the tests inspect them, but the cache does not independently reuse a semantic or BM25 component. The paper reports that limitation rather than treating it as complete.

### 1.4 Contributions and scope

This paper contributes:

- a measured bottleneck analysis of heading-aware chunking;
- a before/after explanation of the tokenization optimization and its parity evidence;
- a description of the Phase 12 persistence format, fingerprint, compatibility, publication and failure lifecycles;
- repeated public cold/warm measurements and the sanitized private acceptance;
- a separation of one-time build work from recurring startup and query work;
- storage and memory measurements, including the raw-vector versus serialized-cache distinction;
- retrieval-correctness evidence and a verified explanation of the 47-byte regression difference;
- a historical reproduction procedure in an isolated worktree;
- a candid list of unimplemented scope and validity threats.

The paper does not change the current Phase 13/13A application. The historical Phase 12 code is reproduced in a separate worktree; the current repository is used only to read the committed evidence and generate charts from it. The current application defaults, retrieval algorithms, chunking, enrichment, labels and historical artifacts are preserved.

## 2. Technical background

This section defines the terms used in the rest of the paper. It is written for a reader who has not completed the implementation tutorial.

### 2.1 Local embedding inference and tokenization

An embedding model maps text to a fixed-dimensional vector; the pinned model is `sentence-transformers/all-MiniLM-L6-v2`, revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`, with 384 dimensions. Rust runs the model through Candle on CPU. The tokenizer is the `tokenizer.json` from the same pinned model snapshot, loaded through Hugging Face Tokenizers. The model window is 256 tokens including special tokens. Tokenization is not a negligible pre-pass for long collections: it can be called repeatedly by a segmentation algorithm, and its cost scales with the bytes and the number of calls.

### 2.2 Semantic vector index

A semantic index stores one vector per passage. For a normalized query vector `q` and normalized passage vector `d`, cosine similarity is the dot product:

```
cos(q, d) = (q · d) / (||q|| ||d||) = q · d    when ||q|| = ||d|| = 1
```

The semantic score is not a probability. The index is an exact linear scan in the current implementation, not an approximate nearest-neighbor structure. The vector bytes for `P` passages of dimension `D` in 32-bit floats are `P × D × 4` plus any file header. On the 1,126-document Phase 12 acceptance, `19,369 × 384 × 4 = 29,750,784` raw vector bytes; the persisted embedding file was 29,750,808 bytes, a 24-byte header. On the 10-document public collection, 69 passages produced 105,984 raw bytes and a 106,008-byte file.

### 2.3 BM25 index

BM25 is a lexical ranking function. The Phase 12 implementation uses `k1 = 1.2` and `b = 0.75`, a Unicode alphanumeric lowercase tokenizer that preserves ASCII internal hyphens, no stopword removal and no stemming. The lexical index stores passages, token frequencies, document frequencies, total length and average length. Its persisted form is JSON. The hybrid method combines semantic and BM25 ranks with reciprocal-rank fusion using `k = 60`; exact identifier handling is a hard constraint over document IDs, titles and original passage text.

### 2.4 Serialization and persistence

Serialization turns in-memory structures into bytes or text that can be validated and reloaded. Phase 12 persists:

- documents and source text as JSON;
- passages and metadata as JSON;
- BM25 statistics as JSON;
- embeddings as a versioned little-endian binary file;
- a manifest and a current pointer as JSON.

The embedding file is intentionally binary: embeddings are large, regular numeric arrays, and JSON would add substantial text overhead. The other files are JSON because they are small relative to the embeddings, human-inspectable and easy to validate with the existing Serde model. The cache is not compressed. A local cache can trade disk space for avoided computation; it is not a database, not an interchange format and not a source backup.

### 2.5 Source fingerprinting

A source fingerprint is a deterministic digest of the included source collection. It is not a file modification timestamp and not a cache key for the storage path. The Phase 12 fingerprint includes the dataset identity, inclusion rules, normalization version, document count, total source bytes, sorted relative paths, document IDs and SHA-256 content digests of each included document. It excludes the absolute root path, the cache path and unsupported or excluded files. The result is prefixed `sha256:`. The source fingerprint answers "is this the same included content and identity?" It does not answer "is this index compatible with the current model and chunking?"

### 2.6 Cache compatibility and invalidation

The compatibility identity combines the source fingerprint with the document source mode, model identity and revision, tokenizer identity, embedding dimensions, pooling and normalization, chunking strategy/limit/overlap and algorithm version, BM25 tokenizer/parameters/format and index schema/semantic format versions. The index ID is the SHA-256 of the serialized compatibility object. Runtime settings such as port, concurrency and cache path are excluded because they do not change the stored semantic or lexical content.

Invalidation is not deletion. A changed source creates a new fingerprint and index ID; the old generation can remain available for inspection. `auto` builds a new generation; `cache-only` refuses; `rebuild` deliberately ignores a compatible generation. Compatibility is a correctness requirement, not a convenience key. A cache that loses a field can silently return stale results.

### 2.7 Atomic publication, generations and integrity

A generation is an immutable directory containing one complete index bundle. A small `current.json` pointer names the active generation. A build occurs in a temporary `.build-*` directory under a lock; after validation, the generation is renamed and the pointer is replaced. If a build fails before pointer publication, the previous pointer and generation remain valid. A manifest with a matching filename is not sufficient: the loader checks schema, identity, source, counts, file sizes, checksums, references, embedding norms and BM25 structure.

### 2.8 Cold build, warm startup and filesystem caching

A **cold build** in Phase 12 means no compatible application cache exists, so the application constructs one. It does **not** mean the operating-system filesystem cache has been dropped. A **warm startup** loads a validated cache after earlier reads of the same files. The operating-system page cache may already contain the files. Therefore a warm process-start measurement includes both application-level cache validation and filesystem-cache effects. The Phase 12 artifact explicitly did not drop the OS page cache. The phrase "cold" in this paper always means application-cache cold unless a filesystem-cache condition is explicitly stated.

### 2.9 One-time work versus recurring work

A useful mental model is a division between:

- **one-time per source/configuration:** document discovery, reading, normalization, source fingerprinting, passage generation, document embeddings, semantic assembly, BM25 construction and initial persistence;
- **recurring per startup:** source discovery/validation, source fingerprinting, compatibility lookup, manifest/integrity validation, cache load, model initialization and any hybrid construction;
- **recurring per query:** query embedding, semantic scan, BM25 search, hybrid fusion, identifier filtering and result presentation.

Persistence removes the one-time document-embedding and index-construction work from the recurring startup path. It does not remove source validation, model loading or query inference. That distinction explains why persistence can dramatically reduce startup time without necessarily improving individual query latency.

## 3. Research questions

| # | Research question | Answer supported by Phase 12 evidence | Status |
|---|---|---|---|
| 1 | Which operations dominate local index construction? | Document embedding dominates the full pipeline: 3,780.97 ms of 3,979.11 ms public cold readiness (95.0%). Heading chunking was dominated by tokenizer work before the optimization. | Answered for the measured workloads |
| 2 | Why was heading-aware chunking substantially slower than fixed-token chunking? | Repeated tokenization of section prefixes and candidate windows: 666.9 MB tokenized through 98,849 calls and 24,533 fits checks on the private tree, versus 18.4 MB and 34,376 calls for fixed. | Answered from profiling counters |
| 3 | Can chunking performance be improved without changing passage content? | Yes: private heading wall time fell 15.25× and public heading wall time 1.46×, with byte-equivalent public snapshots and matching private digests. | Answered; public full pipeline not improved |
| 4 | How much startup work can persistent indexes eliminate? | Public process readiness 3,818.99 → 152.79 ms (about 25×); private 896,630 → 2,280 ms (about 393×). Embedding and construction time are removed. | Answered for the measured workloads |
| 5 | What computational work remains necessary during warm startup? | Source load/fingerprinting, compatibility, cache validation/load, model initialization and hybrid construction. Public warm model load was 101.68 ms of 107.56 ms library readiness. | Answered |
| 6 | How can persisted indexes detect changed source documents? | Content-based SHA-256 source fingerprint with deterministic ordering and inclusion/normalization identity; tests cover modified, added, deleted, renamed and excluded files. | Answered |
| 7 | How can model and configuration compatibility be enforced? | One SHA-256 index ID over source, model, tokenizer, dimensions, pooling/normalization, chunking, BM25 and format identities; runtime settings are excluded. | Answered; partial channel separation |
| 8 | What storage and memory costs accompany persistence? | Public cache 295,364 bytes (10.4× source); private 70,701,410 bytes (11.6× source); embedding file 106,008/29,750,808 bytes. See section 14. | Answered for measured conditions |
| 9 | Can performance optimizations preserve retrieval correctness? | Public snapshot exact; fresh/loaded and cross-process parity; private PRIVATE-Q001–PRIVATE-Q006 cold/warm signatures; Phase 9 exact and Phase 11 retrieval equal with a +47-byte representation difference. | Answered; not a proof for arbitrary inputs |

Unresolved questions include query latency (not measured in Phase 12), incremental or partial reuse, behavior on other tokenizers and platforms, reader-leasing under concurrent publication, and whether the private acceptance generalizes beyond six unlabeled queries. The paper treats those as limitations, not implied successes.

## 4. Historical Phase 11 performance observations

### 4.1 The collection and passage counts

The Phase 11 real-world acceptance used a read-only private development collection documentation tree with 1,126 documents, 6,120,020 source bytes and 19,369 heading-aware passages at heading 128/0. The historical fixed-token baseline at the same content produced 16,612 passages. The Phase 12 acceptance verified a clean tree and the same counts. The Phase 12 artifact records 414 unsupported file entries skipped.

These values are not in `benchmarks/chapter-11-chunking.json` as a machine-readable acceptance record. They are documented in [the Phase 11 guide](../11-heading-aware-chunking.md) and [Paper 02](02-document-structure-and-chunking-strategy.md); the Phase 12 artifact re-measures the source identity and passage counts and stores the historical values in the supporting chart data. The paper cites those committed records rather than inventing a separate artifact. This is a provenance limitation of the original Phase 11 acceptance, not a change to the evidence.

### 4.2 Historical chunking-only and full-build measurements

| Measurement | Fixed 128/0 | Heading 128/0 | Ratio |
|---|---:|---:|---:|
| Phase 11 chunking-only | 10,563.3 ms | 232,810.4 ms | 22.04× |
| Phase 11 in-memory index build | 682,763.78 ms (about 11.4 min) | 1,132,825.14 ms (about 18.9 min) | 1.66× |
| Phase 12 baseline profile, same private tree | 11,563.32 ms | 246,290.03 ms | 21.30× |
| Phase 12 optimized profile, same private tree | 11,052.97 ms | 16,148.89 ms | 1.46× |

The chunking-only measurements isolate document preparation before embedding. The full in-memory index builds include embedding and are therefore the right context for total startup, but they are not a pure measurement of the chunker.

The historical heading full-tree build was a single selected-candidate acceptance run executed while other local verification work was active. The historical fixed build was the earlier Phase 10 baseline. The two full builds are useful observations, but they are not a controlled performance comparison. The Phase 12 baseline profile at `e3b546f` re-measured the same source tree under Phase 12 conditions; its heading chunking-only time was 246.29 s, compared with the historical 232.81 s. That difference is consistent with separate-run variance and different machine load; the paper does not treat the historical 232.8 s and the Phase 12 baseline 246.3 s as the same measurement.

The approximately 22-fold chunking-only difference between fixed and heading was large enough to justify a focused profiling investigation. It was not explained by passage count alone (16,612 versus 19,369, a 16.6% increase); the heading implementation was doing substantially more tokenizer work per passage and per section. The next sections document that investigation.

## 5. Profiling methodology

### 5.1 Environment, model and data

The Phase 12 benchmark recorded:

- **CPU:** Intel Xeon W-2135 at 3.70 GHz, 12 logical CPUs, 129,221,996 KiB total memory.
- **OS:** Linux x86_64; the Phase 12 guide records Linux 7.0.0-48.
- **Toolchain:** rustc 1.100.0 (2026-11-09), Cargo 1.100.0 (2026-11-05).
- **Inference:** Candle 0.11.1, CPU float32, normalized mean-pooled `all-MiniLM-L6-v2`, revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`, 384 dimensions.
- **Tokenizer:** the `tokenizer.json` from the same pinned model snapshot; Tokenizers 0.22.2 direct dependency.
- **Public dataset:** `larkspur-works-docs-v1`, 10 Markdown documents, 28,325 bytes, 57 fixed-128/0 passages, 69 heading-128/0 passages, 29 labeled queries.
- **Private acceptance:** `private-docs`, 1,126 documents, 6,120,020 bytes, 19,369 heading passages, 414 unsupported entries.
- **Mode:** CPU-only, offline model and dependency cache; no external inference service.

The public Phase 12 measurements use the pinned model and the public dataset. The private acceptance is a single read-only external tree and is reported separately. No private source text, filenames or paths are included in the artifact or paper.

![Local information retrieval processing pipeline](charts/fig-03-1-local-ir-pipeline.svg)

Fig. 03-1 separates the one-time build, recurring startup and recurring query paths. It is a conceptual diagram of the measured pipeline, not an extra timing source.

### 5.2 Instrumentation and timing boundaries

The Phase 12 implementation added diagnostic instrumentation without changing the production path:

- `ChunkingProfile` records parse, line-start, span-generation, pack, overlap, assembly, total wall time, tokenizer calls, tokenized bytes, fits checks, fits bytes, sections, pieces and heading-path clones; the production path disables it.
- `profile_chunking` measures a public or supplied directory collection and reports source load, chunking stages, embedding time, BM25, hybrid, assembly, passage counts and process peak memory.
- `evaluate_persistence` spawns fresh server processes, measures process-spawn-to-ready, repeats cold and warm samples, and records a separate library detailed breakdown.
- `persistence_demo` runs a child-process cache round trip and compares fresh and loaded results.
- The private acceptance records source, model, index, cache-load, lifecycle and process totals plus memory and storage.

The timing boundaries are distinct and should not be conflated:

| Boundary | What it includes | What it excludes |
|---|---|---|
| Process spawn-to-ready | Child process launch, source load, model load, index initialization and readiness poll | External workload, filesystem-cache temperature (not controlled) |
| Library readiness | Source load + index initialization inside the harness process | Child process launch |
| Source load | discovery, read, normalize, content hash, final fingerprint | Model load and indexing |
| Index initialization | model load + chunk/embed/index construction or cache load/validation | Source discovery and fingerprint |
| Chunking wall time | `profile_chunking` wall for the chunking stage | Embedding, model load, BM25, hybrid, persistence |
| Query time | not measured in Phase 12 | Query embedding, ranking and hybrid |

The public warm process 152.79 ms and public library 107.56 ms are separate measurements. The cold process median 3,818.99 ms and the cold library readiness 3,979.11 ms are also separate runs; the library run is not a subset of the process sample. The paper reports both rather than subtracting across runs.

### 5.3 Repetition, background and memory

The public cold/warm benchmark records **3 cold** and **5 warm** process starts. The public chunking profiles are single representative runs; the baseline/optimized private profiles are single runs; the private acceptance is a single cold/warm session; the Phase 9 and Phase 11 regressions are single runs. The only repeated performance samples are the public process-readiness ones. The paper labels single-run values as observations, not statistical estimates.

The public benchmark was not intentionally run alongside another benchmark. The private acceptance was a separate session; its cold build and warm load ran on the same machine. The historical Phase 11 full-tree build was explicitly run while other verification work was active, so it is not a controlled comparison. Background workload is therefore a limitation of the historical and private observations and a controlled variable only in the public repeated runs.

Memory was measured from `/proc/<pid>/status` (`VmHWM` and `VmRSS`) for the backend process, with a separate reading after representative queries where recorded. The private acceptance reports cold and warm peak and resident values; public process memory is reported as two-sample ranges. The measurement does not isolate the Next.js process, the browser, the OS page cache or the embedding model's temporary allocations. The public “search memory” sample is a separate process started after unrelated heavy work; its 3,305 ms process-start value is explicitly not comparable to the repeated warm runs. Its internal startup total (117.00 ms) and resident-memory change are usable as separate observations.

### 5.4 Stages measured and measurements unavailable

The public library breakdown measures source load, model load, passage generation, embedding generation, semantic assembly, BM25 construction, hybrid construction, persistence, cache lookup and cache load (decode, file integrity, manifest, pointer) and a readiness total. The chunking profile separately measures parse, line starts, span generation, pack, tokenization, overlap and assembly. The private acceptance measures source, model, index initialization, cache load, lifecycle and process totals, and memory/storage.

The following were not separately measured in Phase 12:

- heading detection as a distinct timing (it is inside parse/chunking);
- per-document or per-passage scheduling and allocation timing;
- per-query semantic, BM25 and hybrid latency (query latency was not a Phase 12 metric);
- filesystem-cache temperature or a cold-page-cache experiment (the harness did not drop the OS page cache);
- a separate per-channel semantic/BM25 bundle reuse cost (one complete bundle is loaded);
- a private per-stage breakdown equivalent to the public library breakdown (the private acceptance reports source/model/index totals and a separate cache probe);
- variance for the single-run chunking and private measurements.

The paper does not fill these gaps with estimates.

## 6. Identified performance bottlenecks

### 6.1 The measured finding

The Phase 12 baseline heading profile on the private tree tokenized **666,894,938 bytes** through **98,849 tokenizer calls**, performed **24,533 fits checks** and processed about **219.7 MB of fit-check bytes**. The fixed 128/0 reference tokenized about **18,371,838 bytes** through **34,376 calls** and did **0 fits checks**. The baseline heading wall time was about **246.3 seconds** against **11.56 seconds** for fixed 128/0, a ratio of **21.3×**. The public baseline showed the same pattern at small scale: 163,336 tokenized bytes and 369 calls for heading versus 84,975 bytes and 124 calls for fixed, with 115 fits checks for heading and 0 for fixed.

The dominant cost was therefore not document discovery, line mapping, Markdown parsing or final chunk assembly. It was repeated tokenization in the section window-fitting and oversized-piece logic:

- the `fits` helper encoded a candidate both without special tokens and with special tokens, doubling tokenizer work;
- window fitting repeatedly tokenized the same section prefixes for successive candidate endpoints;
- the current window's token count was retokenized at the end of a fit;
- oversized pieces were tokenized from their start to find a split, even though only a bounded prefix was needed to decide the first cut.

The largest document contributed disproportionately because long sections repeatedly copied and tokenized the same prefix while checking candidate windows. The profile counters are the evidence: tokenized bytes, tokenizer calls, fits checks and fits bytes move in the same direction as the wall-time difference. The fixed path has no window-fitting and no fits checks, and its tokenization volume was much smaller.

### 6.2 What the evidence does not identify

The profile did not support several plausible but unmeasured explanations as the dominant cause:

- **Markdown parsing and heading construction:** parse time was a fraction of a millisecond; line-start time was tiny.
- **Line-range calculation:** line starts were precomputed; the assembly stage was small on the public profile and about 5 ms on the private baseline.
- **Section metadata construction:** heading-path clones were counted (one per chunk), but the profile did not measure allocation volume; the chunk assembly stage was small relative to pack/tokenization.
- **Source traversal and normalization:** source loading was about 127 ms on the private baseline with the old FNV fingerprint and about 163.6 ms in the later acceptance with SHA-256; this is small relative to a 246 s heading chunking run and a 896 s cold build. It is not the primary bottleneck.
- **Algorithmic complexity alone:** the profile identifies repeated work, not a formal asymptotic proof. The optimization reduces calls and bytes with a guarded fast path and a bounded fallback; it does not claim a universal complexity improvement for every tokenizer.

String copying and allocation were not separately instrumented. The tokenized-byte count is a proxy for work, not a direct allocation measurement. The paper reports confirmed tokenizer/call/fits causes and labels the rest as hypotheses or non-dominant observations.

### 6.3 Why profiling preceded optimization

The original Phase 12 prompt asked for profiling or targeted instrumentation rather than speculation. The implementation first measured the baseline and profile counters, then changed the highest-cost operations. Without the baseline, a plausible but wrong optimization—for example, parallelizing document preparation—could hide an inefficient sequential tokenizer loop and consume CPU without fixing the inefficiency. The measured counters directed the work to the repeated tokenization path and supplied a before/after target that could be checked against exact chunk output.

## 7. Heading-aware chunking optimization

### 7.1 Before and after

The original heading chunker used a repeated-window `fits` helper. Each candidate call could encode the window twice (without and with special tokens), and `pack_section` retokenized the current window to count final tokens. Oversized-section splitting tokenized from the start of the remaining piece until it found a split. The optimized path:

- computes token offsets once per section with `section_offsets_if_any`;
- uses `fast_window_fit` when both candidate boundaries align with section token offsets and safe whitespace boundaries;
- falls back to exact tokenization otherwise;
- uses `bounded_token_offsets` to tokenize only a bounded prefix (with a whitespace cut) when a fit cannot be decided from offsets;
- caches the current window's token count;
- records diagnostics in `ChunkingProfile` only when profiling is enabled.

A shortened excerpt of the guarded fast path from the Phase 12 commit is:

```rust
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
    Some(WindowFit { tokens, fits: tokens <= budget })
}
```

The fast path is deliberately guarded. It is used only when the window boundaries are adjacent to whitespace or a document edge and align with token offsets in the section. If the guard does not hold, the code falls back to exact per-window tokenization, preserving the Phase 11 behavior. This is not a claim that every tokenizer is word-local; the pinned tokenizer's behavior is verified by tests and the fallback.

The optimized path also sets `CHUNKING_ALGORITHM_VERSION = "phase11-heading-aware-v1"` in the compatibility identity. Any later change to boundaries, text or provenance must bump that version; a performance optimization must not silently reuse a differently chunked index.

### 7.2 Measured improvement

| Measurement | Baseline | Optimized | Improvement |
|---|---:|---:|---:|
| Private heading wall time | 246,290.03 ms | 16,148.89 ms | 15.25× |
| Private heading tokenized bytes | 666,894,938 | 33,611,647 | 19.84× less |
| Private heading tokenizer calls | 98,849 | 52,771 | 1.87× fewer |
| Private heading fits checks | 24,533 | 0 | eliminated |
| Private fixed wall time | 11,563.32 ms | 11,052.97 ms | run variance; fixed path unchanged |
| Public heading wall time | 96.06 ms | 65.80 ms | 1.46× |
| Public heading tokenized bytes | 163,336 | 46,550 | 3.51× less |
| Public heading tokenizer calls | 369 | 75 | 4.92× fewer |
| Public fixed wall time | 57.74 ms | 58.38 ms | run variance; fixed path unchanged |

The private optimized heading chunker becomes closer to the fixed reference (1.46× versus 21.3× in the private baseline), and the public heading/fixed ratio also falls (1.66× to 1.13×); the heading path still produces more passages and more chunking work than fixed. The private fixed path is intentionally unchanged; its small before/after difference is run variance, and the fixed digest was rechecked.

![Heading-aware chunking: historical, baseline and optimized](charts/fig-03-2-chunking-optimization.svg)

The public full pipeline did **not** show a reliable speedup. The profile's full-pipeline baseline was 3,747.41 ms and the final optimized estimate was 3,818.91 ms; the difference is within embedding-dominated run variation. The 95% embedding share (section 13) explains why a 30 ms chunking improvement is not observable as a full-pipeline speedup on a 10-document collection. The value of the optimization is clearest in chunking-only work and in the large private tree.

### 7.3 Correctness evidence

The optimized public output matches the Phase 11 snapshot byte-for-byte for all five published configurations:

| Configuration | Passages |
|---|---:|
| fixed 128/0 | 57 |
| fixed 128/16 | 71 |
| heading 128/0 | 69 |
| heading 128/16 | 73 |
| heading 254/32 | 48 |

The snapshot test compares document IDs, passage IDs, text, order, section headings, heading paths, token counts, line ranges and chunking strategy. The optimized private heading-128/0 output has the same aggregate digest as the baseline (`eb39356f82980b792f647498a010c7c0c45a4e819b621ff50fd7e0d5a647cba0`, 19,369 passages); the fixed output retains its baseline digest (`ec68028896e315e1743d6f1f9a2b50089d9c75f93f0eeaaf2c33b5b66071b36d`, 16,612 passages). The fixed path intentionally retains its original behavior.

The only later non-timing regression difference is the +47-byte serialized source-fingerprint representation (section 16), which is not a chunk-boundary change. The optimization did not change passage boundaries, text, ordering, identifiers, heading hierarchy, line ranges, token counts or strategy metadata.

### 7.4 Remaining limitations

The fast path assumes the pinned tokenizer's whitespace/token boundary behavior; other tokenizers were not tested. The optimization is sequential; it does not add parallelism and does not address every possible allocation. The public full pipeline remains embedding-dominated, so this is not a throughput guarantee for all collections. The Phase 12 profile used single representative runs for baseline/optimized chunking; repeated chunking timings would strengthen the estimate. The optimization also increases code complexity, which is justified only by the measured 15.25× private improvement and the guarded fallback.

## 8. Persistent index architecture

### 8.1 Persisted files and schema

The Phase 12 directory cache uses schema version **1** and semantic format version **1**. Each generation contains:

| File | Content | Serialization |
|---|---|---|
| `documents.json` | Document catalog and full source text | JSON |
| `passages.json` | Passages, text and provenance | JSON |
| `bm25.json` | BM25 postings, lengths, document frequencies and parameters | JSON |
| `embeddings.bin` | 384-dimensional normalized vectors in passage order | versioned little-endian binary |
| `manifest.json` | Schema, compatibility identity, counts, build timestamp and file records/checksums | JSON |
| `current.json` | Pointer to the active generation | JSON |

The embeddings file starts with the 24-byte header `SBRDEMB1` magic plus format version, dimensions and count; each vector is 384 `f32` values. The public file was 106,008 bytes for 69 passages (105,984 raw vector bytes plus 24 header); the private file was 29,750,808 bytes for 19,369 passages (29,750,784 raw plus 24). The cache is not compressed. JSON for documents, passages and BM25 is a trade-off: it is larger and slower than a compact binary format, but it is inspectable, uses the existing Serde structures and makes integrity/reference validation straightforward. The embedding file is binary because vector size dominates and JSON would add substantial overhead.

The cache is a versioned, checksummed local cache owned by the application. It is not a general database, not an interchange format and not a backup of the source. It contains source text and embeddings, so filesystem permissions matter. The Phase 12 implementation does not encrypt the cache or enforce a quota.

### 8.2 Build, load and compatibility flow

![Persistent index lifecycle and failure paths](charts/fig-03-3-index-lifecycle.svg)

The live source is read and fingerprinted on every startup. The fingerprint and the model, tokenizer, chunking, BM25 and format identities form the compatibility object; its SHA-256 is the index ID. The cache probe compares the expected identity with the available generations:

- a compatible, valid generation is loaded;
- a missing, stale, incompatible or invalid generation leads to a build under `auto` or `rebuild`;
- `cache-only` reports an explicit failure and does not build.

The model is still required at startup and for semantic query inference even when document embeddings are loaded from disk. The persisted index stores document vectors; it does not store a query encoder. A query must be embedded with the same model and tokenizer, then ranked against the loaded vectors. Similarly, BM25 query tokenization and hybrid ranking remain runtime work.

Phase 12 exposes `index_lifecycle` through `/api/info` and the frontend **About this lab** panel: initialization mode (`built`/`loaded`), compatibility status, validation, index ID, build timestamp, initialization duration and disk footprint. `index inspect` reports identity, source fingerprint, model, chunking, counts, creation timestamp, format version, footprint and current generation. The progress stream reports discovery, fingerprinting, passage generation, model loading, embeddings, index construction, persistence, cache loading and readiness; it does not invent an ETA when reliable information is unavailable.

### 8.3 Distinguishing Phase 12 schema 1 from Phase 13 schema 2

Phase 12 is the historical schema-1 state. Phase 13 later added deterministic heading context and tail balancing and bumped the directory schema and semantic format to **2**. Phase 13's compatibility object adds tail-balancing settings, semantic/BM25 context policies and budgets, and `phase13-tail-balancing-context-v1`; the persisted passages/metadata include enrichment inputs and diagnostics. Phase 13 baseline A still stores no context or tail transforms, but its schema-2 identity and serialized metadata are larger: public Phase 12 cache 295,364 bytes versus Phase 13 baseline A 295,711 bytes (+347), and private Phase 12 70,701,410 bytes versus Phase 13 baseline A 70,701,757 bytes (+347). The public Phase 12 index ID was `6af5e8bf...`; the Phase 13 baseline A is `c99b4428...`. Private acceptance identities are redacted; aggregate parity checks are retained.

Paper 04 reports the later Phase 13 storage/token trade-offs. This paper does not attribute schema-2 fields or contextual-enrichment costs to Phase 12. The Phase 12 architecture is the persisted-index foundation that Phase 13 extends.

## 9. Source fingerprinting

### 9.1 The implementation

The Phase 12 source fingerprint is a SHA-256 digest over a domain separator, dataset identity, inclusion normalization, hidden/symlink flags, sorted supported extensions, sorted exclusion patterns, document count, total source bytes and, for each document sorted by normalized relative path, the relative path, document ID, SHA-256 content digest and text byte length:

```rust
pub fn source_fingerprint(corpus: &Corpus, inclusion: &SourceInclusion) -> String {
    let mut hasher = Sha256::new();
    feed_string(&mut hasher, b"semanticbench-directory-source-fingerprint-v1");
    feed_string(&mut hasher, corpus.dataset_id.as_bytes());
    feed_string(&mut hasher, inclusion.normalization.as_bytes());
    hasher.update([u8::from(inclusion.hidden_paths_included)]);
    hasher.update([u8::from(inclusion.follow_symlinks)]);
    feed_list(&mut hasher, &inclusion.supported_extensions);
    feed_list(&mut hasher, &inclusion.exclusion_patterns);
    hasher.update((corpus.documents.len() as u64).to_le_bytes());
    // source_bytes and sorted per-document path/id/content hash/length follow
    format!("sha256:{:x}", hasher.finalize())
}
```

The root path is not included, so copying the same collection to another path produces the same fingerprint. The dataset name, inclusion rules and normalization version are included because they affect what content is indexed. The fingerprint does not include the model, chunking or BM25 settings; those belong to the compatibility identity.

### 9.2 Added, deleted, renamed, modified and excluded files

The fingerprint changes when an included document is added, deleted, renamed (its relative path/document ID changes), modified (its content SHA-256 changes), or when inclusion/normalization rules change. It does not change for an unsupported file, an excluded file, a hidden file that is not included, or an empty skipped file. The tests cover traversal-order independence, root-path independence and these cases. The Phase 12 guide's fingerprint tests are deterministic temporary-source tests; they do not require the private tree.

Modification timestamps are not used. A timestamp can be preserved by a copy, a restore or a tool that changes content; it can also change without content changing. Content hashing answers the relevant identity question and costs `O(total included source bytes)`. The Phase 12 implementation computes a per-document content hash and then a final fingerprint over the ordered collection; it is not an incremental Merkle tree and does not reuse per-document digests across generations.

### 9.3 Cost

The public cold source load was 2.89 ms for 28,325 bytes, with 0.475 ms in the final fingerprint pass. The private optimized chunking profile's source load was 146.99 ms for 6,120,020 bytes, with 23.39 ms in the final SHA-256 pass; the Phase 12 private acceptance source probe recorded 163.60 ms total and 23.32 ms final fingerprint. The baseline private profile with the old FNV fingerprint recorded 127.09 ms total and 5.83 ms final fingerprint. The SHA-256 change adds representation and hashing cost; the source load remains small relative to embedding and full-build work, but it is not free for multi-gigabyte collections.

### 9.4 Fingerprint versus incremental indexing

A source fingerprint proves that the current collection differs from the cached one; it does not update the index. Phase 12 had no incremental document-level indexing: any included source change creates a new source fingerprint, a new compatibility ID and a complete new generation. The old generation can remain available for inspection, but its passages and embeddings are not reused. The implementation also does not use a per-document Merkle tree or content-addressed embedding store. This is a major limitation for very large collections and the main Phase 12 follow-up question.

The source fingerprint is an identity check, not an authenticity or revision-approval check. It can detect that content changed; it cannot prove that the content is approved, current or authorized. A production quality system would combine it with document-control metadata.

## 10. Index compatibility and invalidation

### 10.1 The compatibility identity

Phase 12's `IndexCompatibility` is the complete identity of a stored bundle:

| Component | Fields included | Why |
|---|---|---|
| Schema/format | directory schema version, semantic format version | The loader must know how to decode the generation. |
| Source | mode, dataset ID, source fingerprint, document count, source bytes, inclusion rules and normalization | A changed included source must invalidate the cache. |
| Model | model ID, pinned revision, tokenizer identity, dimensions, pooling, normalization, maximum sequence tokens | Vectors from a different model or preprocessing are not interchangeable. |
| Chunking | strategy, maximum tokens, overlap, chunking algorithm version | A changed boundary ruleset produces different passages. |
| BM25 | format version, tokenizer identity, parameters | Lexical scores depend on tokenization and parameters. |
| Excluded | port, listen address, concurrency, request limits, cache path, startup mode | These do not change stored retrieval content. |

The index ID is `SHA-256(serde_json::to_vec(compatibility))`, prefixed with the hex digest. The JSON field order and serialization are stable for the schema. The source fingerprint is nested inside the compatibility identity, so a source change changes both the fingerprint and the index ID. The compatibility object does not contain the absolute root path, the cache path or the build timestamp. The build timestamp belongs to the manifest lifecycle metadata, not to the identity.

### 10.2 Invalidation decisions

The cache probe has explicit states rather than a boolean “fresh” flag:

| Situation | Probe result | `auto` | `cache-only` | `rebuild` |
|---|---|---|---|---|
| Expected source and configuration, valid files | compatible | load | load | rebuild |
| Source fingerprint or byte count changed | stale | build | refuse; report stale | build |
| Model/tokenizer/dimension/pooling/chunking/BM25/format identity differs | incompatible | build | refuse; report incompatibility | build |
| Compatible identity but checksums/references/vector norms fail | invalid-cache | rebuild after validation | refuse; report invalid cache | rebuild |
| No entry at the expected cache path | missing | build | refuse | build |
| Explicit rebuild mode with an otherwise compatible entry | forced-rebuild decision path | not used | not used | build |

The public acceptance exercises stale and corrupt cases. A copied public document was modified, producing source bytes 28,383 versus 28,325 and a new expected index ID `34cfbdd4...`; the old `6af5e8bf...` generation was reported as stale with “source fingerprint, source byte count.” Under `auto`, the stale source was rebuilt in a new generation (295,728-byte footprint) and the process became ready in 3,714.67 ms. Under `cache-only`, the process refused without building in 26.01 ms. The corrupt scenario truncated the embedding file; the loader reported an unexpected `embeddings.bin` size. `auto` rebuilt and produced the same `6af5e8bf...` index ID in 3,917.75 ms; `cache-only` refused in 26.04 ms. In both cases the old malformed data was not served, and the refusal path did not silently fall back to a build.

The stale and corrupt scenario timings are separate public scenarios, not repeated samples. They are evidence that the lifecycle behaves as designed, not a timing benchmark.

### 10.3 Separate semantic and BM25 compatibility

The compatibility object has distinct semantic and BM25 sub-objects and the tests check model, tokenizer, dimensions, pooling, normalization, format and BM25 parameters independently. However, Phase 12 stores and loads **one complete bundle per identity**. It does not reuse a semantic-only component after a BM25 change, or a BM25-only component after a model change, and it does not have independent cache entries for the two channels. The original Phase 12 prompt's “separate semantic and BM25 compatibility requirements where practical” was therefore implemented as distinct identity fields and tests, not as independent partial reuse. The paper records this as a limitation; a partial-reuse design would need separate component manifests, component index IDs, cross-component reference validation and a more complex publication model.

### 10.4 Invalidation is not deletion

A source change does not overwrite the old generation. It builds a new identity and atomically replaces the current pointer. The old generation can briefly remain on disk for concurrent readers and inspection, then is removed after publication. The cache-only path can report that an incompatible generation exists without deleting it. The `index inspect` and `index remove` commands are operational tools, not automatic eviction. There is no age-based eviction, size quota or cross-dataset cache manager in Phase 12.

## 11. Index integrity and safe publication

### 11.1 Build lock, temporary generation and validation

The build sequence is:

1. Acquire `.build.lock` under the cache root, with stale-lock handling.
2. Create a temporary generation directory `.build-<nonce>-<pid>`.
3. Load/normalize the source and compute its fingerprint.
4. Build passages, embeddings, semantic state, BM25 and the manifest.
5. Validate the manifest, file sizes, checksums, document/passage references, embedding counts/dimensions/norms and BM25 structure.
6. Rename the temporary directory to a final `gen-...` generation.
7. Replace `current.json` with the new generation name.
8. Remove older generations, retaining the new current generation.
9. Release the lock.

A failed step before pointer replacement leaves the previous `current.json` and its complete generation intact. A failed pointer replacement likewise leaves the previous pointer. A process that is interrupted before the pointer update leaves a temporary or unpublished generation that must not be served. A later build can clean it; the loader only trusts the current pointer and a validated generation.

The validation is intentionally stricter than “the manifest says the filename exists.” The manifest includes a digest of `current.json` and file records; the loader checks file sizes and checksums, document/passage references, embedding count/dimension/finite/L2-normalization within `1e-5`, and BM25 consistency. The loader rejects truncated files, trailing bytes, wrong counts/dimensions, non-finite values, non-normalized vectors and broken references. A stale or corrupt file is therefore an invalid cache, not a silent partial load.

### 11.2 Failure and concurrency behavior

The Phase 12 persistence tests include explicit rebuild and failed-replacement scenarios that verify the last valid generation is preserved. The public harness verifies the stale and corrupt scenarios from section 10.2. Builders are locked to prevent two writers from fighting over the same cache; readers are **not** leased. The guide describes the consequence: the current pointer is the only mutable file that changes, and a process sees either the old complete pointer target or the new complete pointer target, never a mix of both files. A reader that has already opened a generation is unaffected by its later removal because it loaded the data into memory. A reader that opens an old pointer after the old generation is removed can fail validation and retry under `auto`; `cache-only` reports failure.

The Phase 12 implementation did not implement a reader lease. A future design could retain a generation until readers release it, or use reference-counted leases. On Windows, atomic pointer replacement is weaker than Unix: a failure can leave no pointer, causing the next `auto` startup to rebuild. This is documented as a platform limitation, not tested in the Phase 12 CPU/Linux environment.

### 11.3 Operational boundaries

- **Permissions:** the cache contains source text and embeddings. It is a local file that should be protected like the source. Phase 12 does not encrypt it.
- **Eviction:** there is no quota, age policy or cross-dataset garbage collection. Large collections can accumulate large generations.
- **Migration:** a schema/format change produces a new identity. The implementation does not migrate an old format in place.
- **Reader support:** running servers load once and are unaffected by a later index replacement. A new request to an old process uses its in-memory index; only a restart sees a new current pointer.
- **Failure transparency:** the API reports compatibility, validation, index ID, initialization mode and footprint. It reports the cache path? No: the path is not exposed. The path is an operational configuration, not public metadata.
- **Cache-only semantics:** `cache-only` is a refusal mode, not a “best effort” mode. It must not silently call the document embedder or construct a new index when the expected cache is unavailable.

## 12. Cold-build versus warm-start experiments

### 12.1 Public measurements

The public repeated benchmark used 3 cold and 5 warm server starts. The cold application cache was absent at the first start; the warm starts reused the persisted generation built immediately earlier. The process-level results were:

| Sample | Cold | Warm |
|---|---:|---:|
| Count | 3 | 5 |
| Median | 3,818.99 ms | 152.79 ms |
| Minimum | 3,785.08 ms | 127.34 ms |
| Maximum | 3,836.43 ms | 153.04 ms |
| Absolute saving | — | 3,666.20 ms |
| Relative reduction | — | 96.00% |
| Process speedup | — | 24.99× |

The public library breakdown reported a cold readiness of 3,979.11 ms and a warm readiness of 107.56 ms, a 3,871.55 ms saving (97.30% reduction) and a 37.00× ratio. The library and process measurements are separate runs: the process median is the repeated-sample median, while the library breakdown is a single detailed run in the harness. The warm library time is lower than the warm process time because the process includes child-process launch and filesystem-cache effects. The warm process minimum 127.34 ms is an outlier relative to the other four warm samples (152.56–153.04 ms); the paper reports the median and range rather than hiding it.

The public cold process 3,818.99 ms is close to the profile's optimized full-pipeline estimate of 3,818.91 ms, but they are different measurements in different runs. The similarity is a useful cross-check, not an identity.

### 12.2 Private measurements

| Measurement | Cold | Warm | Saving | Speedup |
|---|---:|---:|---:|---:|
| Process spawn-to-ready | 896,630 ms | 2,280 ms | 894,350 ms (99.75%) | 393.26× |
| Startup total | 896,604.48 ms | 1,203.91 ms | 895,400.57 ms (99.87%) | 744.74× |
| Index initialization | 896,327.99 ms | 937.80 ms | 895,390.19 ms (99.90%) | 955.77× |

The private process cold includes about 25.52 ms beyond the startup total; the warm process includes about 1,076.09 ms beyond the startup total. The warm process is 2.28 s, while the internal startup total is 1.20 s. The difference includes process launch and filesystem-cache effects; the harness did not drop the OS page cache. The warm `cache_load_probe` measured 776.10 ms for cache decoding and validation, 286.70 ms of file-integrity checking and 489.34 ms of decoding, plus 95.50 ms model load, 74.14 ms hybrid construction and 163.60 ms source load; the resulting probe index total was 952.90 ms and initialization 850.25 ms. These are separate probe timings, not additive to the warm process total.

The private cold build was 20.85% lower than the historical 1,132,825.14 ms heading full-tree build. The historical run was under concurrent verification work and had no application-cache reuse; the 20.85% is a useful observation, not a controlled causal effect of persistence alone. The private warm 2,280 ms is about 497× faster than the historical full-tree build, again with the historical conditions caveat. The private gain is much larger than the public gain because the private tree has 1,126 documents and 19,369 passages compared with 10 documents and 69 passages; the one-time embedding work is correspondingly larger.

### 12.3 What the warm path still pays

The warm path still:

- discovers and reads the live source;
- computes the source fingerprint and validates inclusion;
- computes the compatibility/index ID;
- reads and validates the pointer, manifest, checksums and file references;
- decodes the JSON and embedding files;
- checks embedding dimensions, finiteness and L2 norm;
- loads the query model;
- constructs the hybrid state;
- accepts the API and reports readiness.

The public warm library breakdown attributes 101.68 ms of 107.56 ms to model load and 4.25 ms to cache lookup/load, with source load 1.26 ms and hybrid construction 0.34 ms. Thus the remaining warm cost is dominated by model initialization, not by document processing. On the private tree, the model load was 98.89 ms and cache load was 776.10 ms; the cache is 70.7 MB, so decoding/validation is material. Persistence is a trade: it replaces embedding computation with storage I/O, decoding and validation.

### 12.4 What “cold” does not mean

The cold build had no compatible application cache, but it may have benefited from operating-system page cache, model files already present on disk, and other filesystem caching. The harness did not drop the OS page cache. The public cold/warm comparison is therefore an application-cache comparison, not a cold-filesystem comparison. The private warm starts immediately after the cold build and has no dropped page cache. The paper does not claim a cold-disk or container-cold-start result.

All startup results are backend readiness measurements. They do not include a browser launch, a Next.js server start, a user typing a query or an inference client display. The private 2,280 ms process figure is not a full desktop or server deployment SLA.

![Cold-build and warm-start timing](charts/fig-03-4-cold-warm-startup.svg)

## 13. Computational cost analysis

### 13.1 The public stage distribution

![Public startup processing stages](charts/fig-03-5-startup-stages.svg)

The public cold library readiness was 3,979.11 ms. The measured components and their share are:

| Stage | Public cold | Share | Public warm | Share |
|---|---:|---:|---:|---:|
| Source load | 2.89 ms | 0.07% | 1.26 ms | 1.17% |
| Model load | 123.76 ms | 3.11% | 101.68 ms | 94.54% |
| Passage generation | 46.76 ms | 1.17% | 0.00 ms | 0% |
| Embedding generation | 3,780.97 ms | 95.02% | 0.00 ms | 0% |
| BM25 construction | 5.02 ms | 0.13% | 0.00 ms | 0% |
| Hybrid construction | 1.18 ms | 0.03% | 0.34 ms | 0.32% |
| Persistence | 11.77 ms | 0.30% | 0.00 ms | 0% |
| Cache lookup | 0.046 ms | 0.001% | 4.25 ms | 3.95% |
| Semantic assembly | 0.001 ms | 0.00003% | 0.00 ms | 0% |
| Other/unallocated | 6.71 ms | 0.17% | 0.02 ms | 0.02% |
| **Readiness total** | **3,979.11 ms** | **100%** | **107.56 ms** | **100%** |

The cold build is embedding-dominated: 95.02% of readiness. The warm load is model-load-dominated: 94.54%. The remaining “other” is the difference between the readiness total and the explicitly measured components; it includes small accounting gaps and overheads, not a claimed unmeasured stage. The public cold library run is a single detailed library breakdown and is separate from the repeated process samples. The warm cache-load component (4.207 ms) includes 2.393 ms of decoding, 1.754 ms of file-integrity checking, 0.049 ms of manifest work and 0.010 ms of pointer work; the cache lookup line in the table is 4.251 ms and the difference is timing-boundary accounting.

The public source load was 2.89 ms, of which the final fingerprint was 0.475 ms. The source fingerprint is therefore very small on the public collection. On the private tree, source load was 163.60 ms with a 23.32 ms final fingerprint; the private build, at 896 s, is still dominated by document embedding and chunking. The source fingerprint cost is linear in included source bytes, not constant, and should be considered for multi-gigabyte trees.

### 13.2 The private stage distribution

The private acceptance reports source, model and index initialization separately, rather than the public per-stage split:

| Measurement | Cold | Warm |
|---|---:|---:|
| Source load | 167.31 ms | 158.77 ms |
| Model load | 101.64 ms | 98.89 ms |
| Index initialization | 896,327.99 ms | 937.80 ms |
| Startup total | 896,604.48 ms | 1,203.91 ms |

The cold index initialization is 99.97% of startup total; it includes passage construction, embedding, BM25, semantic assembly and persistence. The warm index initialization is 77.90% of startup total; it includes cache loading/validation and hybrid construction. The private warm total is dominated by cache I/O and model initialization rather than document embedding. The private cache probe's detailed timings (776.10 ms cache load, 95.50 ms model, 74.14 ms hybrid, 163.60 ms source) are a separate probe, not the same run as the 1,203.91 ms startup total.

### 13.3 What is actually avoided, and what is not

Persistence avoids, on a warm startup:

- document discovery and reading of source text;
- source normalization and per-document sentence/passage construction;
- document embedding inference;
- semantic index assembly;
- BM25 index construction;
- initial index serialization and publication.

Persistence does **not** avoid:

- source discovery/validation and fingerprinting;
- compatibility and index-ID calculation;
- manifest, checksum, reference and vector validation;
- cache deserialization;
- query-model loading;
- query embedding;
- query-time semantic scan, BM25 search, hybrid fusion and identifier filtering;
- application/frontend startup.

This is why a large startup speedup does not imply a query-latency speedup. Phase 12 measured startup, storage and memory; it did not measure query latency. A persistent cache can make the first query available sooner without making each query faster. The later Phase 13 study measured its own query and enrichment costs; those are not Phase 12 results.

### 13.4 The public full-pipeline non-result

The public profile's baseline full-pipeline estimate was 3,747.41 ms and the optimized estimate was 3,818.91 ms. The optimized value is about 1.91% higher, within the run-to-run variation of an embedding-dominated pipeline. The paper therefore reports **no public full-pipeline speedup**. The public chunking optimization reduced the chunking stage (96.06→65.80 ms), but the embedding stage remained about 3,781 ms and the total did not improve reliably. The private tree, with 19,369 passages and longer sections, is where the chunking change materially affects the total build. The correct conclusion is workload-dependent, not “the optimization makes the whole system faster everywhere.”

The 47-byte source-fingerprint representation change is also not a performance result. The baseline private profile used the historical FNV fingerprint; the optimized profile and acceptance use SHA-256. The +47 bytes per serialized semantic-index estimate is explained in section 16; it does not indicate a semantic change.

## 14. Storage and memory trade-offs

### 14.1 Persisted storage

![Persisted storage footprint](charts/fig-03-6-storage-footprint.svg)

| Component | Public | Private |
|---|---:|---:|
| Documents JSON | 31,776 bytes | 6,573,950 bytes |
| Passages JSON | 59,184 bytes | 16,407,178 bytes |
| BM25 JSON | 95,973 bytes | 17,967,032 bytes |
| Embedding binary | 106,008 bytes | 29,750,808 bytes |
| Manifest + current pointer | 2,423 bytes | 2,442 bytes |
| **Persisted total** | **295,364 bytes** | **70,701,410 bytes** |
| Source collection | 28,325 bytes | 6,120,020 bytes |
| Persisted/source ratio | 10.43× | 11.55× |
| Bytes per document | 29,536.4 | 62,789.9 |
| Bytes per passage | 4,280.6 | 3,650.2 |
| Raw vector bytes | 105,984 bytes | 29,750,784 bytes |
| Embedding header | 24 bytes | 24 bytes |

The private cache is 70.7 MB for a 6.1 MB source; the public cache is 295 KB for a 28 KB source. The ratio is not a fixed compression factor: it depends on passage count, document text, BM25 vocabulary, vector count and JSON overhead. The per-document/per-passage values are averages, not a per-file guarantee. The private cache's embeddings are 42.08% of the total; BM25 is 25.41%; passages are 23.21%; documents are 9.30%. The public cache's embeddings are 35.89%; BM25 is 32.49%; passages are 20.04%; documents are 10.76%. The metadata is a small fraction in both.

The embedding file is close to the raw vector size (105,984 → 106,008 public; 29,750,784 → 29,750,808 private), confirming that the binary format avoids the much larger JSON-float overhead. The JSON files are larger than the source in part because they include text, metadata and BM25 statistics. The cache is not compressed. A compressed cache could reduce disk use but adds CPU time to every warm load and complicates random access and validation; Phase 12 did not implement it. A production policy would need a size quota, eviction and a decision about whether to retain source text versus a source reference.

### 14.2 Process memory

| Measurement | Public | Private |
|---|---:|---:|
| Cold peak RSS | 194,692–195,024 KiB | 550,452 KiB |
| Cold resident at readiness | 126,648–126,960 KiB | 486,144 KiB |
| Warm peak RSS | 195,704–195,808 KiB | 389,352 KiB |
| Warm resident at readiness | 107,704–107,956 KiB | 302,412 KiB |
| Resident before representative queries | 107,772 KiB (separate public sample) | 486,180 KiB cold / 302,448 KiB warm |
| Resident after representative queries | 118,672 KiB (20 queries) | 494,348 KiB cold / 314,808 KiB warm |

The private cold peak includes the complete build and embedding temporary state; the private warm peak is lower because the document embeddings are loaded rather than generated. The public peak is similar cold and warm because the model and loaded vectors dominate the process memory and the public collection has only 69 passages. The public process memory ranges are two samples; the public search sample is a separate process and its 3,305 ms process start is not comparable to the repeated warm benchmark. The query-time resident increase is an observation over 20 public queries and representative private queries, not a leak test.

The memory measurement uses backend `VmHWM`/`VmRSS`; it does not include the Next.js process, browser or OS page cache. The public process memory values should not be read as a total desktop footprint. The private warm resident is lower than the cold resident, but the warm peak includes model and cache validation. A production deployment should measure full-stack memory, not just the backend.

### 14.3 The storage and memory trade-off

The cache trades disk space for avoided CPU. On the private tree it uses 11.55× the source size and reduces warm process readiness from 896.6 s to 2.28 s. That is a favorable trade for a read-heavy local collection, but it is not free: 70.7 MB per 6.1 MB collection, no eviction, no compression, no encryption, and source text stored in the cache. A large or frequently changing collection could make the cache budget the dominant operational concern. The cache is not a source backup; deleting it is safe if the source remains available, but it removes the warm-start benefit and requires a rebuild.

The memory trade is different: persistence reduces cold-build temporary memory (for the private tree, the peak) but the loaded index, model, cache validation and query state still occupy memory. The query-time resident increase is small in the measured sampling, but the 20-query sample is not a stress test or a memory-leak investigation. The Phase 12 evidence supports a local, single-collection cache; it does not establish memory behavior under many concurrent collections, long-running query load or multi-tenant deployment.

## 15. Retrieval correctness

### 15.1 Why result-level parity is required

Paper 04 and the earlier paraphrase-sensitivity paper established that embedding-level numerical parity is not sufficient evidence of retrieval correctness. A persisted index must return the same documents, passages, scores and provenance as a freshly built one. Phase 12's correctness checks therefore compare:

- document IDs and counts;
- passage IDs, text, order and source line ranges;
- heading paths and chunking strategy;
- semantic, BM25 and hybrid ranks and scores;
- provenance (document ID, relative path, line bounds, passage substring);
- exact identifier outcomes;
- the chunk digest or snapshot.

The correctness target is **behavior preservation**, not relevance improvement. A cache can faithfully return the same wrong or incomplete result. Phase 12 does not claim to make retrieval more relevant; it claims to avoid repeating work without changing the result. The later Phase 13 research is the quality study.

### 15.2 Public snapshot, fresh/load and cross-process checks

The public five-configuration chunk snapshot matches Phase 11 byte-for-byte. The snapshot includes fixed 128/0, fixed 128/16, heading 128/0, heading 128/16 and heading 254/32; passage counts were 57, 71, 69, 73 and 48. The test compares document IDs, passage IDs, text, order, heading paths, line ranges, token counts and strategy.

The persistence tests compare a fresh build with a loaded cache for semantic, BM25, hybrid, identifier and provenance results. The actual public score tolerances in the fresh/loaded tests are:

- semantic scores: absolute difference ≤ `1e-6`;
- BM25 scores: absolute difference ≤ `1e-9`;
- hybrid scores: absolute difference ≤ `1e-9`;
- embedding L2 norm: within `1e-5` of 1.0, with every value finite.

The loader also rejects wrong counts/dimensions, non-finite values, trailing bytes and truncated files. The cross-process demonstration starts a fresh child, loads the cache with `cache-only`, and compares rankings, scores within tolerance, provenance and identifier outcomes. The 4-query demonstration used the public collection; its temporary copied-collection identity is different from the persistent public benchmark's identity, so its index ID is not the same `6af5e8bf...` value. The comparison is between the child's fresh-build baseline and the child's loaded result for the same copied collection, not between different source trees.

### 15.3 Private cold/warm parity

The private acceptance executed six queries (`Q1`–`Q6`) against the cold and warm persisted indexes. Every query returned 5 semantic, 5 BM25 and 5 hybrid results. Cold and warm returned equal per-query ranking and score signatures, equal counts, 6/6 provenance checks and the same identifier outcomes. The aggregate normalized result signatures were:

- ranking signature: `9a49af599690a79f91acab02beb9ea79cc792b389a61e81d3c816c99c30e1e8f`;
- score signature: `03e6d065b321769cfcaafde2d3bcd22d8c24022cb4885e483957c666b0fe12d5`.

The signatures are SHA-256 digests over a normalized representation of results, not raw vector hashes. The cold/warm comparison is therefore equality of the checker's normalized ranking/score representation, not a claim that every raw floating-point operation produced bit-identical intermediate values. The public fresh/loaded tests use the explicit tolerances listed in section 15.2. The private acceptance artifact explicitly states that query texts, result passage text, source filenames and absolute source paths are not included.

All six top-result provenance checks passed, and the top source relative path matched the historical Phase 11 acceptance 6/6. Five of six top section headings matched exactly. The sixth (Q4) had the same top source and section with an additional parenthetical qualifier present in current metadata but omitted from the historical prose table. That is a metadata/prose difference, not a different source or ranking. The paper records it rather than claiming 6/6 exact headings.

The identifier checks were:

| Identifier | Semantic returned | Hybrid returned | Found | Mode |
|---|---:|---:|---|---|
| `PRIVATE-ID-001` | 5 | 3 | yes | `identifier_only` |
| `CAL-002` | 5 | 0 | no | `identifier_only` |

The exact identifier map reads only source evidence; the semantic channel can still return related passages. The `PRIVATE-ID-001` result was found with three hybrid results, and `CAL-002` was absent with zero hybrid results. The identifier outcomes were equal between cold and warm. No absolute path violation was observed in `/api/info`, search responses or path fields. The private acceptance is a single-session, sanitized verification; it is not independently reproducible without authorized source access and it has no relevance labels of its own.

### 15.4 What the correctness checks establish, and what they do not

The checks establish that, for the measured collections and query sets, a loaded Phase 12 index is behaviorally equivalent to a fresh one and to the Phase 11 reference. They do not establish:

- relevance quality or user task performance;
- correctness for arbitrary queries, tokenizers, languages or models;
- the correctness of the source collection itself;
- that a cache never returns a stale result when the source changes (the fingerprint/lifecycle tests are the evidence for invalidation, not this query comparison);
- that the private acceptance's six queries are representative;
- that the identifier checks generalize beyond the two tested identifiers;
- that the cross-process demo's temporary index identity is publicly reproducible.

The public snapshot is an exact chunk-output test; the fresh/loaded tests compare retrieval results with numerical tolerances; the private checks use normalized signatures and sanitized provenance booleans. The paper does not collapse these into a single “exact match” claim.

![Retrieval correctness verification](charts/fig-03-7-retrieval-correctness.svg)

## 16. Historical benchmark regression verification

### 16.1 Phase 9 comparison

The Phase 9 `benchmark_hybrid` artifact was re-run at Phase 12 with the timing fields removed. All non-timing fields were equal: difference count 0. The Phase 9 synthetic fixture therefore retained its retrieval metrics, query results, identifier outcomes and ranking behavior. The race between Phase 9's historical artifact and the current code is documented in the Phase 12 raw regression evidence; the artifact was not overwritten.

### 16.2 Phase 11 comparison and the 47-byte difference

The Phase 11 `evaluate_chunking` artifact was re-run with its timing fields removed. The non-timing fields differed in five places, all `semantic_index_json_bytes`:

| Configuration | Historical | Phase 12 rerun | Difference |
|---|---:|---:|---:|
| 0 | 322,744 | 322,791 | +47 |
| 1 | 400,051 | 400,098 | +47 |
| 2 | 384,640 | 384,687 | +47 |
| 3 | 407,527 | 407,574 | +47 |
| 4 | 276,944 | 276,991 | +47 |

The cause is the Phase 12 source-fingerprint representation. Phase 11 serialized a 24-character `fnv1a64:<16 hex>` source fingerprint; Phase 12 uses a 71-character `sha256:<64 hex>` fingerprint. The length difference is 71 − 24 = **47 bytes**. The serialized semantic index includes the source fingerprint, so each configuration's size estimate increased by exactly 47 bytes. The source fingerprint pass is also the reason the later Phase 12 baseline profile used FNV (baseline code) and the optimized/acceptance profile used SHA-256.

Retrieval metrics, rankings, passage counts, passage payloads, BM25 bytes and query results were unchanged. `DocumentMetadata.content_hash` remained the historical FNV-1a content hash; the source fingerprint was the only representation change. The historical Phase 11 artifact was not modified. The Phase 12 baseline profile and optimized profile are at different code states, and the `baseline_profiling` source-fingerprint representation and final acceptance representation differ. The 47-byte difference is a versioned size change, not a chunking or retrieval regression.

The Phase 13 baseline later inherited the +47-byte difference relative to Phase 11. That is the same source-fingerprint representation, not a new Phase 13 effect. The paper 03's chart 7 marks `Phase 11 regression` as retrieval-correct with the representation-only size note; it does not mark the retrieval result partial.

### 16.3 What the regressions do and do not prove

The Phase 9/11 comparisons prove that, with timing fields removed, the measured non-timing fields are equal except for the explained source-fingerprint size. They do not prove equality of all possible internal fields, timings, memory or floating-point intermediate values. The `semantic_index_json_bytes` difference was investigated rather than suppressed; the paper preserves both the historical and rerun values. The regression evidence is a single-run artifact; it is not a property-based proof over all inputs.

## 17. Real-world scalability evaluation

### 17.1 Acceptance collection and state

The private acceptance used the 1,126-document private development collection documentation tree with a clean source tree, 6,120,020 source bytes, 19,369 heading passages and 414 unsupported entries. The cache was 70,701,410 bytes. The source tree, query text and source identity metadata are not published; the paper uses only sanitized counts, identifiers, signatures, memory, storage and timings.

> **Sanitization note.** Historical private-collection references in this paper use anonymous labels (`PRIVATE-Q###`, `PRIVATE-SOURCE-###`, `PRIVATE-ID-###`). Private source paths, query text, section headings, document descriptions and source-tree identity metadata were removed or generalized; the private collection is not distributed. All measured counts, ranks, timings and conclusions are preserved.

The acceptance is a real technical-documentation collection, not the small synthetic manufacturing fixture. It exercises many Markdown documents, long sections, heading paths, exact identifiers and a large embedding pass. It is still a single collection and a single session; it is not an independent benchmark with relevance labels.

### 17.2 Cost at scale

The private cold build took 896,630 ms process readiness (about 14.9 minutes) for 19,369 passages. The warm process took 2,280 ms (about 2.28 s). The internal startup total was 896,604.48 ms cold and 1,203.91 ms warm. The warm load removed the document-embedding and index-construction work; it still loaded the model, source and cache.

The historical Phase 11 heading full-tree build was 1,132,825.14 ms (about 18.9 minutes) under concurrent verification work. The Phase 12 private cold build was about 20.85% lower; the warm build was about 497× faster than the historical full-tree measurement. Those comparisons are useful scale evidence but not controlled causal estimates because the historical run had different background conditions and no persisted-cache path. The Phase 12 cold build itself is the controlled workload-construction measurement; its 14.9-minute duration is why persistence matters for a local application.

The private cache is 70.7 MB for 6.1 MB of source, a 11.55× factor. The public cache is 295 KB for 28 KB, a 10.43× factor. The private cache stores 29.75 MB of embeddings, 17.97 MB of BM25 JSON and 16.41 MB of passages JSON. The cache is not compressed and the implementation does not evict old generations. An operational deployment would need to decide whether 70.7 MB and a 14.9-minute cold build are acceptable for the collection's update frequency.

The private process memory was 550,452 KiB peak cold and 389,352 KiB peak warm; resident memory at readiness was 486,144 KiB cold and 302,412 KiB warm. The cold peak includes the full build; the warm peak includes loaded vectors and model state. The public process memory was about 195 MB peak in both cold and warm, with resident memory lower warm. The measurement excludes the frontend process and browser.

### 17.3 Result preservation at scale

The private cold/warm comparison covered six queries, all three retrieval methods, provenance and two exact identifiers. The results preserved (section 15). The top source path matched the historical Phase 11 acceptance 6/6; top section headings matched 5/6, with one parenthetical qualifier difference. The identifier checks `PRIVATE-ID-001` and `CAL-002` preserved their found/not-found outcomes. The source tree was the same as the Phase 11 acceptance, so the comparison is a meaningful same-content check.

The private acceptance does not include relevance labels, task-completion measures or a large query set. It supports "the indexed system preserves the expected top results and identifier behavior on this collection," not "the system answers users well." The later Phase 13 study added contextual enrichment and tail balancing and its own acceptance; that research is outside Phase 12's claim.

### 17.4 What “real-world” means here

The collection is real technical documentation; it is not a public benchmark. The paper does not publish private source text, filenames or paths. The private acceptance is a sanitized verification session, not an independent replication. It is evidence that the Phase 12 architecture scales to 1,126 documents and a 6.1 MB source tree on the measured machine; it does not establish behavior at 100,000 documents, on a network filesystem, with frequent edits or across multiple concurrent collections. Those remain future work.

## 18. Performance engineering lessons

1. **Measure the whole pipeline before choosing an optimization.** The heading chunker's cost was not obvious from the passage count. The profile's tokenized-byte, call and fits counters directed the work to repeated tokenization.
2. **Separate one-time work from recurring work.** Persistence is valuable because a large document-embedding pass is repeated at every startup. The warm path is not free; the paper must state what remains.
3. **Do not call an application-cache miss a cold filesystem.** The OS page cache was not dropped. The cold/warm comparison is an application-cache comparison. This distinction prevents overstated startup claims.
4. **Treat cache identity as a correctness requirement.** The source fingerprint, model revision, tokenizer, dimensions, pooling, chunking, BM25 and format versions are all part of the identity. A shorter key would be faster and wrong.
5. **A performance change must preserve observable behavior.** The snapshot, digests, fresh/load tests and private parity are part of the optimization, not optional extras. The +47-byte representation difference was explained, not hidden.
6. **Optimize the measured component, not the headline.** The public full pipeline did not improve because embedding dominated; the private chunking improvement was large. The paper reports both the positive and the non-result.
7. **The remaining cost moves.** Public warm startup is model-load-dominated; private warm startup includes substantial cache decoding/validation. Persistence does not eliminate model loading, query embedding, cache validation or source fingerprinting.
8. **Storage, memory and correctness are part of performance.** A 70.7 MB cache for a 6.1 MB source is a real trade-off, not a footnote. The cache contains source text and needs filesystem protection.
9. **Failure paths are architecture.** A temporary build, lock, validation, last-valid generation and cache-only refusal turn a cache into a reliable component. The stale and corrupt scenarios are evidence, not just error messages.
10. **Uncontrolled historical comparisons are tempting and dangerous.** The Phase 11 full-tree heading build was observed under concurrent work. The paper can use it as context, not as a controlled 20.85% speedup claim.
11. **Single-run profiles need labels.** The public readiness has 3 cold/5 warm samples; the chunking profiles are single runs. The paper says so instead of presenting single-run timings as distributions.
12. **Do not let a fast path become a silent behavior change.** The guarded token-offset fast path falls back to exact tokenization and preserves the chunking version. Performance code needs a versioned contract.

## 19. Architectural implications

### 19.1 The cache is a local materialized view

The Phase 12 cache is a local materialized view of source plus model/tokenizer/chunking/BM25 configuration. It is not a source of truth, not a database and not a portable interchange format. Its generation/pointer design makes publication a transaction: the pointer is the commit record. The cache should be disposable; deleting it should force a rebuild, not lose source data. That property is what makes it safe to treat the cache as an optimization rather than a second database.

### 19.2 The compatibility identity is the contract

The `IndexCompatibility` object is the contract between the source, model and stored data. It contains the fields that can change retrieval content and excludes the fields that cannot. This is a better default than a cache key based on a path, mtime or hash of the cache directory. The index ID is used in logs, API lifecycle and lifecycle tests. The contract makes version changes explicit: a schema or chunking-algorithm change is a new identity, not an in-place reinterpretation of old bytes.

### 19.3 One complete bundle simplifies publication; it limits reuse

One complete bundle per identity makes validation and publication simple: either the entire bundle is compatible and valid or it is not. It also means a BM25 parameter change invalidates semantic work and a model change invalidates lexical work. The Phase 12 prompt's “separate semantic and BM25 compatibility where practical” remains an open architecture question. A future design would need component manifests, independent IDs, cross-component reference validation and a policy for partially valid bundles. The current design deliberately chose simplicity; the paper records the trade.

### 19.4 Readers, leases and platform differences

The current pointer is atomically replaced, but readers are not leased. In a single process that loads once, the consequence is limited. In a multi-process or multi-client deployment, an old generation can be removed while another reader is opening it. A reader lease/refcount or delayed garbage collection would be needed for robust concurrent publication. Windows pointer replacement is weaker than Unix and can leave no pointer after an interrupted replacement. Phase 12 did not test Windows or multi-process readers. These are production-architecture gaps, not claims about the current single-user local app.

### 19.5 Security and privacy

The cache contains source text and embeddings. It is not encrypted, not access-controlled beyond filesystem permissions and not suitable for arbitrary multi-tenant uploads. The source fingerprint is not an authenticity or authorization check. A production system would need access controls, retention policy, secure deletion, audit logs and a clear statement about whether derived embeddings can be treated as sensitive data. The paper's public/private separation follows the project's policy: private source text and paths are not published, but aggregate timings and identifiers are.

### 19.6 Relationship to Phase 13 and the current application

Phase 13 later added deterministic heading context and tail balancing. Its compatibility identity is schema 2 and includes tail/context policies, a context budget and `phase13-tail-balancing-context-v1`; persisted metadata includes context inputs and diagnostics. Those additions increase storage (baseline +347 bytes; context configurations more) and create new compatibility dimensions. The Phase 12 design's identity, fingerprint, atomic pointer and single-bundle approach remain the foundation. Paper 04 evaluates the retrieval effects. This paper 03 is retrospective and does not claim those effects.

The Phase 12 guide's suggested follow-up list included incremental indexing, partial component reuse, a watcher, eviction, reader leases, larger labels and cross-platform tests. Phase 13 did not implement those; it pursued contextual-enrichment quality. Those items remain research questions rather than completed work. No Phase 14 was created by this Phase 12A publication.

## 20. Reproducibility guide

### 20.1 Historical revision and isolation

The tested Phase 12 implementation is `bdc0bf20056ba3ef2c65a84a49ca1fcad6ecbf85`. The final evidence and guide were committed at `e1a8fc6`. The Phase 12 starting baseline is `e3b546f...`, the preparatory Phase 11A paper is `f2cd69e...`, and the Phase 12A paper is published after the Phase 13/13A revision `59dc123...`. To reproduce Phase 12 without altering the current application:

```bash
git worktree add --detach /tmp/semanticbench-phase12a \
  bdc0bf20056ba3ef2c65a84a49ca1fcad6ecbf85
cd /tmp/semanticbench-phase12a
export HF_HOME=/path/to/SemanticBench-RS/reference-python/.cache/huggingface
export HF_HUB_OFFLINE=1
export CARGO_TARGET_DIR=/tmp/phase12a-target
```

The final benchmark artifact (the wrapper that combines the clean public harness, memory, storage and private acceptance) is at `e1a8fc6`; the implementation and raw harness are at the tested `bdc0bf2` revision. A worktree at `bdc0bf2` has the raw files but not the final `benchmarks/chapter-12-persistence.json` wrapper. Use the historical revision for the implementation and the committed evidence for the paper's values.

### 20.2 Synthetic indexes and tests

A fresh checkout does not contain the generated synthetic indexes. A full test run initially fails the API tests with “model and indexes required” until those indexes exist. Build them in the isolated worktree:

```bash
cargo run --release --locked --offline --manifest-path backend/Cargo.toml \
  --example semantic_search -- build
cargo run --release --locked --offline --manifest-path backend/Cargo.toml \
  --example bm25_search -- build
```

Then run the focused Phase 12 tests:

```bash
cargo test --release --locked --offline --manifest-path backend/Cargo.toml \
  --test persistence --test fingerprint --test chunking_parity

cargo test --release --locked --offline --manifest-path backend/Cargo.toml
```

The focused run is 11 persistence tests, 4 fingerprint tests and 1 chunking-parity test. The full historical run is **58 tests**. The synthetic-index build requirement is a prerequisite the Phase 12 guide's full-suite section did not spell out for a fresh worktree; this paper records it so the reproduction does not repeat that documentation gap.

### 20.3 Public benchmark and demonstration

```bash
cargo build --release --locked --offline --manifest-path backend/Cargo.toml \
  --bin semanticbench

cargo run --release --locked --offline --manifest-path backend/Cargo.toml \
  --example evaluate_persistence -- --output /tmp/phase12a-rerun.json

cargo run --release --locked --offline --manifest-path backend/Cargo.toml \
  --example persistence_demo

cargo run --release --locked --offline --manifest-path backend/Cargo.toml \
  --example profile_chunking
```

The committed public harness raw file is `benchmarks/chapter-12-raw/evaluate-persistence-public.json`; the final wrapper is `benchmarks/chapter-12-persistence.json`. The harness `tested_git_revision` was `bdc0bf2...` with `git_worktree_dirty: false`. The standalone demo builds a temporary copied public collection with its own source fingerprint/index ID; its index ID (`fcdd1d1f...` in the clean rerun) is not the persistent public benchmark ID (`6af5e8bf...`). It verifies the same-process/fresh-versus-loaded behavior and the stale/cache-only/rebuild sequence, not equality between different collection identities.

### 20.4 Focused parity and regression commands

```bash
cargo run --release --locked --offline --manifest-path backend/Cargo.toml \
  --example chunking_hashes -- \
  --root datasets/chunking/docs \
  --dataset larkspur-works-docs-v1 \
  --strategy heading --tokens 128 --overlap 0
```

The Phase 12 regression commands recorded in the artifact are:

```bash
cargo run --release --locked --offline --manifest-path backend/Cargo.toml \
  --example benchmark_hybrid -- /tmp/phase12-regression-phase9.json

cargo run --release --locked --offline --manifest-path backend/Cargo.toml \
  --example evaluate_chunking -- /tmp/phase12-regression-phase11.json
```

The regression comparator removes timing fields before comparison. The Phase 9 output matches all non-timing fields. The Phase 11 output matches retrieval/rankings/counts and differs only in the five `semantic_index_json_bytes` values by 47 bytes, as described in section 16. The historical artifacts are read-only inputs to the comparison and were not overwritten.

### 20.5 Formatting, linting and chart generation

```bash
cargo fmt --manifest-path backend/Cargo.toml --all -- --check
cargo clippy --release --locked --offline --manifest-path backend/Cargo.toml \
  --all-targets -- -D warnings
python3 docs/whitepapers/charts/generate_persistence_charts.py
```

The Phase 12 code passed the focused tests, the 58-test suite, `cargo fmt --check` and Clippy with warnings denied in the isolated historical worktree. The charts are generated from the committed `benchmarks/chapter-12-persistence.json` plus `docs/whitepapers/charts/phase12-historical.json` for the Phase 11 historical prose values. The remaining historical values that are not in the chart JSON are read from the committed Phase 11 guide and Phase 12 artifact; the paper does not infer them from the current Phase 13 data.

### 20.6 Clean rerun observations and boundaries

The isolated historical rerun at `bdc0bf2` reproduced the structural results: 58 tests passed, the public heading-128/0 run produced 69 passages, the public `evaluate_persistence` index ID was `6af5e8bf...`, and the standalone demo completed its fresh/load/stale/cache-only/rebuild sequence. The rerun's process cold median was **3,257.56 ms**, not the committed artifact's **3,818.99 ms**; the warm median was **152.63 ms** versus **152.79 ms**. The chunking profile's heading/fixed times were 62.95/58.45 ms versus the committed 65.80/58.38 ms. These are run-to-run differences, not corrections to the committed artifact. The committed artifact remains the tested Phase 12 measurement; the paper reports it and labels the rerun as a verification.

The private acceptance cannot be publicly reproduced. It requires authorized access to the read-only private development collection tree, the same local model cache and a single-session measurement. The paper's private claims are limited to the sanitized aggregate evidence. A public reproduction of Phase 12 uses the 10-document public collection; it should not be expected to reproduce the 70.7 MB cache, 19,369 passages or 2.28-second private warm start.

The current application at Phase 13/13A must not be used to reproduce Phase 12: its schema is 2, its compatibility identity includes tail/context fields, and its cache/index IDs differ. The Phase 12A paper and charts are documentation work; they do not change the Phase 13/13A application. No push and no Phase 14 were performed.

## 21. Threats to validity

| Threat | Effect on claims | Mitigation or disclosure |
|---|---|---|
| One CPU, model, tokenizer and OS family | Results may not transfer to other hardware, models or tokenizers. The fast path is verified for the pinned tokenizer; others are not tested. | The paper identifies the exact environment and model; it does not claim universal speedup. |
| Public collection is only 10 documents | Public share and timings are dominated by model load/embedding; full-pipeline effects may disappear. | The private 1,126-document acceptance is reported separately. Public full-pipeline non-result is disclosed. |
| Private collection is one tree and one session | Real-world results may not generalize; the private collection is not a labeled benchmark. | The private 1,126 tree and six queries are reported; the paper limits claims to that acceptance. |
| No query-latency benchmark | Startup speedups cannot be translated into per-query speedups. | The paper states query latency was not measured and separates startup from query work. |
| No filesystem-cache control | “Cold” is application-cache cold, not cold-disk or cold-container. | The paper uses that definition and reports the OS-cache caveat. |
| Historical Phase 11 full build under concurrent verification | The 18.9-minute heading build and the 20.85% lower Phase 12 cold result are not controlled comparisons. | The paper reports the 20.85% as observational and uses the Phase 12 baseline → optimized private chunking comparison for the controlled optimization claim. |
| Phase 11 historical values are prose/guide, not a machine-readable acceptance record | The historical full-build values have weaker machine provenance than the Phase 12 artifact. | The paper cites the committed Phase 11 guide and Paper 02, and the Phase 12 baseline re-measurement. It does not fabricate a machine artifact. |
| Single-run chunking profiles | The 15.25× private and 1.46× public chunking improvements have no distribution. | The paper labels them single representative runs; the public readiness has 3 cold/5 warm repeats. |
| No incremental, partial-reuse, watcher, eviction, reader-lease or Windows testing | The paper cannot claim enterprise or rapid-update scalability. | These are listed as limitations and future work. |
| Storage and memory measurement scope | The 70.7 MB cache excludes the frontend and browser; 20-query memory is not a leak test; memory excludes other processes. | The paper states the backend-only measurement and the query sample size. |
| Representation change in Phase 11/13 | The +47-byte size difference can look like a regression. | The paper explains the FNV versus SHA-256 representation and preserves retrieval equality. |
| Retrospective publication | The paper is written after Phase 13A, after Paper 04, and could unintentionally imply chronological priority. | The header and section 27 state the retrospective status and the publication order. Paper 04's own text is preserved. |
| Phase 13 schema changes | Phase 13 schema 2 and context/tail fields could be confused with Phase 12 schema 1. | The paper distinguishes schema 1/2, 295,364/295,711 bytes, the index IDs and the +347 baseline difference. |

## 22. Future research

### 22.1 What Phase 13 actually did

Phase 13 did not implement incremental document indexing, a filesystem watcher, independent semantic/BM25 reuse, cache eviction or reader leases. It pursued retrieval quality through deterministic heading-context enrichment and pair-local tail balancing. Its schema-2 compatibility object adds tail-balancing settings, context policy/budget and `phase13-tail-balancing-context-v1`; its persisted passages/metadata include context inputs and diagnostics. The Phase 13 baseline A remains unenriched but uses the schema-2 identity; its public/private caches are 347 bytes larger than Phase 12's baseline (295,711 versus 295,364; 70,701,757 versus 70,701,410), and its index IDs differ (the public comparison is `c99b4428...` versus Phase 12's `6af5e8bf...`; the private identities are redacted, with aggregate parity checks retained). Paper 04 reports the retrieval gains and costs. Phase 12's identity, source fingerprint, generation/pointer and validation architecture remain the foundation.

The Phase 12 guide's suggested follow-up list and the actual Phase 13 agenda therefore differ. That is not a failure of Phase 12; the project selected quality research for Phase 13. It does mean those operational capabilities are still future work.

### 22.2 Incremental and partial reuse

The highest-value follow-up is incremental indexing: preserve a per-document content digest and embedding-addressed passages so a changed document invalidates only its passages and BM25 postings. This requires:

- per-document generation records and a Merkle-like source identity;
- component manifests for documents, passages, embeddings and BM25;
- safe partial publication and a clear rule for partially valid bundles;
- a source-state diff that distinguishes added, deleted, renamed and modified documents;
- reader leases or a delayed garbage collector for old components;
- a correctness strategy for BM25 global statistics (document frequencies and average length) when only some documents change.

A simpler alternative is the current whole-bundle rebuild with a longer-lived cache. The paper does not recommend a partial-reuse design without solving the validation and global-statistics problems. The decision should be driven by update frequency and collection size.

### 22.3 Query-latency and retrieval-quality work

Phase 12 did not measure query latency. A follow-up should measure semantic, BM25, hybrid and identifier query medians, cold and warm, at multiple top-K values, and separate query embedding from ranking. It should compare a loaded persisted index with a freshly built one under the same model and source. It should also evaluate whether context enrichment/tail balancing (Phase 13) or other retrieval changes alter the startup/query trade-off.

The Phase 12 acceptance is not a relevance benchmark. An independent labeled collection, more queries, document-type/authority metadata and task-completion measures would be needed to support quality claims. The public data is synthetic; the private acceptance is unlabeled. The project should not infer quality from the size of a startup speedup.

### 22.4 Operational work

Other clear future work:

- index compression and/or binary JSON to reduce the 10.4–11.6× storage factor;
- an eviction/quota policy and cross-dataset cache management;
- reader leases and crash-safe pointer handling on Windows;
- source-permission and cache-permission documentation, secure deletion and encryption where appropriate;
- observability for cache hit/miss/failure, build duration and invalidations;
- multiple-tokenizer tests for the guarded fast path;
- parallel chunking/embedding and memory-pressure testing;
- batch/streaming embedding to reduce cold-build peak memory;
- a production policy separating source of truth from derived cache;
- cross-platform tests and a Windows atomic-replacement design.

These are research questions, not implemented features in this paper. No Phase 14 was created.

## 23. Exercises for the reader

1. From the committed artifact, recompute the public speedup (3,818.994712 / 152.793505) and the relative reduction. Explain why the warm library ratio (37.00×) is larger than the process ratio (24.99×).
2. Recompute the private cold/warm speedup from the raw values and verify the 20.85% cold-vs-historical difference. State which comparison is controlled and which is not.
3. Verify the +47-byte difference by checking the fingerprint string lengths `fnv1a64:<16 hex>` and `sha256:<64 hex>`. Find the five `semantic_index_json_bytes` values in the regression artifact.
4. Inspect a Phase 12 cache generation (`manifest.json`, `current.json`, `documents.json`, `passages.json`, `bm25.json`, `embeddings.bin`). Do not use a private collection; use the public sample. Verify the embedding file header and file sizes.
5. Create a temporary public cache, modify one included document, and run `auto` and `cache-only`. Explain the observed `stale` status, index ID change and refusal behavior.
6. Corrupt the embedding file by truncating it. Run `auto` and `cache-only`. Which validation fails, and which generation is preserved?
7. Compare public cold and warm startup with the model loaded but the cache absent versus present. What remains dominated by model load?
8. Write a test that would catch a chunking fast path that silently changes a passage boundary. Does a digest/snapshot test catch it? Does a retrieval MRR test catch it?
9. Discuss whether a 1,126-document, 6.1 MB collection should use a 70.7 MB uncompressed cache. What update frequency and latency target would change your answer?
10. Design a component-level compatibility scheme for semantic and BM25 reuse. What global BM25 state and reference checks would make it safe?

## 24. Conclusion

Phase 12 investigated the computational cost of local semantic search on CPU. It found that heading-aware chunking was dominated by repeated tokenizer work and that a guarded offset-based optimization could reduce private heading time by 15.25× without changing passage content. It found that document embedding dominates the cold full pipeline and that a validated persisted index can remove that work from warm startup. The public process speedup was about 25× (37× for the library measurement); the private process speedup was about 393× (745× for startup total). The cache costs disk and memory: 295,364 bytes for a 28,325-byte public source and 70,701,410 bytes for a 6,120,020-byte private source, with uncompressed embeddings and no eviction policy.

The correctness evidence is as important as the speed. The public snapshot, fresh/load tests, cross-process demonstration, private cold/warm parity, provenance checks and identifier outcomes support behavior preservation. The historical regressions are exact for Phase 9 and differ only by the explained 47-byte SHA-256 source-fingerprint representation for Phase 11. The paper found and reported the negative public full-pipeline result, the historical-comparison caveat and the unimplemented scope rather than smoothing them away.

The central lesson is that persistence is a correctness-bearing component, not just a speed optimization. A cache must prove that it describes the same source, model, tokenizer, chunking, BM25 and format configuration; it must validate its files; it must publish atomically; and it must preserve retrieval behavior. Phase 12 established that foundation. Phase 13 later extended it with contextual enrichment and tail balancing. This retrospective Paper 03 documents the Phase 12 evidence without claiming priority over Paper 04 or universal results.

## 25. Charts and supporting research artifacts

The seven figures are SVG files under [docs/whitepapers/charts/](charts/). They were generated from the committed Phase 12 artifact and the historical Phase 11 chart data. The generator is [generate_persistence_charts.py](charts/generate_persistence_charts.py); it imports only the shared SVG helpers from the existing chart scripts and reads no private data.

| Figure | File | What it shows | Source |
|---|---|---|---|
| Fig. 03-1 | [fig-03-1-local-ir-pipeline.svg](charts/fig-03-1-local-ir-pipeline.svg) | One-time build, recurring startup and recurring query paths | Phase 12 implementation and guide; conceptual |
| Fig. 03-2 | [fig-03-2-chunking-optimization.svg](charts/fig-03-2-chunking-optimization.svg) | Phase 11 historical, Phase 12 baseline and optimized heading chunking; fixed references | `benchmarks/chapter-12-persistence.json`; `phase12-historical.json` |
| Fig. 03-3 | [fig-03-3-index-lifecycle.svg](charts/fig-03-3-index-lifecycle.svg) | Fingerprint, compatibility, build/load/cache-only branches, validation and atomic publication | Phase 12 guide; `backend/src/directory_index.rs`; conceptual |
| Fig. 03-4 | [fig-03-4-cold-warm-startup.svg](charts/fig-03-4-cold-warm-startup.svg) | Public/private cold-build and warm-start process/library timing comparisons | `benchmarks/chapter-12-persistence.json` |
| Fig. 03-5 | [fig-03-5-startup-stages.svg](charts/fig-03-5-startup-stages.svg) | Public cold and warm startup stages, including unallocated residual | `benchmarks/chapter-12-persistence.json` |
| Fig. 03-6 | [fig-03-6-storage-footprint.svg](charts/fig-03-6-storage-footprint.svg) | Public/private persisted components and source comparison | `benchmarks/chapter-12-persistence.json` |
| Fig. 03-7 | [fig-03-7-retrieval-correctness.svg](charts/fig-03-7-retrieval-correctness.svg) | Verification matrix of snapshot, persistence, regression, private parity and provenance checks | `benchmarks/chapter-12-persistence.json` |

The historical chart data [phase12-historical.json](charts/phase12-historical.json) contains the Phase 11 prose/acceptance values used in Fig. 03-2: 1,126 documents, 16,612/19,369 passages, 10,563.3/232,810.4 ms chunking-only and 682,763.78/1,132,825.14 ms full in-memory builds. It records that these values come from the Phase 11 guide and Paper 02, not from a machine-readable Phase 11 acceptance record, and that the heading full-tree build was under concurrent verification work. Fig. 03-2's private historical bar is context for the controlled Phase 12 baseline → optimized comparison, not a claim that the historical and baseline runs were equivalent.

Fig. 03-5's “other/unallocated” segment is the difference between the reported readiness total and the explicitly measured stages; it is not a fabricated stage. Fig. 03-6's source comparison appears as subtitle text rather than a bar because the persisted components are the subject of the stacked bar; the source bytes and ratios are stated explicitly. Fig. 03-7 marks the Phase 11 representation difference in the observed-result column and marks the private top-result heading comparison as partial provenance; it does not mark retrieval as failed.

The figures do not overwrite Paper 04's `fig-04-*` files. The generator writes only `fig-03-*` names. The Phase 12A chart files are:

```text
docs/whitepapers/charts/generate_persistence_charts.py
docs/whitepapers/charts/phase12-historical.json
docs/whitepapers/charts/fig-03-1-local-ir-pipeline.svg
docs/whitepapers/charts/fig-03-2-chunking-optimization.svg
docs/whitepapers/charts/fig-03-3-index-lifecycle.svg
docs/whitepapers/charts/fig-03-4-cold-warm-startup.svg
docs/whitepapers/charts/fig-03-5-startup-stages.svg
docs/whitepapers/charts/fig-03-6-storage-footprint.svg
docs/whitepapers/charts/fig-03-7-retrieval-correctness.svg
```

## 26. References and supporting evidence

### 26.1 Repository evidence

The empirical claims in this paper are based on these committed materials. The benchmark artifact is the numerical authority; the guide explains implementation and historical context.

- [Phase 12 benchmark artifact](../../benchmarks/chapter-12-persistence.json)
- [Phase 12 public harness raw output](../../benchmarks/chapter-12-raw/evaluate-persistence-public.json)
- [Phase 12 raw evidence directory](../../benchmarks/chapter-12-raw/README.md)
- [Phase 12 implementation guide](../12-persistent-directory-indexes-and-performance.md)
- [Phase 12 evaluation harness](../../backend/examples/evaluate_persistence.rs)
- [Phase 12 standalone persistence demonstration](../../backend/examples/persistence_demo.rs)
- [Phase 12 chunking profiler](../../backend/examples/profile_chunking.rs)
- [Phase 12 chunking-hash utility](../../backend/examples/chunking_hashes.rs)
- [Phase 12 directory/persistence implementation](../../backend/src/directory_index.rs)
- [Phase 12 chunking implementation](../../backend/src/chunking.rs)
- [Phase 12 source fingerprinting and inclusion](../../backend/src/source.rs)
- [Phase 12 search and semantic index](../../backend/src/search.rs)
- [Phase 12 BM25 implementation](../../backend/src/bm25.rs)
- [Phase 12 hybrid and identifier handling](../../backend/src/hybrid.rs)
- [Phase 12 persistence tests](../../backend/tests/persistence.rs)
- [Phase 12 fingerprint tests](../../backend/tests/fingerprint.rs)
- [Phase 12 chunking-parity test](../../backend/tests/chunking_parity.rs)
- [Phase 11 chunking benchmark](../../benchmarks/chapter-11-chunking.json)
- [Phase 11 implementation guide](../11-heading-aware-chunking.md)
- [Phase 9 comparison benchmark](../../benchmarks/chapter-09-comparison.json)
- [Run, test and environment guide](../RUN-AND-TEST.md)
- [Original Phase 12 development prompt](../../prompts/12-persistent-directory-indexes-and-performance.md)
- [Phase 12A retrospective research prompt](../../prompts/12a-index-persistence-and-performance-whitepaper.md)
- [Chart generator](charts/generate_persistence_charts.py)
- [Historical chart data](charts/phase12-historical.json)
- [White paper register](README.md)

The Phase 11 historical real-world values in section 4 are in the Phase 11 guide and Paper 02, not in `benchmarks/chapter-11-chunking.json`. The supporting chart data records that provenance. The Phase 12 private acceptance is sanitized in the artifact; its source content, query text, filenames and paths are not in the repository.

### 26.2 Previous SemanticBench-RS papers

- [*Numerical Parity Does Not Guarantee Retrieval Accuracy*](semantic-search-paraphrase-sensitivity.md) — the earlier paraphrase-sensitivity white paper (Chapters 4–5); its file is not number-prefixed in the repository.
- [*The Impact of Document Structure and Chunking Strategy on Semantic, Lexical and Hybrid Information Retrieval*](02-document-structure-and-chunking-strategy.md) — Paper 02, Phase 11A; establishes the heading-aware segmentation quality and provenance that Phase 12 preserves.
- [*Beyond Token Boundaries: The Effects of Contextual Enrichment and Passage Balancing on Information Retrieval*](04-contextual-passage-enrichment.md) — Paper 04, Phase 13A; published before this retrospective Paper 03, and the source of the subsequent schema-2 compatibility and storage discussion.
- *Searching for meaning, words and identity: SemanticBench: A local retrieval research platform for manufacturing documents* — unnumbered Word research-baseline overview (`SemanticBench-White-Paper.docx`).
- *Searching for meaning versus matching text: A SemanticBench case study in retrieval behavior and identifier accuracy* — unnumbered Word case study (`SemanticBench-Retrieval-Behavior.docx`).

Paper 04's own text recorded that no Markdown paper numbered `03` was committed when it was published. This paper is the later retrospective publication that fills the position; its number reflects the Phase 12 research position, not publication order. Paper 04's content, including that publication-time statement, is preserved. There is no Paper 01 in the numbered series; the earlier paper and the two Word overviews remain unnumbered.

### 26.3 Tutorial chapters

The tutorial provides the implementation background: [Chapter 04](../../tutorial/04-embedding-correctness-and-parity.md) (embedding parity), [Chapter 05](../../tutorial/05-semantic-document-search.md) (semantic search), [Chapter 06](../../tutorial/06-bm25-keyword-search.md) (BM25), [Chapter 07](../../tutorial/07-axum-rest-api.md) (API), [Chapter 08](../../tutorial/08-nextjs-search-interface.md) (frontend), and the [tutorial index](../../tutorial/README.md). The phase guides [09](../09-identifier-aware-hybrid-retrieval.md), [10](../10-configurable-document-directory.md), [11](../11-heading-aware-chunking.md), [12](../12-persistent-directory-indexes-and-performance.md) and [13](../13-contextual-passage-enrichment.md) extend beyond the numbered chapters.

### 26.4 External technical references

The following external works provide background for algorithms, standards and tools used in the paper. They were not used to fabricate project measurements.

- Robertson, S., and Zaragoza, H. (2009). *The Probabilistic Relevance Framework: BM25 and Beyond.* Foundations and Trends in Information Retrieval, 3(4), 333–389.
- Cormack, G. V., Clarke, C. L. A., and Buettcher, S. (2009). *Reciprocal Rank Fusion Outperforms Condorcet and Individual Rank Learning Methods.* SIGIR 2009, 758–759.
- NIST (2015). *FIPS PUB 180-4: Secure Hash Standard (SHS).* National Institute of Standards and Technology.
- Hugging Face. [Model card: sentence-transformers/all-MiniLM-L6-v2](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2), pinned revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`; [Tokenizers](https://huggingface.co/docs/tokenizers); [Candle](https://github.com/huggingface/candle).
- The Rust Project. [The Rust Programming Language](https://www.rust-lang.org/); [Cargo](https://doc.rust-lang.org/cargo/).

### 26.5 Revision links

- [Phase 12 baseline/starting revision `e3b546f`](https://github.com/jroneil/SemanticBench-RS/tree/e3b546f0452452107f6122e5c40c5cd076ecfadb)
- [Phase 11A preparatory paper `f2cd69e`](https://github.com/jroneil/SemanticBench-RS/tree/f2cd69e1a4e6a0d82fd394149031cd0237d97561)
- [Phase 12 implementation/tested revision `bdc0bf2`](https://github.com/jroneil/SemanticBench-RS/tree/bdc0bf20056ba3ef2c65a84a49ca1fcad6ecbf85)
- [Phase 12 evidence/documentation revision `e1a8fc6`](https://github.com/jroneil/SemanticBench-RS/tree/e1a8fc6)
- [Phase 13/13A current revision `59dc123`](https://github.com/jroneil/SemanticBench-RS/tree/59dc123cfe680b17282985a57e66b0d0b356ceac)

The benchmark artifact records `tested_git_revision: bdc0bf2...` and `git_worktree_dirty: false`. The artifact and Phase 12 guide were committed at `e1a8fc6`. The Phase 12A paper is committed after `59dc123`; its own commit is not one of the historical Phase 12 revisions. The Phase 13/13A current revision is the starting point for this retrospective documentation phase, not the implementation tested by Phase 12.

## 27. Publication and organization

This paper is registered in the [white paper register](README.md) as Paper 03 with its title, publication date, abstract, related tutorial chapters, supporting benchmark artifacts and reproducibility instructions. The register lists papers 02, 03 and 04 in numeric order and explicitly records the publication chronology: Paper 04 (Phase 13A) was published first; Paper 03 (Phase 12A) is a retrospective publication released after Paper 04. The numeric order reflects research-phase order, not publication order.

Paper 04's own text recorded that no Markdown paper numbered `03` was committed at its publication. That statement was accurate for Paper 04's publication and is preserved as part of Paper 04's historical record. This paper is the later publication that fills the missing position. It does not claim to have been published before Paper 04 and does not rewrite Paper 04's history.

The paper is linked from:

- the root [README](../../README.md), in the three complementary learning paths;
- the [tutorial index](../../tutorial/README.md), so readers moving from implementation to research can find it;
- the [Phase 12 implementation guide](../12-persistent-directory-indexes-and-performance.md), as the standalone analysis of its evidence;
- the [benchmark methodology](../BENCHMARK-METHODOLOGY.md), as the research write-up associated with the Phase 12 protocol;
- the [Phase 12 raw evidence README](../../benchmarks/chapter-12-raw/README.md), where the supporting measurements live.

The root README continues to describe the three paths: building through the tutorial, reproducing development through preserved prompts and investigating through white papers and reproducible experiments. The [Phase 12A research prompt](../../prompts/12a-index-persistence-and-performance-whitepaper.md) is preserved with the paper. The paper preserves the Phase 12 original prompt, the historical Phase 12 evidence, all prior white papers and their links, the benchmark labels, the application defaults and the current Phase 13/13A application.

This retrospective documentation phase changes no application behavior, retrieval algorithm, chunking, context enrichment, tail balancing, schema, cache format, default configuration, relevance label or historical benchmark result. It adds the white paper, Paper 03 charts/data/generator, the white paper register entry, documentation links and the preserved Phase 12A prompt. It does not publish private source content, private query text, private filenames or private absolute paths. It does not push to a remote and does not create a Phase 14.

## 28. Verification and revision provenance

### 28.1 Completion revisions

| Role | Revision | Evidence |
|---|---|---|
| Phase 12 baseline/starting revision | `e3b546f0452452107f6122e5c40c5cd076ecfadb` | Phase 11 implementation and pre-optimization baseline |
| Phase 11A preparatory paper | `f2cd69e1a4e6a0d82fd394149031cd0237d97561` | Phase 11 white paper, committed before Phase 12 implementation |
| Phase 12 implementation and benchmark tested revision | `bdc0bf20056ba3ef2c65a84a49ca1fcad6ecbf85` | Benchmark artifact `tested_git_revision`; `git_worktree_dirty: false` |
| Phase 12 evidence/documentation | `e1a8fc6` | Benchmark artifact wrapper, raw public harness, guide updates |
| Phase 13/13A current revision | `59dc123cfe680b17282985a57e66b0d0b356ceac` | Starting point for this retrospective Phase 12A documentation |
| Phase 12A white paper | New commit after `59dc123` | This paper, Paper 03 charts/data/generator, register and links |

The Phase 12 implementation and tested benchmark revision are the same `bdc0bf2...`. The final artifact/guide commit `e1a8fc6` is later than the tested implementation; the benchmark's `tested_git_revision` remains `bdc0bf2...`. The Phase 12A paper's own commit is a documentation commit after `59dc123`; it is not a Phase 13 implementation revision and does not alter the Phase 13/13A tested state.

### 28.2 Discrepancy and clarification notes

1. **Phase 11 historical values are prose/guide evidence.** The Phase 11 real-world acceptance numbers (1,126 documents; 16,612/19,369 passages; 10,563.3/232,810.4 ms chunking-only; 682,763.78/1,132,825.14 ms full builds) are in the Phase 11 guide and Paper 02, not in the machine-readable `benchmarks/chapter-11-chunking.json`. The paper uses the committed guide/Paper and records the values in the supporting chart data. It does not invent a machine-readable Phase 11 acceptance artifact.
2. **Historical full-tree build was not controlled.** The heading full in-memory build ran while other local verification work was active. The 20.85% lower Phase 12 cold build is an observation, not a controlled causal estimate of persistence. The controlled chunking comparison is the Phase 12 baseline → optimized profile.
3. **Source-load guide value versus private probe.** The Phase 12 guide's approximate “about 147 ms” private source load is the optimized private chunking profile's 146.99 ms; the private acceptance source probe recorded 163.60 ms. These are different runs. The paper reports both and uses the acceptance value for the acceptance section.
4. **Public full pipeline did not speed up.** The public profile's full-pipeline estimate moved 3,747.41 → 3,818.91 ms. The paper explicitly claims no public full-pipeline speedup; the positive public result is chunking-only (96.06 → 65.80 ms).
5. **Fresh-worktree synthetic indexes.** The isolated historical worktree initially failed the full suite's API tests because the untracked generated synthetic indexes were absent. After building them with the two `semantic_search`/`bm25_search` examples, all 58 tests passed. The Phase 12 guide's full-suite section did not spell out this prerequisite for a fresh checkout; this paper's reproducibility section does. The Phase 12 guide itself is not rewritten except for the retrospective link note.
6. **Rerun timings differ from the committed artifact.** The clean `bdc0bf2` rerun measured a public process cold median of 3,257.56 ms versus the committed 3,818.99 ms, and warm 152.63 versus 152.79 ms. The committed artifact remains authoritative for the paper's reported Phase 12 numbers; the rerun confirms structure and behavior, not exact timings.
7. **The +47-byte representation difference.** The Phase 11/13 semantic-index JSON size differs by 47 bytes because the source fingerprint string changed from 24-character FNV to 71-character SHA-256. Retrieval results and all other non-timing fields are equal. The historical artifacts and the Phase 11 baseline sizes are preserved.
8. **Paper 04's publication-time statement.** Paper 04's text says no numbered Paper 03 was committed when it was published. This paper is the later retrospective publication that fills the position. Paper 04's own content is preserved; the news that Paper 03 exists is recorded in the register and this paper, not by rewriting Paper 04.
9. **Public stale/corrupt timings are single scenarios.** The 3,714.67 ms stale auto, 3,917.75 ms corrupt auto and 26.01/26.04 ms cache-only refusals are single public lifecycle scenarios, not repeated speed measurements. The stale source change (+58 source bytes) and the corrupt embedding file are intentionally synthetic.
10. **Current Phase 13 schema 2 is not Phase 12.** Phase 13 adds context/tail compatibility and metadata, changes the schema/semantic format to 2, and is 347 bytes larger at the baseline than Phase 12. The paper distinguishes schema 1 and schema 2; it does not attribute Phase 13 contextual enrichment costs to Phase 12.
11. **The independent semantic/BM25 reuse is not implemented.** The Phase 12 compatibility object has distinct semantic and BM25 fields and tests, but one complete bundle is built/loaded per identity. The paper reports the limitation rather than treating the prompt's “where practical” as full independent reuse.
12. **Retrospective status.** Paper 03 is published after Paper 04. Its numeric identifier fills the Phase 12 position; it is not evidence of earlier publication. The paper's header, register entry and section 27 state this explicitly.

### 28.3 Verification performed

- **Historical isolated worktree.** A detached worktree at `bdc0bf2` (outside the current checkout) was used with a separate target directory and the current local model cache. The worktree's final code state was clean. The current Phase 13/13A application code, schema, defaults and historical artifacts were not reverted or modified.
- **Tests.** The focused Phase 12 tests (11 persistence, 4 fingerprint, 1 chunking-parity) passed. The full historical suite passed **58 tests** after building the generated synthetic indexes. `cargo fmt --check` and Clippy with `-D warnings` passed in the historical worktree.
- **Benchmark and demonstration.** The isolated `evaluate_persistence` harness ran with `tested_git_revision: bdc0bf2...` and `git_worktree_dirty: false`, produced the public index ID `6af5e8bf...`, and completed the stale/corrupt/cache-only paths. The standalone `persistence_demo` completed its fresh/load/stale/cache-only/rebuild sequence. The public `profile_chunking` and heading-hash commands ran. The committed artifact's public numbers remain the paper's reported values; the rerun's timings differ as recorded in section 28.2.
- **Charts.** `generate_persistence_charts.py` regenerated all seven SVG figures from the committed artifact and historical data. The SVGs were rendered and visually checked for label overlap, layout, legends and branch paths; the lifecycle diagram and retrieval matrix were corrected after visual inspection. The Paper 04 chart files were not overwritten.
- **Links and privacy.** The paper's relative Markdown links were checked against the repository. The private data search found no private query text, private filenames, private relative paths or absolute source paths added by this paper or its chart data. The paper uses only sanitized PRIVATE-Q001–PRIVATE-Q006 labels, counts, signatures, identifiers and aggregate timings/storage/memory. The private acceptance remains non-public and non-reproducible without authorized access.
- **Current application.** The Phase 12A changes are documentation, charts, chart data and the preserved prompt. No current Phase 13/13A application code, schema, retrieval behavior, chunking/context/tail defaults, labels or historical artifacts were changed. The running application was not restarted or replaced by this phase. The current Phase 13/13A Rust suite also passed all 71 tests after the documentation changes, confirming the preservation check; that is not a Phase 12 measurement. The historical worktree is temporary evidence; it does not alter the current working tree.
- **Scope.** No push was performed and no Phase 14 was started. The Phase 13/13A white papers, benchmark artifacts and links are preserved. The Phase 12A white paper is a retrospective publication released after Paper 04, not a claim of earlier publication.

### 28.4 Remaining questions

The paper leaves these as open questions rather than answered claims:

- What is the actual query latency (semantic, BM25, hybrid and identifier) for a loaded Phase 12 cache versus a fresh build, and how does it compare with the startup saving?
- Does the chunking optimization hold for other tokenizers and for non-Markdown collections?
- Can incremental document-level indexing or independent semantic/BM25 reuse be implemented safely, including global BM25 statistics and partial-bundle validation?
- What is the right eviction, retention and compression policy for a 10–12× storage factor?
- How should reader leases, Windows pointer replacement and concurrent publication be handled in a multi-process deployment?
- Does the private acceptance generalize to a larger, independently labeled collection and to user task performance?
- Do the Phase 13 context/tail changes alter these performance and correctness conclusions? (Phase 13 has its own evidence and is not evaluated here.)
- What are the memory and storage behaviors under long-running queries, many collections or multi-tenant use? Phase 12's 20-query and single-collection measurements cannot answer those.

These questions are not implemented in this Phase 12A publication. No Phase 14 was created.
