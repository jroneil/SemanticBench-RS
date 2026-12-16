# Phase 09: Identifier-aware hybrid retrieval

Status: implemented and measured on 2026-12-14. Original semantic search, BM25 ranking and the frozen corpus labels are preserved. This document describes the third strategy, the API and interface changes, the benchmark scenarios, the measured comparison and the remaining limitations.

## Revisions

The Phase 09 implementation and benchmark evidence were committed at `974843679600ddddf67e344d8bd08cdfde5fa145`. The current checkout includes later Phase 10–14 changes; Phase 15A documentation/tests are later still.

## Objectives and scope

Phase 09 adds a retrieval strategy that combines semantic similarity, BM25 lexical evidence and exact identifier recognition. It is deliberately small and local:

- The semantic and BM25 ranking algorithms are unchanged.
- Existing index files and the original dataset/labels are unchanged.
- Hybrid retrieval uses reciprocal rank fusion (RRF) rather than adding incompatible raw scores.
- Exact identifiers act as a hard constraint, not as an uncalibrated score threshold.
- All inference and scoring remain local and CPU-compatible.

There are no generated answers, no external inference API, no new model and no vector database.

## Searching for meaning versus searching for identity

Semantic and BM25 retrieval both answer a similarity question. A query is compared with stored text and the system returns the closest candidates. That is useful for paraphrases, synonyms and incomplete descriptions, but an embedding is not an identity check. `SPEC-482` and `SPEC-452` can be close in a learned vector space while referring to different specifications; a document that contains `SPEC-4820` must not satisfy a request for `SPEC-482`.

Identifier-aware retrieval adds a separate kind of evidence. A structured reference such as `SPEC-482`, `PX-482`, `G-204`, `CAL-002` or `CAL-SPEC-17` is matched as an exact normalized token. When a query contains such a reference, hybrid retrieval either finds passages that satisfy it or reports that the reference is absent. Semantic relevance is used to order eligible candidates, not to invent an exact match.

The two properties are complementary:

- **Meaning:** "vendor sent us bad parts" should retrieve rejection, receiving and nonconformance procedures even if the words differ.
- **Identity:** `SPEC-482` must find the drawing reference, and `SPEC-452` must not be reported as if it existed.

## Identifier recognition

The implementation lives in [backend/src/hybrid.rs](../backend/src/hybrid.rs). A token is treated as an identifier when it is an ASCII alphanumeric token with all of the following properties:

- at least two hyphen-separated segments;
- begins with an ASCII letter;
- contains at least one ASCII digit;
- uses only ASCII alphanumeric characters and hyphens.

Extraction is case-insensitive and normalized to uppercase. It returns unique identifiers in first-occurrence order. Token boundaries are preserved: matching compares complete tokens, never substrings. Segments must be ASCII alphanumeric. The scanner accumulates Unicode alphanumeric characters before validation, so directly adjacent Unicode alphanumeric characters join the candidate and make it invalid. `éSPEC-482` and `SPEC-482é` are therefore not recognized; the ASCII-looking substring is not extracted from the larger candidate.

Examples:

| Text | Extracted identifiers |
|---|---|
| `SPEC-482` | `SPEC-482` |
| `spec-482` | `SPEC-482` |
| `PX-482` | `PX-482` |
| `G-204` | `G-204` |
| `CAL-002` | `CAL-002` |
| `CAL-SPEC-17` | `CAL-SPEC-17` |
| `Out-of-Tolerance role-specific as-found` | none (no digit) |
| `SPEC-48 SPEC-482 SPEC-4820 XSPEC-482` | four distinct tokens; each is matched exactly |
| `éSPEC-482` | none (Unicode adjacency makes the candidate invalid) |
| `SPEC-482é` | none (Unicode adjacency makes the candidate invalid) |
| `(SPEC-482), [PX-777]; G-204.` | `SPEC-482`, `PX-777`, `G-204` (punctuation boundaries) |
| `SPEC-482--PART-99` | `SPEC-482`, `PART-99` (double separator splits) |
| `vendor sent us bad parts` | none (ordinary lexical/conceptual query) |
| `Out-of-Tolerance` | none (identifier-like hyphenated text without a digit) |

