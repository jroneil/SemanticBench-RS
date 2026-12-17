# Beyond Full Rebuilds: Incremental Indexing, Computational Reuse and Retrieval Correctness in Local Information Retrieval

## A Reproducible Experimental Study Using Rust, Hugging Face and Candle

**Author:** Joe ONeil  
**Project:** SemanticBench-RS  
**Publication date:** December 16, 2026  
**Paper version:** 1.0  
**Paper number:** 05  
**Status:** Technical white paper — Phase 14A  
**Implementation revision:** `400dd96a938a706e64b30d5742788acdba23451f`  
**Benchmark tested revision:** `400dd96a938a706e64b30d5742788acdba23451f` (`git_worktree_dirty: false`)  
**Phase 14 starting revision:** `45be81b7ab572656371116843d3e798c8c8df472`  
**Phase 14 implementation revision:** `400dd96a938a706e64b30d5742788acdba23451f`  
**Phase 14 final documentation revision:** `7f44f29e22a5e07efaadd594618a2113e09e01fa`  
**Phase 14A starting revision:** `f96a7baa120fca62756ef5ab80dc626c6700ed95`  
**Repository:** [https://github.com/jroneil/SemanticBench-RS](https://github.com/jroneil/SemanticBench-RS)  
**Benchmark artifact:** [benchmarks/chapter-14-incremental-indexing.json](../../benchmarks/chapter-14-incremental-indexing.json)  
**Public dataset:** [datasets/incremental-indexing](../../datasets/incremental-indexing/README.md)  
**Companion implementation guide:** [docs/14-incremental-document-indexing.md](../14-incremental-document-indexing.md)  
**Related tutorial chapters:** [Chapter 11](../../tutorial/11-heading-aware-chunking.md), [Chapter 12](../../tutorial/12-persistent-directory-indexes-and-performance.md), [Chapter 13](../../tutorial/13-contextual-passage-enrichment.md), [Chapter 14](../../tutorial/14-incremental-document-indexing.md)  
**Reproducibility:** [Section 24](#24-reproducibility) and [docs/RUN-AND-TEST.md](../RUN-AND-TEST.md)  
**White paper register:** [docs/whitepapers/README.md](README.md)  
**Keywords:** incremental indexing, computational reuse, embedding reuse, retrieval correctness, BM25, persistence, source fingerprints, provenance, Rust, Candle

## Abstract

Repeated full rebuilds of a local semantic index pay for neural embedding inference on every document, including documents that did not change. SemanticBench-RS Phase 14 adds document-level incremental indexing on top of its validated schema-3 directory index. The implementation combines path-derived document identity, independent SHA-256 content fingerprints, conservative unique-content rename detection, full processing-configuration compatibility checks, validated passage and embedding reuse, complete BM25 reconstruction, final source revalidation and atomic publication. It reuses **existing neural computations only when the effective semantic input and compatibility identity still match**, and otherwise regenerates or falls back to a complete rebuild.

This paper evaluates the committed clean Phase 14 benchmark: 15 scenarios over a 20-document public fixture and a deterministic 100-document generated collection, each compared with an independent complete rebuild of the same current source and configuration. Incremental requests reused 63/63 embeddings for no source change, 63/64 for one added document, 60/64 for one modified document and 99/101 at 1% modification. At 50% modification the 100-document collection reused 50/150 embeddings and the measured speedup fell to 1.41×; at 100% modification the incremental request reused none and the committed clean run was slightly slower than the complete rebuild (0.96×); a Phase 14A verification rerun at the same code state found the ordering reversed (1.08×), showing how close this point is to parity. Measured speedups for small-change workloads on the two collections ranged from 3.63× to 7.71×, with the no-change compatible load at 7.86× and the 1% generated case at 7.45×. Incompatible-configuration and corrupt-cache fallbacks were 0.92× and 0.91× in the clean run (0.99× and 0.94× in the verification rerun): safe fallback costs more than a direct complete request, but preserves correctness.

All 15 scenarios reported equal index IDs, document and passage membership, provenance, semantic and (where context was enabled) BM25 inputs, and equal semantic, BM25, hybrid and exact-identifier query results. The maximum observed embedding difference was `1.1269 × 10⁻⁷` against a configured tolerance of `10⁻⁵`; structural and string comparisons were exact. Storage grew because old source-identity entries remain: the 181,850-byte base index has a 6,362-byte catalog; the 100-document complete index is 359,874 bytes with a 29,995-byte catalog; the S1 incremental cache is 367,327 bytes versus a 185,143-byte complete entry, and the S11 cache is 962,433 versus 604,823 bytes. The model is unchanged and no model-specific optimization or retraining is involved. The evidence supports tested retrieval parity and measured computational reuse for these small generated and authored workloads; it does not establish universal speedups, a general crossover threshold, production-scale performance or better search relevance.

## 1. Introduction

A document collection is not a static corpus. Manufacturing procedures are revised, inspection instructions are added, obsolete policies are removed, documents are renamed during reorganization, technical documentation is expanded and knowledge repositories receive regular updates. When one source file changes, a conventional full-rebuild design reads the complete source tree, chunks every document, runs the embedding model for every passage, reconstructs every index and publishes a new generation. Most of the source, most of the passages and most of the embeddings may be identical to the previous generation.

Initial index construction does the expensive work once. A compatible persisted index can be loaded on a later startup, avoiding document embedding and index construction; Phase 12 studied that warm-start path. A **complete rebuild** deliberately discards a usable previous generation and repeats all of that work, for example after an explicit rebuild, an incompatible configuration or a corrupt candidate. An **incremental update** reads the previous state, identifies which documents changed, reuses compatible work, regenerates the affected work and publishes a new complete generation that is equivalent to rebuild correctness. Query-time retrieval remains a separate cost: it embeds the query and runs semantic, lexical and hybrid ranking; neither persistence nor incremental indexing removes query inference.

Rebuilding every embedding after a small source change is computationally inefficient when the embedding model is the dominant stage. Phase 14 therefore treats embedding reuse as a correctness-sensitive optimization rather than a cache trick. It must answer three questions before a stored vector is reused: is the document logically the same work, is the effective semantic input identical, and is the persisted processing state compatible? A wrong reuse could silently return a vector for old text, for a different title context, for another model revision or for a differently chunked passage. The implementation prefers a complete rebuild over an uncertain reuse.

This paper is the Phase 14A research study of that implementation. The earlier SemanticBench-RS papers established numerical inference parity, document-structure effects, validated index persistence and cost, and contextual passage enrichment. Phase 14 asks a different question: **can deterministic software engineering avoid repeated neural inference while preserving the retrieval result, provenance and integrity of the complete-rebuild baseline?** It is a research documentation phase; it does not change application behavior, retrieval algorithms, persistence, defaults, labels or historical benchmark artifacts.

## 2. Research questions

| ID | Research question | Primary evidence |
|---|---|---|
| RQ1 | Can local semantic indexes be updated without repeating inference for unchanged documents? | Sections 5, 8, 15 and 21; S0-S5 and S6-S11 |
| RQ2 | Under what conditions can existing embeddings safely be reused? | Section 8; compatibility checks and the 12 incremental tests |
| RQ3 | Does incremental indexing preserve the retrieval results of an independent complete rebuild? | Section 18; `correctness.all_equal` for every scenario |
| RQ4 | How does the percentage of modified documents affect computational reuse and execution time? | Sections 16 and 17; S6-S11 |
| RQ5 | What happens when documents are added, deleted, renamed or modified? | Sections 7, 15 and 18; S1-S5, S6-S11 and C1 |
| RQ6 | How do contextual enrichment and document provenance affect embedding reuse? | Sections 6-8 and 18; S4, S12, C1 and the rename/context tests |
| RQ7 | Why must BM25 collection statistics be reconstructed when the collection changes? | Section 9; full BM25 reconstruction and the illustrative term example |
| RQ8 | What storage and validation costs accompany incremental indexing? | Sections 12, 19 and 20; serialized sizes and candidate checks |
| RQ9 | Under what measured conditions does incremental indexing become less advantageous than a complete rebuild? | Sections 17, 19 and 20; S11, S12 and S13 |
| RQ10 | How can incompatible, corrupt or changing source state be handled without publishing an invalid index? | Sections 12 and 19; fallback, rejection tests and source revalidation |

The answers are conditional by design. The measured improvements are real for the tested workloads, but they are not a promise about other models, hardware, source trees or change distributions.

## 3. Technical background

### 3.1 Embedding models and transformer inference

A pretrained embedding model maps text to a fixed-dimensional vector. SemanticBench-RS uses `sentence-transformers/all-MiniLM-L6-v2` at the pinned revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`. The model is a BERT-family transformer; tokenization produces token IDs and an attention mask, the transformer produces contextual token states, mean pooling reduces the states to one vector and L2 normalization produces a 384-dimensional unit vector. Only the transformer forward pass executes learned model weights. Tokenization, masking, pooling, normalization and similarity are deterministic software operations.

The same model and tokenizer produce document-passage and query embeddings. The query and document sides must use the same revision, pooling, normalization and truncation behavior for their similarity to be meaningful. The repository's Python and Rust parity work addresses that correspondence; it does not establish retrieval quality or operational correctness.

### 3.2 Semantic, lexical and hybrid retrieval

Semantic retrieval ranks passages by cosine similarity between the normalized query vector and stored passage vectors. Because both vectors are L2-normalized, cosine similarity is the dot product; it is a geometric ranking score, not a probability. BM25 is a bag-of-words scoring function with term frequency, inverse document frequency and length normalization; it uses its own lexical tokenization. Hybrid retrieval combines semantic and BM25 ranks with reciprocal-rank fusion (`k = 60`) and applies an exact identifier constraint read from source document IDs, titles and original passage text. Hybrid rank fusion does not turn two incomparable raw scores into a calibrated probability.

### 3.3 Chunking, persistence and source identity

A source document is normally larger than a useful retrieval unit. Chunking creates passages, and heading-aware chunking records section headings, parent heading paths and line ranges so a result can be traced to its source. Contextual enrichment can prepend deterministic headings to the semantic or BM25 retrieval input while retaining the original source passage; the two channels can have different policies and token budgets. The Appendix of Phase 13 records those trade-offs, including context costs and context-only identifier behavior.

Persistence stores a complete generation inside a content-addressed entry: documents, passages, embeddings, BM25 structures, a manifest and, since schema 3, a document catalog and build-operation metadata. A manifest records file sizes and checksums; a current pointer names the selected generation. "Content-addressed" here means that the index identity is derived from a compatibility object containing the source identity and processing configuration, and file integrity is checked by SHA-256. The source tree remains authoritative: a cache is a derived artifact, not a second authoring store.

### 3.4 Content fingerprints, invalidation and deterministic processing

A **content fingerprint** is a hash of normalized document text. SHA-256 is collision-resistant for this purpose and is treated as a document-content identity, not as a security signature for untrusted adversaries. A **document ID** is derived from the normalized relative path. The two identities answer different questions: *which file is this?* and *what content does it contain?* A rename changes the path-derived ID without necessarily changing the content hash; two copies of the same text keep distinct IDs and provenance.

**Cache invalidation** is the process of deciding that a stored result cannot safely be reused. In this project, invalidation can be caused by a schema change, a model or tokenizer revision, a chunking or context change, a tail-balancing change, a passage-transform change, a BM25 configuration change, a missing catalog or a changed document. Invalid data is rejected rather than guessed. Conservative invalidation may do extra work, but it protects retrieval correctness. **Deterministic data processing** means the source normalization, identity, passage construction, change plan, validation and publication order are reproducible from inputs and configuration; the embedding network is the bounded learned stage.

### 3.5 Why inference costs more than fingerprints in the tested application

Hashing a few hundred bytes, comparing a catalog and planning document changes are small operations in the measured application. Generating a transformer embedding for each passage requires model execution over a token window and is the dominant library stage in the complete rebuild. The exact relative cost depends on hardware, model size, batch behavior, source size, passage count, cache state, concurrency and whether the model is already loaded. This paper measures timing only on the recorded CPU and model; it does not generalize the ratio to every information-retrieval deployment. The optimization boundary is therefore useful but not universal.

The complete-rebuild and incremental pipelines are distinguished in Figure 05-1. Only `Embed all passages` in the complete lane and the generate portion of `Reuse / regenerate` in the incremental lane require neural inference. Source loading, fingerprinting, change planning, provenance, validation, BM25 construction and publication are deterministic.

## 4. The complete-rebuild baseline

The complete rebuild is the reference implementation for correctness. It deliberately starts from the current source and an empty cache. Its actual stage order, verified in [`backend/src/directory_index.rs`](../../backend/src/directory_index.rs), is:

| Stage | Operation | Neural inference? |
|---:|---|---|
| 1 | Discover included source files; read and normalize text; compute source bytes | No |
| 2 | Compute the source fingerprint; build the document corpus | No |
| 3 | Load the pinned tokenizer and embedding model | Model load only |
| 4 | Construct passages with heading or fixed chunking, optional tail balancing and configured context | No |
| 5 | Embed every passage's effective semantic input | **Yes** |
| 6 | Assemble the semantic index, documents, passages and provenance | No |
| 7 | Build BM25 over the same semantic-passage collection and hybrid structures | No |
| 8 | Serialize candidate documents, passages, embeddings, catalog, BM25 and manifest into `.build-*` | No |
| 9 | Reload and validate the candidate; re-read the live source immediately before publication | No |
| 10 | Rename the candidate into a generation, write the current pointer and clean superseded generations | No |

When no reusable state is available, stages 4 and 5 must run for every passage; the model load in stage 3 and the complete BM25 construction in stage 7 also run. The complete rebuild carries no `previous_index_id`, no change counts and no embedding-reuse counts; its operation is recorded as `full`. It still revalidates the source before publishing, because a source mutation during processing invalidates even a full candidate.

The complete baseline is compared with the incremental candidate at the same current source and configuration. Each benchmark scenario runs a complete rebuild into one temporary cache and an incremental request into a copy of the base schema-3 cache. The two paths use the same source root, model, tokenizer and processing configuration. The source is read and fingerprinted by both paths; both paths revalidate the live source before publication.

## 5. Incremental indexing architecture

The incremental pipeline adds a document catalog and a change plan in front of the complete rebuild's passage, embedding, BM25 and publication stages. Its order, verified in [`backend/src/directory_index.rs`](../../backend/src/directory_index.rs) and [`backend/src/incremental.rs`](../../backend/src/incremental.rs), is:

1. Discover, read, normalize and fingerprint the current source.
2. Check the exact-compatible cache; a compatible exact entry is loaded without rebuilding.
3. In explicit `incremental` mode, locate a previous schema-3 directory index with matching non-source processing compatibility.
4. Plan document changes against the previous catalog: unchanged, added, modified, deleted, renamed and fallback classification.
5. Reuse unchanged document passage objects and vectors; regenerate modified and added documents; treat deletions by omission; regenerate renamed passage IDs and provenance and, where the effective semantic input is identical, reuse the old embedding.
6. Embed only passages whose stored vector cannot be reused or was not present.
7. Reconstruct the complete semantic passage collection and the complete BM25 index from the current collection.
8. Rebuild hybrid structures; validate the candidate; re-read the source; publish atomically.
9. Record a persisted build operation with change counts, reuse counts, fallback reason, duration and source-revalidation state.

![Figure 05-1. Complete rebuild versus incremental update: where the model runs](charts/fig-05-1-rebuild-vs-incremental.svg)

The previous-index lookup is conservative. The non-source compatibility fields must match: model, revision, tokenizer, dimensions, pooling, normalization, token window, chunking strategy/limit/overlap, chunking algorithm, tail balancing, semantic/BM25 context, passage-transform version, BM25 configuration, schema version and catalog preparation version. A source fingerprint difference is expected and is the reason to plan an update; it is not by itself a reason to fall back. A **document-level** implementation is used for modified documents: a changed document regenerates all of its passages and embeddings. Passage-level reuse inside a modified document is not implemented. A rename is treated separately because the content hash is unchanged but the path-derived document ID and provenance are new.

The planner does not run the embedding model. The CLI `index plan` loads source and a previous persisted index, checks compatibility, computes the plan and prints JSON; it does not acquire the build lock, load the model or publish a generation. The incremental runtime may still fall back to a full build when no reusable schema-3 candidate exists, when the configuration is incompatible or when the previous candidate is corrupt. Fallback is recorded and is not silently presented as reuse.

## 6. Document identity and content identity

Document identity and content identity are deliberately separate:

- The **document ID** is derived from the normalized relative path. It names the source file in the collection and defines the document's provenance.
- The **content fingerprint** is SHA-256 over the normalized source text. It names the text content independent of where the file lives.
- **Passage IDs** are `document-id:ordinal`; they combine document identity with a current ordinal. A rename or a change in passage count therefore creates new passage IDs even when the underline text is the same.
- **Source provenance** includes the relative path, title, filename, extension, byte size, line ranges and optional section/heading metadata.
- **Semantic input identity** is the actual input recorded for the embedding: the original passage text or the deterministic heading-context prefix selected by the semantic context policy.

The public fixture contains two distinct files with identical text: `quality/calibration.md` and `quality/calibration-copy.md`. They share a content SHA-256 but have different document IDs, different relative paths and different provenance. A planner that merged them by content hash would lose source identity and could return the wrong file. The Phase 14 catalog stores both entries. A rename involving this duplicate content is intentionally ambiguous: the content hash occurs more than once, so the planner uses delete-and-add rather than inventing a one-to-one rename relationship.

The catalog stores per-document IDs, paths, titles, filenames, extensions, sizes, `sha256:` fingerprints and passage counts. It stores no source text and no vectors. Source text remains in `documents.json`, passage text remains in the passage records, vectors remain in `embeddings.bin`, and the catalog is covered by the manifest file record and checksum. This keeps one copy of the content and makes the catalog a small metadata layer.

## 7. Change classification

The planner classifies current and previous documents deterministically. Figure 05-2 shows the decision tree; the classes and their effects are summarized below.

| Classification | Actual test | Passages | Embeddings | Identity and provenance |
|---|---|---|---|---|
| **Unchanged** | Same path-derived ID; content SHA-256, title, relative path and size unchanged | Reuse previous passage objects | Reuse previous vectors | Same document ID and provenance |
| **Added** | No previous document with that ID and no safe unique-content rename match | Generate all passages | Generate all embeddings | New document ID and provenance |
| **Modified** | Same document ID but content, title, path or size changed | Regenerate all passages of that document | Regenerate all affected embeddings | Same document ID; updated provenance |
| **Deleted** | Previous document ID absent from current corpus | Remove its passages from the current collection | Remove its vectors; existing other vectors remain candidates | Removed from membership |
| **Renamed** | Content SHA-256 occurs exactly once in each catalog; path-derived ID changed and old ID is absent | Regenerate passage objects with new IDs and metadata | Reuse an old vector only when the effective semantic input is identical and valid | New document ID and provenance; old entry is consumed |
| **Ambiguous duplicate** | Content occurs more than once in either catalog | Conservative delete-and-add | Regenerate for the new identity | No inferred rename relationship |
| **Incompatible/fallback** | No compatible schema-3 previous index for the current processing configuration | Regenerate all current passages | No reuse | Current documents are represented in the fallback count; previous documents are marked incompatible |

![Figure 05-2. Document change classification and reuse decisions](charts/fig-05-2-change-classification.svg)

The fallback class is not an ordinary one-to-one document mapping. Its plan records `added: current_documents` and `incompatible: previous_documents`; it is a conservative statement that no reuse can be granted. S12 demonstrates the effect: one source modification, combined with a tail/context configuration change, made the baseline previous index incompatible, and the plan reported 20 changed/fallback documents and zero reusable embeddings. The table's "changed" count for S12 is therefore 20 fallback classifications, not 20 source files edited.

S4 shows the distinction between renamed passage objects and reused embeddings. The renamed document's four passages receive new IDs and provenance, so the passage count is 59 reused plus 4 generated, but the content is unchanged and the effective semantic input is identical; all 63 embeddings are reused. S5, the mixed scenario, reports 17 unchanged, one added, one modified, one deleted and one renamed document; it reused 53 passages and 57 embeddings out of 62. The difference between 53 reused passages and 57 reused embeddings is the renamed document's four regenerated passage objects whose vectors could still be reused.

## 8. Safe embedding reuse

An existing embedding is reused only after compatibility and semantic-input checks. The implementation checks the following conditions, verified against [`backend/src/directory_index.rs`](../../backend/src/directory_index.rs):

| Condition | What is checked |
|---|---|
| Persistence schema | Current schema is 3; previous index must carry a document catalog and build-operation metadata |
| Document preparation | `phase14-document-catalog-v1` and catalog format version |
| Model | Model ID, revision, tokenizer identity, embedding dimensions, pooling, normalization and maximum token window |
| Chunking | Strategy, token limit, overlap and chunking-algorithm version |
| Tail balancing | Enabled flag and minimum tail-token setting |
| Context | Semantic policy and budget; BM25 policy and budget |
| Passage transform | `phase13-tail-balancing-context-v1` and related transform identity |
| BM25 | BM25 format, tokenizer and `k1`/`b` parameters |
| Document class | Unchanged, or a unique-content rename; added/modified documents are regenerated |
| Semantic input | The effective semantic input string must match for a rename; unchanged passages are compared through their stored passage identity |
| Vector integrity | Dimension 384, all finite values and L2 norm within `1e-5` of 1.0 |

The model/tokenizer, chunking and context conditions are enforced by the compatibility identity; the index ID is derived (SHA-256) from that object. A source fingerprint difference is allowed because it triggers the update plan, but any non-source compatibility difference causes a fallback. A rename is the only case where the document identity changes while content identity may be unchanged; the implementation still regenerates passage objects, then reuses an embedding only if the actual semantic input is identical and the old vector passes the integrity check. It does not reuse a vector merely because the source content hash matches.

Two tests make the boundary concrete. `renamed_document_with_changed_context_title_does_not_reuse_embeddings` verifies that a renamed document under a title-context policy does not reuse embeddings when the new title changes the effective semantic input. `tail_context_model_and_tokenizer_changes_prevent_incremental_reuse` verifies that model, tokenizer, tail-balancing and contextual configuration changes prevent reuse. S4 provides the positive public case: the fixture has no semantic title context, the content is unchanged, the semantic input remains the source passage text, and all 63 of 63 embeddings are reused while four passage objects are regenerated. A source-text match alone would not have been sufficient; the semantic input and configuration checks are the safety argument.

The operation counts reused, generated and removed embeddings separately. For S1, one addition reused 63/64; for S2, one modification reused 60/64; for S3, one deletion reused 60/60 of the remaining collection; for S4, the rename reused 63/63; for S5, mixed changes reused 57/62. The plan's conservative `reusable_embeddings` count is based on unchanged documents; a unique-content rename may increase actual reuse after the semantic-input check. This is why the paper reports the operation's actual counts rather than treating the plan's lower bound as the result.

The model is not changed, retrained or replaced. The reuse decision is software logic around an unchanged neural component. No arbitrary embeddings are reused across models, incompatible configurations or uncertain semantic inputs.

## 9. BM25 and global collection statistics

BM25 is not a set of independent per-passage vectors. Its score depends on collection-wide statistics. In the implemented formula, with query term `t`, passage `D`, passage length `|D|`, average length `avgdl`, collection size `N` and document frequency `df(t)`:

```text
score(D, Q) = Σ_t IDF(t) · (f(t, D) · (k1 + 1)) /
              (f(t, D) + k1 · (1 - b + b · |D| / avgdl))
IDF(t) = ln(1 + (N - df(t) + 0.5) / (df(t) + 0.5))
```

The implementation uses `k1 = 1.2`, `b = 0.75`. Adding or deleting a document changes `N`, `df(t)` for terms it contains and `avgdl`; even adding a document that does not contain the term can change `N` and `avgdl`. An otherwise unchanged passage therefore can receive a different BM25 score after the collection changes. The benchmark's BM25 ranking parity is a genuine test of this effect because it compares the full current collection, not a stale lexical index.

A small illustrative example, **not a measured result**, shows the direction. Suppose a two-passage collection has term `receiving` in one passage, so `N = 2`, `df = 1`. Adding a third passage that contains `receiving` gives `N = 3`, `df = 2`. The IDF for that term changes from `ln(1 + (2 - 1 + 0.5) / (1 + 0.5)) = ln(2.0) ≈ 0.693` to `ln(1 + (3 - 2 + 0.5) / (2 + 0.5)) = ln(1.6) ≈ 0.470`; the unchanged passage also sees a different `avgdl`. The repeated term's contribution falls despite the passage itself not changing. This explains why a lexical index cannot be patched by simply updating the changed document's own postings.

**Phase 14 implements incremental semantic embedding reuse, not a fully incremental BM25 indexing algorithm.** It rebuilds BM25 from the complete current passage collection. BM25 reconstruction is measured separately; it is generally much smaller than embedding generation in these experiments (roughly sub-millisecond to low-millisecond on the 20-document fixture and low-millisecond on the 100-document collection), but it is part of the global work that remains and contributes to the high-change crossover. The lexical rebuild is a correctness decision: a partial lexical updater would need exact document-frequency, inverse-document-frequency, collection-size and average-length maintenance and extensive differential tests. Hybrid retrieval uses the reconstructed BM25 and semantic collections; its exact identifier map remains source-only and unchanged.

## 10. Persistence schema evolution

The persistence progression is:

| Persistence element | Phase 12 | Phase 13 | Phase 14 |
|---|---|---|---|
| Directory index schema | 1 | 2 | **3** |
| Semantic format | 2 | 2 | 2 |
| Embedding/BM25 file formats | 1 | 1 | 1 |
| Document catalog (`document_catalog.json`) | No | No | **Yes** |
| Build-operation metadata in manifest | No | No | **Yes** |
| Contextual metadata in passage records | No | Yes | Yes |
| Incremental reuse source | No | No | **Schema 3 with catalog** |
| Schema 2 readable | — | Yes | Yes, but not for incremental reuse |

Schema 3 adds a document catalog with per-document identity, content SHA-256, path, title, size and passage count; a manifest file record and checksum for the catalog; and a manifest `build_operation` record containing mode, previous index/source identity, fallback reason, change counts, passage/embedding reuse counts, duration and source-revalidation state. It does not change the semantic format, embedding file format or BM25 file format. The schema-2 index remains readable for normal startup and `cache-only`, but it has no catalog and is never accepted as incremental reuse evidence. The implementation does not automatically migrate a schema-2 entry; a schema-3 rebuild or update is required.

Readable persistence and reusable persistence are different guarantees. A schema-2 index can satisfy a normal load because its documents, passages, embeddings and BM25 are valid for its compatibility state. An incremental update needs the catalog to know which documents and passages are still the same work. This is why the operator sees a load on a legacy schema-2 index and a fallback when incremental reuse is requested. The behavior is verified by `legacy_schema_2_index_loads_but_incremental_reuse_requires_schema_3`.

Old source-identity entries remain on disk after a publish. The cache includes both the old base entry and the new entry; the new entry carries operation metadata and may be slightly larger than an independent complete-rebuild entry. There is no automatic eviction, quota or compaction. This is a real storage cost, discussed in Section 20.

## 11. Operational modes and read-only planning

`DIRECTORY_INDEX_MODE` selects directory-index behavior. The actual supported values, verified in [`backend/src/directory_index.rs`](../../backend/src/directory_index.rs), are:

| Mode | Behavior |
|---|---|
| `auto` | Load an exact compatible, validated directory index; otherwise build a complete index. **`auto` does not perform document-level incremental reuse.** A same-source legacy schema-2 index can still load. |
| `rebuild` | Ignore a compatible cache and build a complete generation. |
| `cache-only` | Load an exact compatible validated index; refuse to build when none exists. |
| `incremental` | Explicitly request incremental indexing. Load an exact usable entry if present; otherwise find a compatible previous schema-3 index and plan/reuse, or fall back to a complete build with a recorded reason. |

`index plan` is the read-only planning CLI. It loads the current source and a previous persisted index, checks compatibility and prints a plan. It does not acquire a build lock, load the embedding model or publish. `index inspect` reports entry metadata; `index rebuild` requires directory mode. The normal `DIRECTORY_INDEX_MODE=auto` behavior is deliberately not changed to incremental by this work. A reader who wants reuse must request the explicit mode.

```bash
export DOCUMENT_SOURCE=directory
export DOCUMENT_ROOT="$PWD/datasets/incremental-indexing/source"
export DATASET_NAME=incremental-indexing-v1
export DIRECTORY_INDEX_DIR=/tmp/phase14a-cache
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --bin semanticbench -- index rebuild
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --bin semanticbench -- index plan
DIRECTORY_INDEX_MODE=incremental PORT=18080 \
  cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --bin semanticbench
```

Planning before expensive computation is useful because it makes compatibility, source state and change counts inspectable without model loading or a write. It also lets an operator see a likely fallback before paying for a build. It is not a reservation or a lock; the plan can become stale if the source changes before the real update. S0 demonstrates the no-change path: an exact compatible entry is loaded and the source is recomputed as unchanged; no new embedding or publication is required. The S0 timing in this paper is therefore a **compatible-load plus no-change-planning** measurement, not an incremental-update speedup.

## 12. Candidate validation and publication safety

Publication preserves the Phase 12 lifecycle. A candidate is written into a temporary `.build-*` directory, serialized with its manifest and catalog, reloaded and validated, held against a final live-source reread, then renamed into a generation and attached to a new current pointer. The path is shown in Figure 05-7.

![Figure 05-7. Candidate validation and publication lifecycle](charts/fig-05-7-validation-lifecycle.svg)

The operations are:

1. Generate a new candidate directory name with time and process identifiers.
2. Write documents, passages, embeddings, BM25, manifest, document catalog and build-operation metadata.
3. Reload the candidate with the same loader used for a persisted index; verify pointer/manifest identity, file records, checksums, schema/format versions, document and passage counts, provenance, dimensions and finite-normalized vectors.
4. Re-read the live included source and compare its fingerprint with the snapshot used to build.
5. If validation and revalidation pass, rename the candidate into its generation, write the current pointer atomically and clean superseded generations.
6. If any check fails, remove the candidate and keep the previous current pointer and generation.

The previous current pointer remains the last valid generation on failure. A detected source mutation discards the candidate. The source-mutation test, `source_mutation_during_processing_rejects_publication_and_preserves_current`, exercises that path. The benchmark's S13 corrupts an `embeddings.bin` file; the loader rejects it with the recorded reason `persisted index file 'embeddings.bin' has an unexpected size` and falls back. The S12 incompatible-configuration scenario executes the fallback path with no embedding reuse. Both fallbacks finished with the same correctness results as their independent complete rebuilds.

This is **not** filesystem snapshot isolation. Source revalidation is a final reread immediately before publication; it detects mutations it observes. There remains a small race between that reread and the pointer write, the source is not locked and external filesystem changes can occur after the check. There is no watcher, no reader lease and no distributed publication protocol. The build lock and abandoned-artifact cleanup are the existing Phase 12 safeguards, not a transactional snapshot. The implementation claims detected mutation rejection and atomic pointer selection, not that every possible filesystem race is eliminated.

## 13. Experimental methodology

The committed clean benchmark is `benchmarks/chapter-14-incremental-indexing.json`, tested at `400dd96a938a706e64b30d5742788acdba23451f` with `git_worktree_dirty: false`. The public fixture is [`datasets/incremental-indexing`](../../datasets/incremental-indexing/README.md): 20 frozen fictional Markdown documents, 63 baseline heading-128/0 passages, eight labeled queries, expected catalogs/passages and exact mutations. The 100-document generated collection has a deterministic 100-document baseline and six queries; its modification scenarios are generated by the harness. The harness reads the current source and a previous schema-3 cache, runs the incremental request, and separately runs a complete rebuild with an empty cache. Both paths use the same source root, model, tokenizer and processing configuration.

| Element | Recorded value |
|---|---|
| Tested model | `sentence-transformers/all-MiniLM-L6-v2` |
| Model revision | `1110a243fdf4706b3f48f1d95db1a4f5529b4d41` |
| Tokenizer | Pinned model tokenizer (BERT WordPiece) |
| Dimensions / pooling / normalization | 384 / mean / L2 |
| Model token window | 256 (254 content budget) |
| Chunking baseline | heading-aware, 128 tokens, overlap 0 |
| Tail balancing baseline | disabled |
| Semantic/BM25 context baseline | none/none, budget 48 each |
| Operating system / architecture | Linux / x86_64 |
| CPU | Intel Xeon W-2135 at 3.70 GHz; 12 available parallel workers |
| Memory | 129,221,996 KB reported total |
| Toolchain | rustc/cargo 1.100.0 |
| Benchmark process level | in-process library, **not process startup** |
| Repetitions | S0 and S2: three runs; every other scenario: one run |
| Source/cache control | same source; complete uses empty cache, incremental uses a copy of the base schema-3 cache |
| Page cache | not dropped; cold/warm OS effects uncontrolled |
| Private acceptance | not rerun in Phase 14; no private acceptance in this paper |

The harness records timings for source preparation, model load, previous-index load, change planning, passage generation, embedding reuse and generation, semantic index assembly, BM25 construction, hybrid construction, serialization, candidate validation, publication and total library time. The comparative `complete_rebuild.total_ms` and `incremental.total_ms` are the library totals used in this paper; they include source preparation, model load, validation and publication, and they are medians where repetitions exist. They do not measure process start, shell startup, HTTP serving, query latency or a user task.

Correctness is evaluated separately from timing. Structural fields use exact equality; embedding values use an absolute tolerance; semantic scores use `1e-6`; BM25 and hybrid scores use `1e-9`; exact identifier outcomes, index IDs, document/passage membership, source text, provenance and effective inputs are compared as exact values. The complete rebuild and incremental request are required to produce equal query results for the frozen queries, not merely similar timings. The 20-document fixture runs eight queries; the 100-document generated collection runs six. S12 and C1 use the Phase 13 contextual/tail configuration. S12 is an incompatible-metadata test (no alternate model weights were downloaded); S13 is a failure-path test.

The benchmark does not rerun a private development collection acceptance. It contains no private source content, titles, filenames, relative paths, query text or absolute paths. The earlier private acceptance remains a Phase 12/13 historical record and is not evidence for Phase 14 performance. This is an authored, small, deterministic workload designed to isolate reuse and correctness; it is not a production corpus or an independently annotated relevance benchmark.

## 14. Scenario definitions

Table 14-1 gives the complete 15-scenario set. "Changed" is the operation's classification count; for S12 it is the fallback count, not the number of source files edited. "Passages" is the current passage total. "Reused / generated" is the embedding count from the operation. "Full" and "Inc" are median library times in milliseconds. `Samples` is the number of timing samples. Correctness is `all_equal` from the artifact.

**Table 14-1. Complete 15-scenario set.**

| ID | Description | Docs prev→cur | Changed | Passages | Reused / generated | Reuse % | Full ms | Inc ms | Speedup | Samples | Correct |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---|
| S0 | No source changes | 20→20 | 0 | 63 | 63/0 | 100.00 | 779.71 | 99.23 | 7.86× | 3 | true |
| S1 | One document added | 20→21 | 1 | 64 | 63/1 | 98.44 | 855.16 | 195.65 | 4.37× | 1 | true |
| S2 | One document modified | 20→20 | 1 | 64 | 60/4 | 93.75 | 811.12 | 216.06 | 3.75× | 3 | true |
| S3 | One document deleted | 20→19 | 1 | 60 | 60/0 | 100.00 | 792.58 | 102.84 | 7.71× | 1 | true |
| S4 | One document renamed | 20→20 | 1 | 63 | 63/0 | 100.00 | 791.60 | 118.68 | 6.67× | 1 | true |
| S5 | Mixed additions, modification, deletion and rename | 20→20 | 4 | 62 | 57/5 | 91.94 | 874.04 | 240.63 | 3.63× | 1 | true |
| S6 | Approximately 1% modified | 100→100 | 1 | 101 | 99/2 | 98.02 | 1578.13 | 211.91 | 7.45× | 1 | true |
| S7 | Approximately 5% modified | 100→100 | 5 | 105 | 95/10 | 90.48 | 1738.38 | 304.37 | 5.71× | 1 | true |
| S8 | Approximately 10% modified | 100→100 | 10 | 110 | 90/20 | 81.82 | 1763.23 | 453.64 | 3.89× | 1 | true |
| S9 | Approximately 25% modified | 100→100 | 25 | 125 | 75/50 | 60.00 | 1900.93 | 864.81 | 2.20× | 1 | true |
| S10 | Approximately 50% modified | 100→100 | 50 | 150 | 50/100 | 33.33 | 2149.22 | 1527.26 | 1.41× | 1 | true |
| S11 | All documents modified | 100→100 | 100 | 200 | 0/200 | 0.00 | 2738.52 | 2840.75 | 0.96× | 1 | true |
| S12 | Incompatible processing configuration | 20→20 | 20 | 64 | 0/64 | 0.00 | 869.15 | 946.70 | 0.92× | 1 | true |
| S13 | Corrupt previous schema-3 index | 20→20 | 1 | 64 | 0/64 | 0.00 | 805.49 | 882.48 | 0.91× | 1 | true |
| C1 | S2 under the Phase 13 contextual/tail configuration | 20→20 | 1 | 64 | 60/4 | 93.75 | 897.97 | 196.78 | 4.56× | 1 | true |

Notes:

1. S0 is a compatible-load plus no-change-planning measurement. Its persisted operation remains the base `full` operation; it is not a newly published incremental update.
2. S6-S11 are the 100-document generated collection. The generated baseline has one passage per document; the mutation appends a revision that creates a second passage in each modified document. Thus 1% of documents produces 2 new passages/embeddings out of 101; 50% produces 100 out of 150; 100% produces 200 out of 200.
3. S12 combines the S2 source revision with a tail/context configuration change. The resulting classification is a 20-document fallback; the operation is `full` and no embedding is reused.
4. S13 combines an S2 source revision with a corrupt previous `embeddings.bin`. The planner's pre-corruption compatibility plan records 60 reusable embeddings, but the corrupted cache is rejected before reuse, so the actual operation reuses none and generates 64.
5. C1 is the same source revision and contextual/tail configuration as S12, but its previous cache was produced under that configuration, so it can reuse 60 of 64 embeddings.
6. The exact S4 passage behavior is 59 reused plus 4 generated; its 63/0 embedding count is the vector outcome of the unique-content rename.
7. "Samples" is the number of timing samples, not a statistical power claim.

## 15. Experimental performance results

The completion-report table reproduced in the Phase 14 prompt was checked against the committed artifact. Every displayed value matches after rounding to the shown precision; the paper uses the artifact's exact unrounded values for derived statements. The scenario table above is the verified version.

![Figure 05-3. Complete-rebuild and incremental execution time by scenario](charts/fig-05-3-execution-time.svg)

**No-change compatibility (S0).** A compatible load and no-change plan took 99.23 ms versus 779.71 ms for a complete rebuild (7.86×). This is not an update speedup: the operation is a load, not a new index publication. The 99.23 ms includes 85.63 ms of model load, cache lookup, source validation and the minimal no-change planning; the complete rebuild additionally generated 63 embeddings (569.92 ms of embedding generation) and constructed/persisted the index. The meaningful conclusion is that **loading a valid index rather than rebuilding is fast**, not that incremental updates are always 7.86× faster.

**Small fixture changes (S1-S5).** One added document (S1) reused 63/64 embeddings and took 195.65 ms versus 855.16 ms (4.37×); one modified document (S2) regenerated four passages and reused 60/64 (216.06 ms versus 811.12 ms, 3.75×). One deletion (S3) reused all 60 remaining embeddings and took 102.84 ms versus 792.58 ms (7.71×); no new embedding was required, though the complete BM25 was reconstructed. One rename (S4) reused all 63 embeddings while regenerating four passage objects, at 118.68 ms versus 791.60 ms (6.67×). The mixed S5 change reused 57/62 and took 240.63 ms versus 874.04 ms (3.63×).

**Generated modification rates (S6-S11).** On the 100-document generated collection, 1% modified reused 99/101 and took 211.91 ms versus 1,578.13 ms (7.45×); 5% reused 95/105 at 304.37 versus 1,738.38 ms (5.71×); 10% reused 90/110 at 453.64 versus 1,763.23 ms (3.89×); 25% reused 75/125 at 864.81 versus 1,900.93 ms (2.20×); 50% reused 50/150 at 1,527.26 versus 2,149.22 ms (1.41×); and 100% reused 0/200 at 2,840.75 versus 2,738.52 ms (0.96×). The complete rebuild was slightly faster at the 100% modified point in the committed clean artifact; the Phase 14A rerun found the ordering reversed near parity (1.08×). The series is a measured curve, not a smooth fitted law; see Section 17.

**Contextual configuration (C1).** S2 under the Phase 13 contextual/tail configuration reused 60/64 and took 196.78 ms versus 897.97 ms (4.56×). Its complete rebuild is slower than S2's 811.12 ms because contextual metadata increases passage/input construction and persistence work; its incremental 196.78 ms is close to S2's 216.06 ms. Context changes the sizes and costs of the same document-reuse pattern; it is not a new model.

**Fallbacks (S12 and S13).** S12 took 946.70 ms versus 869.15 ms (0.92×); S13 took 882.48 ms versus 805.49 ms (0.91×). The incremental request first probes compatibility/previous state and then performs a complete rebuild, so it does additional work relative to a direct complete request. These are safe-path results, not optimization wins. The S12 complete 869.15 ms and the C1 complete 897.97 ms use the same current source/configuration but are separate single runs; the 3.3% difference is consistent with timing variation and should not be interpreted as a configuration effect. S13's complete 805.49 ms and S2's complete 811.12 ms use the same current baseline source/configuration and differ by 0.7%, likewise run variation.

Measurements from the 20-document fixture and the 100-document generated collection are kept separate. They are different collections, passage distributions and workloads. This paper does not combine them into a single performance multiplier and does not multiply the persistence speedup from Paper 03 by the incremental speedup here.

## 16. Modification rate and computational reuse

The 100-document modification series is the cleanest view of reuse. "Documents modified" is the fraction of source documents changed; "embeddings reused/generated" is the resulting vector count. The difference is important because a modified document can produce more than one passage.

**Table 14-2. Modification rate and embedding reuse.**

| Documents modified | Modified docs | Reused | Generated | Total embeddings | Reuse | Speedup |
|---:|---:|---:|---:|---:|---:|---:|
| 1% | 1 | 99 | 2 | 101 | 98.02% | 7.45× |
| 5% | 5 | 95 | 10 | 105 | 90.48% | 5.71× |
| 10% | 10 | 90 | 20 | 110 | 81.82% | 3.89× |
| 25% | 25 | 75 | 50 | 125 | 60.00% | 2.20× |
| 50% | 50 | 50 | 100 | 150 | 33.33% | 1.41× |
| 100% | 100 | 0 | 200 | 200 | 0.00% | 0.96× |

![Figure 05-5. Embedding reuse versus embedding generation by modification rate](charts/fig-05-5-embedding-reuse.svg)

At 1% document modification, 2 of 101 embeddings were generated, so the embedding-reuse rate is 98.02% rather than 99%. At 50% document modification, 100 of 150 embeddings were generated, so only 33.33% were reused. The modified documents in this workload add a second passage; a document-level implementation regenerates all passages of each modified document, and the generated embedding count therefore exceeds the modified-document count.

Distinguish the quantities:

- **Document reuse** counts source documents classified as unchanged. It is a logical/identity statement.
- **Passage reuse** counts previous passage objects retained. A renamed document can reuse embeddings while regenerating passage objects, so passage reuse can be lower than embedding reuse.
- **Embedding reuse** counts stored vectors copied into the new generation; it is the direct avoided neural inference count.
- **Avoided neural inference** is the model work not performed, not directly the same as elapsed-time reduction.
- **Overall time improvement** includes previous-index loading, validation, planning, embedding generation, complete BM25 reconstruction, serialization, candidate validation and publication.

For S6, 99 of 101 embeddings were reused (98.02%), but the measured speedup was 7.45×, not 98%. The ratio compares total library times, whose fixed and global components remain. The optimization reduces one large stage; it does not remove model load, source preparation, BM25 reconstruction, validation or publication. For S11, 0% reuse means the incremental path still performs full embedding generation plus its own previous-state/planning work. The committed clean artifact had a complete rebuild slightly faster at this point; the Phase 14A rerun was slightly faster in the other direction, as discussed in Section 17.

## 17. Diminishing returns and crossover behavior

![Figure 05-4. Speedup versus percentage of modified documents](charts/fig-05-4-speedup-vs-modification.svg)

The measured speedup on the 100-document series is 7.45×, 5.71×, 3.89×, 2.20×, 1.41× and 0.96× as modification rises from 1% through 5%, 10%, 25%, 50% and 100%. The advantage declines because the reusable embedding fraction falls, while fixed and global costs remain:

- loading and validating the previous state;
- checking compatibility;
- computing and applying the document change plan;
- preserving or regenerating passage/provenance objects;
- reconstructing the complete BM25 and hybrid structures;
- serializing, validating and publishing a new candidate;
- loading the model for the service.

At 50% modification the incremental request remained faster (1.41×). At 100% modification the complete rebuild was slightly faster in the committed clean artifact (0.96×). The **exact crossover threshold was not measured**: the series contains tested points at 50% and 100%, not a continuous sweep. The S11 result is the first tested point where complete rebuilding was faster or equal in that clean artifact, not an exact crossover.

A Phase 14A verification rerun at `f96a7ba` with a dirty documentation worktree measured S11 at 2,817.33 ms complete versus 2,615.69 ms incremental (1.08×), reversing the ordering. This is a single-run timing difference, not a replacement for the clean 400dd96 artifact. It demonstrates that S11 at 100% is near parity and that a single-run ordering near parity should not be turned into a general rule. The exact crossover remains unmeasured for either run. No adaptive rebuild threshold is implemented; the application never decides to skip incremental processing merely because a modification rate is high. That would require a validated policy and evidence beyond this single small generated collection.

The fallback cases (S12/S13) make the same point from another direction: when no reusable state is usable, the incremental request has all the complete-rebuild work plus the cost of discovering that the previous state is unsafe. A complete rebuild can be preferable when little or no reusable state remains. The committed clean artifact measured S12/S13 fallbacks at 0.92×/0.91×; the Phase 14A rerun measured 0.99×/0.94×. The fallback remained slower than a direct complete request in both runs, but the S12 overhead was small in the rerun. The observed S11, S12 and S13 results support the preference for a complete rebuild when reuse is unavailable for these measured conditions; they do not establish a general rule for other models, collections or hardware.

## 18. Retrieval correctness

![Figure 05-9. Retrieval correctness and numerical tolerance summary](charts/fig-05-9-correctness-tolerance.svg)

Every scenario reported `correctness.all_equal: true`. The comparison covers:

**Table 14-3. Retrieval correctness comparison coverage.**

| Check | Comparison rule | Result |
|---|---|---|
| Index IDs | Exact equality of the compatibility-derived index identity | 15/15 equal |
| Document count and catalog membership | Exact count, IDs and membership | 15/15 equal |
| Passage membership and order | Exact document/passage IDs, text and order | 15/15 equal |
| Source text | Exact string | 15/15 equal |
| Provenance metadata | Relative path, title, heading/line/token metadata, context metadata; exact structured comparison | 15/15 equal |
| Semantic and BM25 inputs | Exact effective inputs | 15/15 equal |
| Embedding dimensions | Exact 384 | 15/15 equal |
| Embedding values | Maximum absolute difference ≤ `1e-5` | max `1.1269e-7`; all within tolerance |
| Semantic ranking/scores | Ranking equality; score difference ≤ `1e-6` | 15/15 equal |
| BM25 ranking/scores | Ranking equality; score difference ≤ `1e-9` | 15/15 equal |
| Hybrid ranking/ranker inputs | Ranking, document/passage IDs, fused scores ≤ `1e-9`, semantic/BM25 ranks | 15/15 equal |
| Exact identifiers | Mode, identifiers, found state, message | 15/15 equal |
| Queries | 8 frozen queries for 20-document scenarios; 6 for 100-document scenarios | all checked |

The maximum embedding difference was `1.1269 × 10⁻⁷` (`S3`), against the configured embedding tolerance of `1e-5`. S1, S2 and S5 reported `1.1176 × 10⁻⁷`; other scenarios reported `0.0`. This supports **numerical equality within the configured tolerance**, not byte-identical embeddings. The index files also legitimately differ in generations, timestamps, manifests and build-operation metadata while sharing the same index ID. Structural strings and metadata are compared exactly; vectors are not.

The equal index ID is a strong compatibility statement: the incremental and complete paths produce the same compatibility-derived identity for the same current source and configuration. It does not mean the on-disk generations are identical; build timestamps, generation names and operation metadata are expected to differ. The benchmark's correctness rule is designed to separate those facts.

The result answers RQ3 for the tested scenarios: the incremental result is structurally and numerically equivalent to an independent complete rebuild of the same current source and configuration. It does not establish that either result is relevant to a user, that the labels are complete, that exact identifier retrieval solves every operational identifier case or that a different model or source would behave identically. Retrieval correctness here means **equivalence to the complete-rebuild baseline**, not search relevance or task success.

## 19. Failure handling and conservative fallback

![Figure 05-8. Incompatible and corrupt candidate fallback overhead](charts/fig-05-8-fallback-overhead.svg)

Two of the 15 scenarios deliberately exercise unsafe previous state:

**Table 14-4. Failure-path fallback results.**

| Scenario | Previous state / current condition | Fallback reason | Actual reuse | Full ms | Fallback ms | Relationship |
|---|---|---|---:|---:|---:|---|
| S12 | Compatible-shape baseline index; current source has the S2 revision and the current configuration changes tail/context | No reusable schema-3 previous index for the current processing configuration | 0/64 | 869.15 | 946.70 | 0.92×; 77.54 ms slower |
| S13 | Previous schema-3 index with corrupted `embeddings.bin`; current source has the S2 revision | Persisted index file has an unexpected size | 0/64 | 805.49 | 882.48 | 0.91×; 76.98 ms slower |

The previous state was rejected because reuse would have been semantically or structurally invalid. S12's tail/context changes alter the effective semantic input and processing identity; S13's file has an unexpected size and cannot be trusted. The fallback selection is the complete `full` operation with an explicit `fallback_reason`. The application reports the operation's mode, previous index/source, fallback, change counts, reused/generated counts, duration and source-revalidation state through `last_index_operation`. Diagnostics in the benchmark preserve the specific reason.

The fallback is slower than directly requesting a complete rebuild because the incremental request first probes/loads previous state, discovers the unsafe state and then rebuilds. S12's 77.54 ms and S13's 76.98 ms are measured on this hardware/cache state, not universal constants. S13's pre-corruption plan records 60 reusable embeddings for the S2 revision; the corrupt cache prevents that reuse, so the actual operation generates all 64. This is a deliberate safety choice: rejecting a candidate that might be corrupt is more important than salvaging a potential partial reuse.

The source-mutation test is separate from the two benchmark cases. `source_mutation_during_processing_rejects_publication_and_preserves_current` changes the source while a build is in progress, verifies that the candidate is rejected and checks that the previous current pointer remains valid. The final source reread detects mutations it observes; it is not a filesystem snapshot transaction. The tests also cover corrupt-source-changed candidates, legacy schema-2 loading and fallback, and incompatible-configuration behavior. These negative findings are part of the result: safe incremental indexing must have a clear, observable fallback path.

## 20. Storage overhead and cache growth

The cache is a directory keyed by the compatibility-derived index ID, with a selected generation and a current pointer. Each incremental result retains the previous source-identity entry until an operator removes it. The table gives the selected scenarios; `Complete entry` is the direct complete-rebuild entry size, `Incremental entry` is the new incremental entry, `Total cache` is the measured total after the request and `Retained` is the total minus the new entry. It is derived from the artifact's `cache_bytes` and entry size, not a separate measured field.

**Table 14-5. Persistence storage and cache growth.**

| Scenario | Complete entry (bytes) | Incremental entry (bytes) | Total cache (bytes) | Base entry (bytes) | Retained (bytes) | Catalog (bytes) |
|---|---:|---:|---:|---:|---:|---:|
| S0 | 181,850 | 181,850 | 181,850 | 181,850 | 0 | 6,362 |
| S1 | 185,143 | 185,477 | 367,327 | 181,850 | 181,850 | 6,697 |
| S6 | 359,874 | 360,217 | 717,490 | 357,273 | 357,273 | 29,995 |
| S11 | 604,823 | 605,160 | 962,433 | 357,273 | 357,273 | 29,995 |
| S12 | 232,372 | 232,520 | 414,370 | 181,850 | 181,850 | 6,362 |
| S13 | 184,539 | 184,702 | 269,760 | 181,850 | 85,058 | 6,362 |

![Figure 05-6. Persistence storage and cache growth](charts/fig-05-6-storage-growth.svg)

The 20-document base index is 181,850 bytes and its catalog is 6,362 bytes (318.1 bytes/document). The 100-document complete index is 359,874 bytes and its catalog is 29,995 bytes (299.95 bytes/document). These match the reported expected values: 181,850; 6,362; 359,874; 29,995. The S1 incremental cache is 367,327 bytes versus the 185,143-byte direct complete entry; the S11 cache is 962,433 bytes versus 604,823 bytes. Those also match the reported values.

The retained bytes are the old source-identity generation, not the document catalog. For S1, total 367,327 = base 181,850 + new entry 185,477. For S6, 717,490 = base 357,273 + new entry 360,217. For S11, 962,433 = base 357,273 + new entry 605,160. For S13, the original base was 181,850, but the corrupt copy retained in this scenario is 85,058 bytes; 85,058 + the new entry 184,702 = 269,760. The S13 retained value is derived and should be read as the residual cache bytes, not as a claim that the uncorrupted base was 85,058 bytes. S0 has no new entry and no retained extra generation.

Incremental entries are slightly larger than independent complete entries because they carry operation metadata/manifest differences (S1: 185,477 versus 185,143; S6: 360,217 versus 359,874; S11: 605,160 versus 604,823). The difference is small relative to the retained old generation. The total cache growth is therefore dominated by keeping previous source-identity entries. There is no automatic eviction, quota or compaction policy in Phase 14; operators may remove an entry with the index-removal command only after ensuring no running process needs it. Cache files contain source text and vectors and must be protected accordingly.

The catalog itself is metadata, not a second copy of source text or vectors; 6,362 bytes for 20 documents and 29,995 for 100 documents are small compared with the 181,850/359,874-byte complete entries. Retaining old generations is the much larger storage cost. The cache is an application artifact, not a database, and source remains authoritative.

## 21. Where AI computation was avoided

The learned component is unchanged. The model still computes embeddings; the optimization decides when that computation is unnecessary. The phase records which documents are unchanged, checks that the previous processing identity and effective semantic input still match, and copies a valid vector. The deterministic operations—hashing, document classification, compatibility checks, cache lookup, BM25 reconstruction, validation, catalog handling and publication—run in conventional software. No LLM, generative answer, fine-tuning, model distillation or new model is involved.

Measured embedding reuse includes 63/63 for S0 (load), 63/64 for S1, 60/64 for S2, 60/60 for S3, 63/63 for S4, 57/62 for S5, 99/101 for S6, 95/105 for S7, 90/110 for S8, 75/125 for S9, 50/150 for S10 and 0/200 for S11. The model work avoided is real: S6 avoided 99 of 101 passages' inference; S2 avoided 60 of 64. At S11 no embedding inference is avoided, and the incremental machinery adds overhead rather than reducing model work.

A clearly labeled **hypothetical** illustration, not a measurement: a 10,000-document collection with one passage per document and 0.1% modified documents would have 10 modified documents and 9,990 unchanged passages; if all unchanged vectors were compatible, a document-level incremental request could avoid most of the 10,000 embeddings. Its elapsed benefit would depend on model size, CPU, model load, BM25, validation, cache size and changed-document passage counts. This paper does not measure that collection and does not extrapolate the 100-document speedups to it. The measured evidence stops at 100 documents, one model and one CPU.

Improving an AI-powered application does not necessarily require changing, retraining or replacing the AI model. Phase 14 improves the surrounding deterministic system: it avoids redundant model calls through content identity, compatibility and correctness checks while preserving the same model's outputs for the tested cases. That is the architectural principle: the most efficient neural computation is often the one that can safely be avoided.

## 22. Relationship to earlier research

| Paper | Research focus | Relationship to Paper 05 |
|---|---|---|
| [Paper 00 — AI Where It Matters](00-ai-where-it-matters.md) | Conceptual architecture; one neural component inside deterministic software | Provides the AI/deterministic boundary and the explainable local-AI framing |
| [Paper 02 — Document Structure and Chunking Strategy](02-document-structure-and-chunking-strategy.md) | Heading-aware chunking and retrieval behavior | Explains the passage units and structure that incremental reuse must preserve |
| [Paper 03 — Local Semantic Search: Index Persistence, Startup Performance and Retrieval Correctness](03-index-persistence-and-performance.md) | Validated persistent indexes, warm starts and their costs | Supplies the schema, checks, atomic publication and Phase 12 process-readiness baseline; Phase 14 adds document-level updates |
| [Paper 04 — Beyond Token Boundaries](04-contextual-passage-enrichment.md) | Tail balancing, heading context and contextual-enrichment trade-offs | Defines the optional context and tail settings that affect semantic inputs and reuse compatibility |
| Paper 05 (this paper) | Incremental document-level indexing, safe embedding reuse and complete BM25 reconstruction | Adds the change-planning, catalog, reuse and fallback layer while preserving the complete-rebuild result |

Paper 03 was published retrospectively after Paper 04; it fills the Phase 12 position without changing Paper 04's publication-time record. Paper 00 is a retrospective conceptual introduction written after Phase 14. Paper 01 is not a committed numbered Markdown paper; the unnumbered preliminary paraphrase study remains a companion. This paper is Paper 05, the Phase 14A research write-up; it is the fifth committed numbered paper (00, 02, 03, 04, 05).

The Phase 12 warm-start optimization is different from the Phase 14 incremental-update optimization. Warm start loads a complete compatible generation and avoids document embeddings/index construction; it does not update a changed source. Phase 14 may reuse document work inside a new generation while the source changes. Their measured benefits come from different operations and cannot be multiplied together. Paper 03's process-readiness timings and this paper's in-process library timings also have different boundaries. Phase 14 uses an in-process harness and does not claim process-startup speedups.

## 23. Historical regression verification

The Phase 14 completion record documents a historical regression check at the Phase 14 revision:

- Phase 9 reproduced with **zero non-timing differences**.
- Phase 11 reproduced with the **five previously documented 47-byte `semantic_index_json_bytes` differences**; all are the five chunking configurations. Passage counts, retrieval metrics, rankings and query results were unchanged.
- Historical benchmark artifacts were not overwritten.

The 47-byte difference is a representation change, not a retrieval change. The serialized source fingerprint changed from a 24-character FNV-1a string to a 71-character SHA-256 string as part of the Phase 12 persisted-index identity. The semantic index JSON grew by 47 bytes per configuration. The Phase 14 guide and `docs/RUN-AND-TEST.md` preserve the exact statement. Phase 14A reviewed the record and did not rerun those two historical benchmark harnesses; it did rerun the Phase 14 benchmark and the test suite. The historical Phase 9 and Phase 11 artifacts remain untouched, and the 47-byte statement is not presented as a new measurement.

This distinction matters for reproducibility: a representation change can alter artifact byte counts while retrieval output remains identical. The paper reports both the unchanged retrieval result and the known serialization difference instead of hiding either.

## 24. Reproducibility

The committed clean artifact is the authoritative performance source. A reproduction should use the tested revision in an isolated worktree and write new measurements to a temporary location. The following commands are the supported shape; replace the absolute model-cache path with the location of the pinned model cache in your environment. The model cache is not committed.

```bash
git worktree add /tmp/semanticbench-phase14a 400dd96a938a706e64b30d5742788acdba23451f
cd /tmp/semanticbench-phase14a

export HF_HOME="/path/to/SemanticBench-RS/reference-python/.cache/huggingface"
unset HF_HUB_OFFLINE
cargo fetch --manifest-path backend/Cargo.toml --locked
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example simple_incremental_index

# The 12 focused incremental tests.
cargo test --release --manifest-path backend/Cargo.toml --locked --offline \
  --test incremental

# The public benchmark; write to a temporary artifact.
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_incremental_indexing -- \
  --output /tmp/phase14a-incremental.json

# Read-only plan and explicit incremental startup on a temporary cache.
export DOCUMENT_SOURCE=directory
export DOCUMENT_ROOT="$PWD/datasets/incremental-indexing/source"
export DATASET_NAME=incremental-indexing-v1
export DIRECTORY_INDEX_DIR=/tmp/phase14a-cache
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --bin semanticbench -- index rebuild
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --bin semanticbench -- index plan
DIRECTORY_INDEX_MODE=incremental PORT=18080 \
  cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --bin semanticbench
```

The initial Rust dependency fetch and first model download need network access; after caching, Cargo `--offline` and `HF_HUB_OFFLINE=1` can be used. The public benchmark runs separately from the normal demonstration. It uses temporary source copies and a temporary cache; it must not overwrite the committed `benchmarks/chapter-14-incremental-indexing.json`. For mutation experiments, copy `datasets/incremental-indexing/source` to a temporary directory and never mutate the committed baseline. The benchmark's `--output` path is a new temporary file. Use `git worktree remove /tmp/semanticbench-phase14a` after reproduction.

The chart generator is [`docs/whitepapers/charts/generate_incremental_indexing_charts.py`](charts/generate_incremental_indexing_charts.py); it reads the committed artifact directly and writes the nine `fig-05-*.svg` files. Run it from any directory with:

```bash
python3 docs/whitepapers/charts/generate_incremental_indexing_charts.py
```

Expected results are: all 15 `correctness.all_equal` values true, index IDs equal, the same structural membership/provenance/input comparisons, maximum embedding difference at or below the configured tolerance, and the same query results. Exact timings, generation names, timestamps and sampled float values will vary. Do not compare raw timings for equality; compare the correctness fields, retrieval parity, index IDs, counts, storage and the documented tolerance rules. Do not claim a private development collection acceptance: it was not rerun and is not a public reproduction target.

## 25. Threats to validity and limitations

The experimental evidence is limited by design and execution:

- **Small authored public data.** The 20-document fixture is small and authored for this project; the 100-document generated collection is a controlled synthetic workload. Neither is an independent or production-scale corpus.
- **One model and one tokenizer.** The study uses one pinned MiniLM checkpoint, CPU float32, mean pooling and L2 normalization. No alternate model or tokenizer weights were downloaded or compared.
- **One hardware environment.** The recorded machine is an Intel Xeon W-2135 with 12 parallel workers and Linux x86_64. No GPU, Windows, other CPU or large-memory configuration was tested. S12 and C1 use the same source/configuration but different complete-rebuild timings (869.15 vs 897.97 ms; 3.3%), illustrating run variability.
- **Limited timing repetitions.** S0 and S2 use three samples; every other scenario uses one. There are no confidence intervals, significance tests or repeated full-matrix runs. The reported speedups are measurements, not statistical estimates.
- **In-process timing.** The harness measures library operations; it does not measure process startup, HTTP serving or query latency. Paper 03's process-readiness measurements are separate and are not combined with these numbers. The OS page cache was not dropped, so cold/warm filesystem effects are not controlled.
- **No private acceptance.** Phase 14 did not rerun the earlier private development collection acceptance. The paper makes no private-performance or private-relevance claim.
- **No adaptive policy and a near-parity S11 point.** There is no automatic rebuild threshold; S11's 100% result is a single observed point, not an exact crossover or a policy. The Phase 14A verification rerun reversed the S11 ordering (1.08×), so even the direction of the small difference at 100% is timing-sensitive.
- **Document-level reuse only.** Modified documents regenerate all their passages; there is no passage-level embedding reuse inside a modified document.
- **No watcher, reader lease, eviction, quota or distributed indexing.** The implementation is a single-process candidate update with the existing build lock. Old source-identity entries remain. It has no continuous filesystem monitoring, cache eviction or concurrent-reader lease.
- **No filesystem snapshot isolation.** Source revalidation detects mutations it observes immediately before publication; it does not make the source tree transactional. Concurrent external changes remain a race.
- **Correctness is equivalence, not relevance.** The benchmark compares incremental output to a complete rebuild of the same source/configuration. It does not measure user task completion, answer quality, relevance labels, semantic search quality or operational authority. The labels are authored and small.
- **The no-change case is a load.** S0 measures compatible load plus no-change planning, not a newly published incremental update.
- **S12/S13 are explicit failure paths.** Their slower-than-complete times are expected overhead, not an optimization miss.
- **No production certification.** This is an educational and experimental reference implementation, not a production performance or security certification.

These limitations bound the conclusions: the paper supports *tested correctness equivalence*, *measured reuse* and *measured time behavior* for these workloads and conditions. It does not support universal incremental speedups, a universal crossover, production throughput, relevance improvements, security guarantees or a model/tokenizer claim.

## 26. Future research

The following are possible follow-up studies, not required release scope and not implemented here:

- **Passage-level reuse inside modified documents:** can unchanged passages within an edited document be identified and reused without losing provenance? What is the correctness cost of matching passage boundaries?
- **Adaptive rebuild selection:** can a measured reuse fraction, predicted cost model or source-change estimate select incremental versus complete reliably? It would require a larger, representative workload and validation.
- **Larger and independently authored collections:** do the reuse/time curve and correctness hold outside small authored and generated data? What labels and query distributions are appropriate?
- **Multiple embedding models:** how do compatibility, dimensionality, pooling and re-embedding costs change the reuse economics? This project currently supports one runtime model.
- **GPU inference:** how does the neural/global cost ratio change on accelerated hardware? It could alter the crossover materially.
- **Incremental lexical indexing:** can BM25 global statistics be maintained without a full rebuild, and can differential tests prove exact equality?
- **Cache eviction and retention:** what eviction policy balances disk growth, reuse availability and safety? What is the effect on old-generation retention?
- **Filesystem snapshot isolation:** can source snapshots or operational locks eliminate the final reread race without blocking authors?
- **Background monitoring:** would a watcher improve freshness enough to justify continuous file-system and model-cost behavior?
- **Concurrent readers and writers:** how should reader leases, atomic publication and Windows replacement interact under load?
- **Distributed indexing:** how can document identity, compatibility and publication be coordinated across machines without weakening source integrity?
- **Additional contextual configurations:** which context/tail settings remain compatible with safe reuse, and what are their costs at scale?
- **Long-running update workloads:** how do cache growth, fragmentation, eviction and process memory behave over many updates?

These questions are research directions. No adaptive policy, cache eviction, watcher, reader lease, distributed protocol, new model or GPU path was added by Phase 14A.

## 27. Reader exercises

Use isolated public fixture copies and temporary cache paths. Do not mutate the committed benchmark datasets or any private collection.

1. **Run the standalone example.** `cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example simple_incremental_index`. Observe 17 unchanged, one added, one modified, one deleted and one renamed document in the simplified view.
2. **Build a public directory index.** Use the temporary cache and `DOCUMENT_SOURCE=directory` commands in Section 24. Inspect `/api/info`, `index inspect` and the catalog size.
3. **Run an incremental update without changing documents.** Request `DIRECTORY_INDEX_MODE=incremental` on an unchanged source. Observe a compatible load, no new embeddings and no publication; distinguish it from an update.
4. **Add one document.** Append the public S1 document to a temporary source copy. Inspect `index plan`; expect one added document and one generated passage/embedding, with 63 reused.
5. **Modify one document.** Append the public S2 revision. Expect 19 unchanged, one modified, 60 reused and four generated embeddings if the document has four passages.
6. **Delete a document.** Delete the S3 document. Expect 19 unchanged and one deleted, no new embeddings, and absence from semantic, BM25 and hybrid retrieval.
7. **Rename without changing semantic input.** Apply S4. Observe four regenerated passage objects but all 63 embeddings reused because the semantic input is the unchanged source text.
8. **Change a title under title context.** Enable title-and-heading context, rename a document and verify that the new title changes the effective semantic input; the embedding must not be reused.
9. **Compare with a complete rebuild.** Run an independent complete rebuild on the same source/configuration and compare index IDs, catalog, passages, provenance, vectors and query results using the benchmark tolerance rules.
10. **Inspect cache storage.** Compare the base entry, the new incremental entry and the total cache. Explain why the old entry remains and why the catalog is not the whole overhead.
11. **Run read-only planning.** Run `index plan` and verify that it does not load the model or publish. Inspect `fallback_reason`, `reusable_embeddings` and `source_unchanged`.
12. **Analyze the modification-rate curve.** Use the S6-S11 rows to plot speedup versus modification. Explain why 1% modification generates 2 of 101 embeddings.
13. **Explain BM25 statistics.** Construct three short passages and compute how adding a term-bearing passage changes IDF and average length for an unchanged passage.
14. **Propose a crossover experiment.** Design a finer modification sweep (for example more than six points between 50% and 100%) with repeated timings and a defined correctness comparison. Explain why the single S11 point is not an exact threshold.

## 28. Conclusion

Phase 14 shows that a local semantic index can be updated without repeating every neural inference, provided the system is careful about identity, compatibility and semantic input. The implementation separates path-derived document identity from SHA-256 content identity, conservatively handles duplicate-content renames and regenerates modified documents at document granularity. It reuses an embedding only when the model/tokenizer, processing configuration, persistence schema, effective semantic input and vector integrity checks permit it. It rebuilds BM25 over the complete current collection because collection-wide statistics cannot safely be patched with a simple per-document update.

The measured evidence is clear within its tested scope. Small-change workloads on the 20-document fixture and the 100-document generated collection reused most embeddings and were 3.63×-7.71× faster than complete rebuilds, with 7.86× for the no-change compatible load and 7.45× at 1% generated modification. The advantage declines as more documents change: 1.41× at 50% and 0.96× at 100% in the committed clean run. The complete rebuild was slightly faster at the 100% tested point in that run; the Phase 14A verification rerun found the ordering reversed (1.08×) near parity. The exact crossover was not measured and no adaptive rebuild threshold exists. Incompatible and corrupt candidates fall back to complete rebuilds and cost more than a direct complete request (0.92× and 0.91× in the clean run; 0.99× and 0.94× in the rerun), because they first discover that reuse is unsafe. All 15 scenarios preserved tested retrieval and structural equality; the maximum embedding difference was about `1.13 × 10⁻⁷` against a `10⁻⁵` tolerance. The cache retains old entries and grows substantially; there is no eviction policy.

The result is not that incremental indexing is always faster or that the model changed. The model is unchanged. The improvement is deterministic software around it: hash identity, compatibility checks, conservative reuse, full BM25 reconstruction, validation, source reread and atomic publication. **The most efficient neural-network computation is often the computation that can safely be avoided.** That principle applies only when reuse preserves semantic input identity, compatibility and retrieval correctness; if those conditions cannot be established, the correct choice is to compute again.

## 29. References and supporting evidence

### 29.1 SemanticBench-RS research papers

- [Paper 00 — AI Where It Matters: Integrating Neural Networks with Traditional Software Engineering](00-ai-where-it-matters.md) (conceptual retrospective introduction; reading order 00).
- [Paper 02 — The Impact of Document Structure and Chunking Strategy on Semantic, Lexical and Hybrid Information Retrieval](02-document-structure-and-chunking-strategy.md).
- [Paper 03 — The Computational Cost of Local Semantic Search: Index Persistence, Startup Performance and Retrieval Correctness](03-index-persistence-and-performance.md) (retrospective Phase 12A paper, published after Paper 04).
- [Paper 04 — Beyond Token Boundaries: The Effects of Contextual Enrichment and Passage Balancing on Information Retrieval](04-contextual-passage-enrichment.md).
- [Preliminary paraphrase study](semantic-search-paraphrase-sensitivity.md) — unnumbered companion; not a committed Paper 01.
- Paper 05 (this paper), Phase 14A.

No numbered Paper 01 is committed. The repository's two unnumbered Word overviews are preserved companions, not numbered papers.

### 29.2 Implementation, datasets, benchmarks and prompts

- [Phase 14 implementation guide](../14-incremental-document-indexing.md)
- [Phase 14 benchmark](../../benchmarks/chapter-14-incremental-indexing.json)
- [Phase 14 benchmark harness](../../backend/examples/evaluate_incremental_indexing.rs)
- [Standalone incremental example](../../backend/examples/simple_incremental_index.rs)
- [Incremental identity and planning module](../../backend/src/incremental.rs)
- [Directory persistence and incremental lifecycle](../../backend/src/directory_index.rs)
- [Source loading and snapshot validation](../../backend/src/source.rs)
- [Incremental tests](../../backend/tests/incremental.rs)
- [Public incremental dataset](../../datasets/incremental-indexing/README.md)
- [Dataset mutations](../../datasets/incremental-indexing/mutations.json)
- [Chapter 14 tutorial](../../tutorial/14-incremental-document-indexing.md)
- [Run and test guide](../RUN-AND-TEST.md)
- [Phase 14 development prompt](../../prompts/14-incremental-document-indexing.md)
- [Phase 14A research prompt](../../prompts/14a-incremental-indexing-whitepaper.md)

### 29.3 External technical references

The external works below provide background for the algorithms, evaluation concepts and systems used in the paper; they were not used to fabricate project measurements.

- Vaswani, A., Shazeer, N., Parmar, N., Uszkoreit, J., Jones, L., Gomez, A. N., Kaiser, Ł., and Polosukhin, I. (2017). *Attention Is All You Need.* NeurIPS 2017. arXiv:1706.03762.
- Devlin, J., Chang, M.-W., Lee, K., and Toutanova, K. (2018). *BERT: Pre-training of Deep Bidirectional Transformers for Language Understanding.* arXiv:1810.04805; NAACL 2019.
- Reimers, N., and Gurevych, I. (2019). *Sentence-BERT: Sentence Embeddings using Siamese BERT-Networks.* arXiv:1908.10084; EMNLP-IJCNLP 2019.
- Robertson, S., and Zaragoza, H. (2009). *The Probabilistic Relevance Framework: BM25 and Beyond.* Foundations and Trends in Information Retrieval, 3(4), 333-389.
- Cormack, G. V., Clarke, C. L. A., and Buettcher, S. (2009). *Reciprocal Rank Fusion outperforms Condorcet and individual Rank Learning Methods.* SIGIR 2009, 758-759.
- Manning, C. D., Raghavan, P., and Schütze, H. (2008). *Introduction to Information Retrieval.* Cambridge University Press.
- Cleverdon, C. W. (1967). *The Cranfield Tests on Index Language Devices.* Aslib Proceedings, 19(6), 173-194.
- Voorhees, E. M. (1999). *The TREC-8 Question Answering Track Report.* Proceedings of the Eighth Text REtrieval Conference (TREC-8).
- National Institute of Standards and Technology (2015). *FIPS PUB 180-4: Secure Hash Standard (SHS).* U.S. Department of Commerce.
- Merkle, R. C. (1988). *A Digital Signature Based on a Conventional Encryption Function.* CRYPTO '87, Lecture Notes in Computer Science 293, 369-378.
- Chacon, S., and Straub, B. (2014). *Pro Git*, 2nd edition. Apress. Chapter 10, "Git Internals," describes Git's content-addressed object store.
- The Rust Project. *The Rust Programming Language.* [https://doc.rust-lang.org/book/](https://doc.rust-lang.org/book/).
- Hugging Face. [Model card: sentence-transformers/all-MiniLM-L6-v2](https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2), pinned revision `1110a243fdf4706b3f48f1d95db1a4f5529b4d41`; [Tokenizers](https://huggingface.co/docs/tokenizers); [Candle](https://github.com/huggingface/candle).

### 29.4 Revision links

- [Phase 14 starting revision `45be81b`](https://github.com/jroneil/SemanticBench-RS/tree/45be81b)
- [Phase 14 implementation revision `400dd96`](https://github.com/jroneil/SemanticBench-RS/tree/400dd96)
- [Phase 14 final documentation revision `7f44f29`](https://github.com/jroneil/SemanticBench-RS/tree/7f44f29)
- [Phase 14A starting revision `f96a7ba`](https://github.com/jroneil/SemanticBench-RS/tree/f96a7ba)

The benchmark artifact records `tested_git_revision: 400dd96a938a706e64b30d5742788acdba23451f` and `git_worktree_dirty: false`. The Phase 14 final documentation and artifact were committed at `7f44f29`. Paper 00 was added at `98acd75`. Phase 14C was committed at `f96a7ba`. This Phase 14A paper and its charts are committed after that revision; the paper's own commit is not one of the Phase 14 completion revisions.

## 30. Publication and organization

This paper is registered in the [white paper register](README.md) as Paper 05 with its title, filename, publication date, abstract, related phase, tutorial/guide links, benchmark artifact, reproducibility instructions, limitations and reading order. It is linked from the root README, tutorial index, Chapter 14, Phase 14 guide, benchmark methodology and run-and-test guide. The preserved Phase 14A research prompt is [prompts/14a-incremental-indexing-whitepaper.md](../../prompts/14a-incremental-indexing-whitepaper.md).

The white-paper reading order is Paper 00 (concept), Paper 02 (chunking), Paper 03 (persistence), Paper 04 (context) and Paper 05 (incremental indexing). This is not publication order: Paper 04 was published before the retrospective Paper 03, and Paper 00 was written after Phase 14. Paper 01 remains uncommitted; this paper does not invent or renumber it.

The paper was written for independent GitHub publication. It includes the tested revisions, artifact links, public dataset, reproduction commands, correctness rules, negative findings, storage costs and limitations. It does not include private query text, source text, titles, filenames, relative paths, absolute paths or unapproved private identifiers. The private acceptance was not rerun and is not a public reproduction target. The paper does not change the application default, synthetic demonstration, labels, retrieval algorithms, persistence, incremental behavior or historical benchmark results.

## 31. Verification and revision provenance

### 31.1 Revisions

| Role | Revision | Evidence |
|---|---|---|
| Phase 14 starting revision | `45be81b7ab572656371116843d3e798c8c8df472` | Phase 12A paper |
| Phase 14 implementation | `400dd96a938a706e64b30d5742788acdba23451f` | Implementation, dataset, tests, harness |
| Benchmark tested revision | `400dd96a938a706e64b30d5742788acdba23451f` | `tested_git_revision`; `git_worktree_dirty: false` |
| Phase 14 final documentation | `7f44f29e22a5e07efaadd594618a2113e09e01fa` | Benchmark artifact and Phase 14 guide |
| Phase 14A starting revision | `f96a7baa120fca62756ef5ab80dc626c6700ed95` | Phase 14C documentation commit |
| Phase 14A paper | New commit after `f96a7ba` | This paper, charts, register and links |

### 31.2 Discrepancy and clarification notes

The paper checked every experimental table value against the committed artifact and against the Phase 14 prompt's preliminary transcription. The measured values match; the following interpretation points are recorded explicitly:

1. **S0 is a load, not an incremental update.** S0 reuses 63/63 embeddings, but the persisted operation remains the base `full` operation and no new generation is published. Its 7.86× speedup is a compatible-load result, not a universal update result.
2. **S4 separates passage regeneration from embedding reuse.** The rename regenerates four passage objects (59 reused of 63) because IDs/provenance change, but reuses all 63 embeddings because the effective semantic input is identical. The plan's `reusable_embeddings` is conservative (59); the operation reports 63.
3. **S12's 20 "changed" entries are fallback classifications.** The source has the S2 one-document revision and the configuration changes; the incremental plan falls back because the previous baseline index is incompatible. The 20 count is not a claim of 20 edited source files.
4. **S13's plan is not its actual reuse.** The plan records 60 theoretical reusable embeddings for the S2 revision, but the corrupt `embeddings.bin` is rejected before reuse; actual reuse is 0/64.
5. **The 100-document generated baseline has one passage per document; a modified document adds a second passage.** This is why S6 has 101 passage/embedding units and S10 has 150. The generated workload is not a one-passage-per-document workload after mutation.
6. **S1's total cache is not its new entry size.** The reported S1 incremental cache 367,327 bytes is the total after retaining the 181,850-byte base entry and adding the 185,477-byte incremental entry. The direct complete entry is 185,143 bytes. S11's 962,433 total likewise includes the retained 357,273-byte base; its direct complete entry is 604,823 bytes.
7. **S13's retained 85,058 bytes is derived.** The total 269,760 minus the new incremental entry 184,702 gives 85,058. The uncorrupted base entry was 181,850; the corrupt copy retained in this scenario is smaller. The table's "Retained" is a derived residual, not a separately reported base size.
8. **Timing variation, including S11.** The complete rebuilds for the same S2 source/configuration in S12 (869.15 ms) and C1 (897.97 ms) differ by 3.3%; those are single runs. S13's complete 805.49 ms and S2's 811.12 ms differ by 0.7%. A Phase 14A verification rerun reversed the S11 ordering (2,817.33 ms complete versus 2,615.69 ms incremental; 1.08×) and measured S12/S13 fallbacks at 0.99×/0.94×. These are timed single runs, not configuration effects; the clean artifact remains authoritative.
9. **Historical regression evidence is a record, not a new rerun.** Phase 14A reviewed the Phase 9 (zero non-timing) and Phase 11 (five 47-byte representation) statements in the Phase 14 record and RUN guide. It did not rerun those two historical harnesses in this phase.
10. **The Phase 14 guide's "no Phase 14A" statement is historical.** The Phase 14A paper is now committed; the Phase 14 evidence and its historical "not started" statements are preserved as the record at their publication time. This paper does not initiate Phase 14B, Phase 14C or Phase 15.

### 31.3 Verification performed

- The committed benchmark artifact was inspected field by field for all 15 scenarios: counts, passage/embedding reuse, times, speedups, repetitions, correctness, storage and environment. The paper's tables and derived statements use those values. The Phase 14 prompt's preliminary S0-S13/C1 table was compared after rounding; all measured entries match.
- The focused incremental suite — **12 tests** — and the full Rust suite — **83 tests** — were run at the Phase 14A documentation state and passed. The Phase 14A state has no application-code changes relative to the tested revision.
- The public benchmark harness was rerun into a temporary artifact at the Phase 14A documentation state (`tested_git_revision: f96a7ba`, `git_worktree_dirty: true`). All 15 scenarios again reported `correctness.all_equal: true`, index IDs equal, and the same deterministic structural fields; the maximum embedding difference was again `1.1269 × 10⁻⁷`. The storage core (BM25, catalog, documents, passages, embeddings) matched; total entry/pointer bytes varied by a few bytes because manifest timestamps/operation metadata differ. Timings varied, and the S11 ordering reversed near parity as described in Section 31.2. The committed artifact remains tested at `400dd96` with `git_worktree_dirty: false` and was not overwritten.
- The nine SVG figures were generated from the committed artifact and inspected for label overlap, units, legends, measurement context and layout. The generator is reproducible and reads the benchmark directly.
- Repository-wide Markdown link validation and the private-data scan were performed after the paper and link updates; the results are in the Phase 14A completion report.
- The normal demonstration was checked after verification: backend on `127.0.0.1:8080`, frontend on `127.0.0.1:3000`, synthetic 48 documents/48 passages, fixed 128/16, tail balancing and context disabled. No application behavior, model inference, retrieval algorithm, persistence, incremental behavior, experimental dataset, label, default setting or historical benchmark artifact was intentionally changed. No Phase 14B or Phase 15 work was started; Phase 14C was not rerun or expanded. No push was performed.