The identifier index is built once at application startup from each passage's document ID, title and passage text. That means a document ID such as `CAL-002` can be found even though document IDs are metadata and are not part of BM25's indexed text. The existing BM25 index remains unchanged. A title or document ID is not added to semantic embeddings or BM25 terms; only the hybrid identifier map uses those fields.

A query is one of three modes:

- `none`: no identifier token was recognized; hybrid searches the full collection.
- `identifier_only`: the query consists only of recognized identifiers; hybrid returns eligible exact matches or an explicit not-found result.
- `mixed`: identifiers and natural-language terms are both present; hybrid preserves the identifier constraint while ranking eligible passages semantically and lexically.

If a query contains multiple identifiers, every identifier must match the same passage (an AND constraint). This is a conservative rule; it does not attempt to interpret boolean operators.

## Hybrid ranking

The hybrid index stores, for each normalized identifier, the passage indices that contain it in the document ID, title or passage text. The semantic and BM25 components continue to use their original algorithms and data. Hybrid retrieval performs these steps:

1. Analyze the query and extract identifiers.
2. Validate the semantic token limit and BM25 query terms using the same rules as the existing endpoints.
3. Resolve the identifier constraint. If identifiers are present and no passage satisfies all of them, return an empty hybrid result with `found: false` and a message. This path does not embed the query.
4. Obtain the full semantic ranking and the full positive-score BM25 ranking using the unchanged components.
5. Add reciprocal rank fusion contributions for each list, with `k = 60`:
   `score = Σ 1 / (60 + rank_i)`.
6. Restrict candidates to the identifier-matching passages when identifiers are present.
7. Sort by fused score, then deterministic tie-breakers (semantic rank, BM25 rank, document ID, passage ordinal), and return the requested top-K.

The fused score is an RRF score, not a cosine similarity, not a BM25 score and not a probability. Raw semantic and BM25 values are never added together. No similarity threshold is introduced. The identifier constraint is a filter, not a third numerically weighted ranker; this avoids giving the identifier list arbitrary weights and prevents semantic similarity from overriding a required reference.

For a query with no identifier, the semantic list contributes a rank for every passage and BM25 contributes only passages with positive lexical scores. The RRF score therefore reflects agreement between the two methods. A passage that BM25 does not return can still appear with only its semantic contribution.

The semantic token and query byte limits, top-K range and error shape remain those of the existing API. A hybrid query that contains no searchable terms returns the same 400 error as BM25.

## API

The existing endpoints and their response shapes are preserved:

- `POST /api/search/semantic`
- `POST /api/search/bm25`
- `POST /api/search/compare` (semantic plus BM25)

Two endpoints are added:

- `POST /api/search/hybrid`
- `POST /api/search/compare-all` (semantic, BM25 and hybrid)

The Next.js same-origin proxy now forwards `/api/search/hybrid` and `/api/search/compare-all` in addition to the existing routes. `/api/info` reports `methods: ["semantic","bm25","hybrid"]`.

### Hybrid request and response

Request:

```json
{"query": "SPEC-482", "top_k": 5}
```

Representative response from the verified local backend:

```json
{
  "query": "SPEC-482",
  "method": "hybrid",
  "top_k": 5,
  "returned_count": 1,
  "score_meaning": "RRF score (k=60, higher is better)",
  "identifier": {
    "mode": "identifier_only",
    "identifiers": ["SPEC-482"],
    "found": true,
    "message": null
  },
  "results": [
    {
      "rank": 1,
      "document_id": "QIN-001",
      "passage_id": "QIN-001:0",
      "title": "Incoming Dimensional Inspection",
      "passage_text": "Measure the diameter of received shafts against drawing SPEC-482 and record results on the inspection sheet.",
      "score": 0.032266458495966696,
      "identifier_match": true,
      "semantic_rank": 3,
      "bm25_rank": 1
    }
  ],
  "timings": {
    "query_processing_ms": 8.15584,
    "query_embedding_ms": 51.050021,
    "ranking_ms": 0.104631,
    "total_ms": 65.20978600000001
  }
}
```

The result fields are:

- `score`: the fused RRF score.
- `identifier_match`: true when the query contained an identifier and this result satisfies the constraint.
- `semantic_rank` and `bm25_rank`: the component ranks used in the fusion; `null` means that method did not return that passage.

`identifier.mode` is `none`, `identifier_only` or `mixed`. `identifier.found` is `null` when no identifier was present and a boolean when the constraint was evaluated. `identifier.message` contains the explicit failure text.

An absent identifier does not become a 404. It is a valid search result awaiting an explicit answer:

```json
{
  "query": "SPEC-452",
  "method": "hybrid",
  "top_k": 5,
  "returned_count": 0,
  "score_meaning": "RRF score (k=60, higher is better)",
  "identifier": {
    "mode": "identifier_only",
    "identifiers": ["SPEC-452"],
    "found": false,
    "message": "No exact identifier match for SPEC-452 in the indexed collection."
  },
  "results": [],
  "timings": {
    "query_processing_ms": 10.249496,
    "query_embedding_ms": null,
    "ranking_ms": 0.0,
    "total_ms": 15.512291
  }
}
```

For `SPEC-452` with `top_k=1`, the observed `compare-all` response had `semantic.returned_count: 1` with `CAL-003` first, `bm25.returned_count: 0`, and `hybrid.returned_count: 0` with the same hybrid identifier object shown above. The semantic column therefore remains available while the hybrid strategy rejects the identifier. The complete `compare-all` response also includes the individual semantic, BM25 and hybrid timing objects; their values vary on every run.

The `compare-all` timings of semantic and hybrid each include their own embedding call; the endpoint computes the strategies independently so their responses remain directly comparable to their standalone endpoints. It is not a latency-optimized combined retriever.

## Frontend

The Search workspace now offers:

- **Compare both** — the original semantic plus BM25 comparison.
- **Compare all three** — semantic, BM25 and hybrid columns with pairwise overlap.
- **Semantic**
- **BM25**
- **Hybrid**

Hybrid results display the RRF score, the method label, the exact-identifier badge and the semantic/BM25 component ranks. When an identifier is found, the column names the exact identifier constraint. When it is absent, the hybrid column shows the backend's explicit message and no cards; the semantic column in **Compare all three** remains populated. Result overlap for three columns is shown pairwise using the same intersection-over-union definition as the original comparison. The original visual design and document browser remain in place.

![Compare all three for SPEC-482](screenshots/chapter-09-compare-all.png)

![Hybrid reports no exact match for SPEC-452 while semantic results remain visible](screenshots/chapter-09-missing-identifier.png)

The new example buttons include `CAL-SPEC-17`, `G-204`, `SPEC-452` and `inspection requirements for SPEC-482`.

## Benchmark scenarios and ground truth

The scenario labels are in [datasets/manufacturing/chapter-09-queries.json](../datasets/manufacturing/chapter-09-queries.json). The original `queries.json` and its labels were not changed. Conceptual labels for `vendor sent us bad parts` and `equipment giving incorrect readings` reuse the frozen exploratory judgments in [datasets/manufacturing/chapter-06-exploratory-queries.json](../datasets/manufacturing/chapter-06-exploratory-queries.json). Identifier labels and the additional negative tests were verified directly against `documents.json` before running the comparison.

Required scenarios and their verified ground truth:

| Query | Category | Expected behavior | Ground truth |
|---|---|---|---|
| `SPEC-482` | identifier | Exact specification match | `QIN-001` |
| `SPEC-452` | identifier_missing | No exact match; report absence | no document or passage contains it |
| `PX-482` | identifier | Exact part match | `RCV-002` |
| `CAL-SPEC-17` | identifier | Exact compound identifier match | `CAL-003` |
| `spec-482` | identifier | Case-insensitive match | `QIN-001` |
| `vendor sent us bad parts` | conceptual | Conceptual retrieval without identifier constraint | `SUP-004`, `NCR-001`, `RCV-001` |
| `equipment giving incorrect readings` | conceptual | Conceptual retrieval | `CAL-001`, `CAL-002` |
| `calibration failure` | lexical | Lexical and semantic retrieval | `CAL-002` |
| `inspection requirements for SPEC-482` | mixed | Identifier constraint plus natural language | `QIN-001` |
| `how to cook pasta` | unrelated | No-answer behavior; all methods may still return nearest results | no relevant labels |

Additional positive identifier scenarios verify document IDs and title/text references: `CAL-002` (document ID; not in BM25 text), `G-204` and `T-118`.

Negative and boundary scenarios:

| Query | Category | Expected hybrid behavior |
|---|---|---|
| `SPEC-48` | identifier_missing | No exact match; partial numeric prefix rejected |
| `PX-48` | identifier_missing | No exact match; partial part number rejected |
| `CAL-SPEC-1` | identifier_missing | No exact match; partial compound identifier rejected |
| `SPEC-4820` | identifier_missing | No exact match; longer similar token rejected |
| `CAL-999` | identifier_missing | No exact match; nonexistent document ID |

Verified corpus facts include: `SPEC-482` is in `QIN-001`; `PX-482` and `MAT-482` are in `RCV-002`; `CAL-SPEC-17` and `G-204` are in `CAL-003`; `T-118` is in `CAL-004`; `CAL-002` is a document ID; `SPEC-452`, `SPEC-48`, `PX-48`, `CAL-SPEC-1`, `SPEC-4820` and `CAL-999` do not occur in the collection.

Representative observed rankings (top five, from the final benchmark):

| Query | Semantic | BM25 | Hybrid |
|---|---|---|---|
| `SPEC-482` | `RCV-002`, `CAL-003`, `QIN-001`, `RCV-003`, `WI-001` | `QIN-001` | `QIN-001` (exact identifier match) |
| `SPEC-452` | `CAL-003`, `RCV-002`, `QIN-001`, `RCV-003`, `RCV-001` | none | none; explicit not-found message |
| `CAL-002` | `CAL-003`, `RCV-002`, `CAL-004`, `RCV-003`, `RCV-001` | none | `CAL-002` (document ID match) |
| `inspection requirements for SPEC-482` | `QIN-001` first | `QIN-001` first | `QIN-001` (identifier constraint) |
| `how to cook pasta` | `RCV-003`, `WI-004`, `TRN-003`, `SAF-001`, `TRN-002` | `RCV-003`, `SAF-004`, `CAPA-002`, `CAPA-003`, `CAPA-004` | results still returned; no identifier |

## Benchmark methodology

The minimal hand-checkable illustration is [`backend/examples/simple_hybrid.rs`](../backend/examples/simple_hybrid.rs); it supplies two ranked lists, computes the application RRF formula and builds the real source-only identifier index without loading the model. The full reproducible comparison is implemented by [backend/examples/benchmark_hybrid.rs](../backend/examples/benchmark_hybrid.rs) and runs against the same cached model and indexes as the application. It uses 18 scenario queries: 11 answerable, 6 missing/boundary identifier queries and 1 unrelated query. Each method runs 10 iterations per query after a warm-up query; the JSON contains the last complete ranking plus median, p95, minimum and maximum latency. Result metrics use unique document IDs in ranked order. So that no-answer rows do not distort retrieval averages:

- Recall@k is computed only for queries with non-empty relevant-document labels.
- MRR@10 is the reciprocal rank of the first relevant document within the top 10, or zero when absent.
- `identifier_matches` and negative-identifier checks are reported separately from the recall averages.
- `unrelated` and `missing identifier` queries are reported separately.

Run from the repository root:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example benchmark_hybrid
```

The default output is [benchmarks/chapter-09-comparison.json](../benchmarks/chapter-09-comparison.json). The example accepts an optional output path as its first argument. It measures one process on one CPU; it is not a statistical benchmark or a production capacity test. Latency includes each method's query processing, semantic inference where applicable, ranking and result construction, but excludes HTTP transport.

## Measured results

Measured on 2026-12-14 on the recorded Ubuntu 26.04.1 x86_64 machine with Rust 1.100.0, the pinned MiniLM revision and the generated indexes. Setup during this run: model load 107.74 ms, index load 172.96 ms, total setup 280.80 ms. Latency samples: 180 per method (18 queries × 10 iterations).

### Overall answerable queries

| Method | Recall@1 | Recall@3 | Recall@5 | MRR@10 | Median latency | p95 latency |
|---|---:|---:|---:|---:|---:|---:|
| Semantic | 0.591 | 0.848 | 0.848 | 0.727 | 64.654 ms | 77.757 ms |
| BM25 | 0.682 | 0.773 | 0.773 | 0.773 | 0.002 ms | 0.012 ms |
| Hybrid | 0.864 | 0.864 | 0.939 | 0.932 | 57.537 ms | 76.002 ms |

There were 11 answerable queries. Hybrid did not win every category; see below. The hybrid median is lower than semantic in this small sample partly because missing-identifier queries return before embedding. That is not an optimization claim.

### By scenario category

| Category | Answerable queries | Method | Recall@1 | Recall@3 | Recall@5 | MRR@10 |
|---|---:|---|---:|---:|---:|---:|
| identifier | 7 | Semantic | 0.571 | 0.857 | 0.857 | 0.667 |
| identifier | 7 | BM25 | 0.857 | 0.857 | 0.857 | 0.857 |
| identifier | 7 | Hybrid | 1.000 | 1.000 | 1.000 | 1.000 |
| conceptual | 2 | Semantic | 0.250 | 0.667 | 0.667 | 0.667 |
| conceptual | 2 | BM25 | 0.250 | 0.250 | 0.250 | 0.500 |
| conceptual | 2 | Hybrid | 0.250 | 0.250 | 0.667 | 0.625 |
| lexical | 1 | Semantic | 1.000 | 1.000 | 1.000 | 1.000 |
| lexical | 1 | BM25 | 0.000 | 1.000 | 1.000 | 0.500 |
| lexical | 1 | Hybrid | 1.000 | 1.000 | 1.000 | 1.000 |
| mixed | 1 | Semantic | 1.000 | 1.000 | 1.000 | 1.000 |
| mixed | 1 | BM25 | 1.000 | 1.000 | 1.000 | 1.000 |
| mixed | 1 | Hybrid | 1.000 | 1.000 | 1.000 | 1.000 |

The `conceptual` category is a regression relative to semantic on these two queries: hybrid's recall@3 and MRR are lower than semantic's. BM25 and semantic remain stronger at different parts of the same small set. This is why the strategy is additive rather than a replacement.

### Identifier checks

| Check | Observed |
|---|---|
| Identifier/mixed queries expected to match | 8 |
| Hybrid identifier found | 8 / 8 (100%) |
| Top-1 relevant on those queries — semantic | 5 / 8 (62.5%) |
| Top-1 relevant on those queries — BM25 | 7 / 8 (87.5%) |
| Top-1 relevant on those queries — hybrid | 8 / 8 (100%) |
| Missing/boundary identifier queries | 6 |
| Hybrid false exact-match claims | 0 / 6 (0%) |
| Hybrid returned any results on missing identifiers | 0 / 6 (0%) |
| Semantic returned results on missing identifiers | 6 / 6 (100%) |
| BM25 returned results on missing identifiers | 0 / 6 (0%) |

The semantic percentages are not false "exact match" claims; semantic search has no identifier concept and returns nearest passages. The comparison shows why a separate identity check matters. The hybrid strategy rejected all six missing or partial references, including `SPEC-452`, `SPEC-48`, `PX-48`, `CAL-SPEC-1`, `SPEC-4820` and `CAL-999`.

The unrelated query `how to cook pasta` still produced results under all three methods: semantic and hybrid returned nearest passages, and BM25 returned lexical matches. There is no relevance threshold and no automatic abstention. Identifier absence is the only hard rejection path.

## Manual reproduction of SPEC-482 and SPEC-452

Start the application from the repository root. See [RUN-AND-TEST.md](RUN-AND-TEST.md) for complete prerequisites, model setup and offline operation.

```sh
# Terminal 1: backend
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

In Terminal 2, from the repository root, create the frontend's optional `.env.local` and start the interface:

```sh
# Terminal 2: configure the server-side proxy target and start Next.js
cat > frontend/semanticbench-ui/.env.local <<'EOF'
BACKEND_URL=http://127.0.0.1:8080
EOF
cd frontend/semanticbench-ui
npm run dev
```

Open `http://localhost:3000`. Choose **Compare all three**, then:

1. Search for `SPEC-482`. The hybrid column shows `QIN-001`, the **EXACT ID** badge and `Exact identifier match: SPEC-482`. The semantic column still shows its own nearest results and the BM25 column shows `QIN-001`. The overlap panel reports pairwise overlap among all three columns.
2. Search for `SPEC-452`. The hybrid column shows no cards and the message `No exact identifier match for SPEC-452 in the indexed collection.` The semantic column remains populated; the BM25 column is empty. This is the required distinction between a semantic nearest neighbor and an identity claim.

Direct API reproduction without the browser:

```sh
curl -sS -X POST http://127.0.0.1:8080/api/search/hybrid \
  -H 'Content-Type: application/json' \
  -d '{"query":"SPEC-482","top_k":5}'

curl -sS -X POST http://127.0.0.1:8080/api/search/hybrid \
  -H 'Content-Type: application/json' \
  -d '{"query":"SPEC-452","top_k":5}'

curl -sS -X POST http://127.0.0.1:8080/api/search/compare-all \
  -H 'Content-Type: application/json' \
  -d '{"query":"SPEC-452","top_k":5}'
```

The third request should have `semantic.returned_count` greater than zero, `hybrid.returned_count` zero, and both `bm25` and `hybrid` absent of result cards in the browser; the hybrid identifier object has `found: false` and a message. The original `compare` endpoint remains available and still contains only semantic and BM25.

## Automated tests

The following commands were run for this phase. Use the repository root and export the cache variables first:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
```

New backend coverage:

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test hybrid
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test api
```

`tests/hybrid.rs` checks identifier extraction, case normalization, non-identifier hyphenated words, query modes, document-ID matching, title/text matching, compound identifiers, multiple constraints and negative/partial identifiers. `tests/api.rs` checks the real hybrid and compare-all endpoints through the Axum router, including the missing-identifier path where semantic results remain available.

At the Phase 09 verification, the full suite passed 16 tests (4 API, 4 BM25, 1 embeddings, 3 hybrid, 2 parity, 2 search). Phase 10 later added source/config, directory-loader, directory-API, startup and BM25 coverage, and Phase 11 added chunking, dataset and heading-API coverage; the Phase 11 suite had 42 tests; the Phase 15B/16 suite has 85. See [RUN-AND-TEST](RUN-AND-TEST.md). Formatting and Clippy passed:

```sh
cargo fmt --manifest-path backend/Cargo.toml --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings
```

From `frontend/semanticbench-ui`, with a Next.js server at the configured `TEST_BASE_URL`:

```sh
npm run typecheck
npm run lint
npm run build
npm run test:fixtures
```

At the Phase 09 verification, the fixture/unit suite passed 10 tests (8 fixture + 2 unit). Phase 10 and Phase 11 keep 11 (9 fixture + 2 unit), including directory-collection, Markdown-safety, active-chunking and passage-context checks. The integrated browser suite still has two tests and requires the Rust backend on port 18080 and Next.js on port 13000 with `BACKEND_URL=http://127.0.0.1:18080`:

```sh
npm run test:integration
```

Both integrated tests passed against the development and production Next.js servers: the original semantic/BM25 browser workflow and the new hybrid/compare-all identifier workflow. The latter checks exact `SPEC-482` matching, the missing `SPEC-452` message while semantic results remain, and hybrid-only `CAL-SPEC-17` retrieval. Integration tests use the same ports as [RUN-AND-TEST.md](RUN-AND-TEST.md) Section I. The normal application was also verified on backend 8080 and frontend 3000 using `.env.local`.

The benchmark command is shown above. It writes the complete per-query rankings and summary to [benchmarks/chapter-09-comparison.json](../benchmarks/chapter-09-comparison.json).

## Prompt record

The Phase 09 prompt is present in the current tree as [prompts/09-identifier-aware-hybrid-retrieval.md](../prompts/09-identifier-aware-hybrid-retrieval.md). The independent Phase 15 audit at `b16060d` found the committed file empty (SB-AUD-002). The restored text was supplied by the product owner and addresses Phase 09; its historical provenance is not independently verified. It is not labeled as an authenticated original. See [prompts/README](../prompts/README.md) and the [Phase 15 audit](../docs/audit/README.md).

## Remaining limitations

- The corpus is small, synthetic and frozen; the 18-query set is not a statistically meaningful benchmark. The label reuse for conceptual queries and the new identifier labels are documented, not independent human relevance judgments.
- The identifier grammar is intentionally narrow: ASCII, hyphenated, letter-starting tokens with a digit. It is not a general entity linker. Directly adjacent Unicode alphanumeric characters can prevent an otherwise ASCII-looking substring from being recognized; this is the preserved policy, not a silent normalization rule. A reference that appears only in heading context is not exact source evidence.
- Matching is exact at the token level. `SPEC-482` does not match `SPEC-4820`, `CAL-SPEC-17` does not match `SPEC-17`, and similar numbers are distinct.
- Document IDs, titles and passage text are searched for identifiers. This is a hybrid-only addition; semantic and BM25 behavior remains unchanged. New passages per document would require rechecking how identifier matches are assigned.
- RRF uses a fixed `k = 60` and equal semantic/BM25 weight. No tuned weights or thresholds are claimed; the current corpus is too small to justify them.
- Multiple identifiers are combined with AND. Boolean query syntax, OR semantics, ranges and fuzzy identifier matching are not implemented.
- The hybrid score is an RRF score and must not be compared numerically with cosine similarity or BM25 scores. Component ranks are exposed to make the fusion understandable.
- Unrelated natural-language queries still return results from semantic/BM25/hybrid because there is no relevance threshold. Only an unsatisfied identifier constraint produces an explicit rejection.
- Latency is measured in one local process with repeated warm queries. Model loading, HTTP transport and concurrent load are outside that measurement. Hybrid costs include semantic inference except when an identifier constraint is unsatisfied and the query returns before embedding.
- The integration test's direct backend URL is still hardcoded to `http://127.0.0.1:18080`; changing that test's backend port is not environment-configurable.
- No LLM answer generation, external inference, vector database or fine-tuning is introduced.

## Recommended next research phase

The next useful step is a larger, independent evaluation set over the same frozen corpus or a broader public dataset, with identifier, paraphrase, mixed and no-answer categories reported separately. After that, investigate whether identifier-aware retrieval can be expressed as a reusable constraint layer rather than a separate strategy, and test whether RRF weights or per-field identifier evidence help without tuning on the final labels.
