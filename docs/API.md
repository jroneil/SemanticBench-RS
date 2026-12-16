# API reference

The Rust Axum service exposes a small read-only retrieval API. The Next.js interface talks to it through a same-origin proxy; the browser does not call the backend directly. The default backend is `http://127.0.0.1:8080`. The API is unauthenticated and intended for local educational use.

All request bodies are JSON with `Content-Type: application/json`. `SearchRequest` accepts only `query` and `top_k`; unknown fields are rejected. `top_k` is `1..=50`, queries are non-empty and at most 2048 UTF-8 bytes, and the request body limit is 8192 bytes.

## GET /api/health

Readiness response:

```json
{"bm25_ready":true,"model_ready":true,"semantic_ready":true,"status":"ok"}
```

## GET /api/info

Returns the active collection and startup state. It does not expose absolute filesystem paths.

Representative fields:

- `version`, `model`, `revision`, `dimensions`
- `dataset_id`, `collection_name`, `source_type`, `supported_file_types`
- `document_count`, `passage_count`, `index_ready`, `index_build_ms`
- `index_lifecycle` — schema version, initialization mode, cache-probe compatibility, validation, index identity, build timestamp, initialization time, disk footprint
- `last_index_operation` — persisted build/load metadata: mode, previous index/source, fallback reason, document changes, passage/embedding counts, duration and source-revalidation state
- `chunking` — strategy, max tokens and overlap
- `tail_balancing`, `context_enrichment`, `context_statistics`, `context_budget_policy`
- `passage_transform_version`, `methods`, `bm25_parameters`, `index_format_versions`

`index_lifecycle` describes the active startup. `last_index_operation` describes the persisted build or update that produced the active index and may be older than the current process. In the synthetic demonstration, `last_index_operation` is `null` because the synthetic indexes are not directory-cache generations.

## POST /api/search/semantic

Request:

```json
{"query":"vendor sent us bad parts","top_k":5}
```

Response shape:

```json
{
  "query": "vendor sent us bad parts",
  "method": "semantic",
  "top_k": 5,
  "returned_count": 5,
  "score_meaning": "cosine similarity",
  "results": [
    {
      "rank": 1,
      "document_id": "...",
      "passage_id": "...",
      "title": "...",
      "passage_text": "...",
      "score": 0.61,
      "relative_path": "optional for directory documents",
      "passage_metadata": {}
    }
  ],
  "timings": {
    "query_processing_ms": 0.0,
    "query_embedding_ms": 0.0,
    "ranking_ms": 0.0,
    "total_ms": 0.0
  }
}
```

The semantic query is framed through the real tokenizer and rejected if it exceeds 256 tokens. The embedding is generated locally by the pinned model. `score_meaning` is `cosine similarity`; the score is not a probability.

## POST /api/search/bm25

Same request and response shape, with `method: "bm25"` and `score_meaning: "BM25 relevance score"`. BM25 uses term frequency, inverse document frequency and length normalization with `k1 = 1.2` and `b = 0.75`. Its score is not comparable to cosine similarity.

## POST /api/search/hybrid

Same request shape. The response includes the identifier state and hybrid hits:

```json
{
  "query": "SPEC-482",
  "method": "hybrid",
  "top_k": 5,
  "returned_count": 5,
  "score_meaning": "RRF score (k=60, higher is better)",
  "identifier": {
    "mode": "...",
    "identifiers": ["SPEC-482"],
    "found": true,
    "message": null
  },
  "results": [
    {
      "rank": 1,
      "document_id": "...",
      "passage_id": "...",
      "title": "...",
      "passage_text": "...",
      "score": 0.032,
      "identifier_match": true,
      "semantic_rank": 1,
      "bm25_rank": 2,
      "relative_path": "optional",
      "passage_metadata": {}
    }
  ],
  "timings": {}
}
```

The RRF score is a fused rank score, not a similarity or BM25 score. The identifier map reads source document IDs, titles and original passage text. Heading context can make a reference visible to semantic/BM25 ranking, but it does not create an exact match.

Identifier extraction is deliberately narrow: candidates are ASCII alphanumeric segments, hyphen-separated, beginning with an ASCII letter and containing a digit. Directly adjacent Unicode alphanumeric characters join the same candidate and make it invalid, so `éSPEC-482` and `SPEC-482é` do not activate the exact-identifier constraint. `SPEC-4820` and `SPEC-48` are distinct identifiers, not matches for `SPEC-482`. A query with no recognized identifier is an ordinary lexical/conceptual query; identifier-like text that does not satisfy the extraction rules is also treated as ordinary text. See [Phase 09](09-identifier-aware-hybrid-retrieval.md#identifier-recognition) and [Chapter 09](../tutorial/09-identifier-aware-hybrid-retrieval.md).

## POST /api/search/compare

Runs semantic and BM25 against the same query and returns both:

```json
{
  "query": "...",
  "semantic": {},
  "bm25": {},
  "total_ms": 0.0
}
```

## POST /api/search/compare-all

Runs all three and returns:

```json
{
  "query": "...",
  "semantic": {},
  "bm25": {},
  "hybrid": {},
  "total_ms": 0.0
}
```

This is the endpoint used by the three-column comparison workspace. The missing-identifier case keeps the semantic results visible while the hybrid `identifier.found` state reports the absence.

## GET /api/documents

Returns all active collection documents as `id`, `title` and optional normalized `relative_path`. Directory paths are relative to the configured root.

## GET /api/documents/{id}

Returns the complete active document record: ID, title, source text and optional document metadata. Unknown IDs return 404 with `{"error":"document not found"}`.

## Errors

Errors use `{"error":"..."}`:

- 400 — invalid JSON, empty/too-long query, invalid `top_k`, or unknown request fields.
- 404 — unknown endpoint or document.
- 405 — unsupported method.
- 413 — request body exceeds 8192 bytes.
- 503 — semantic inference capacity is full (`SEMANTIC_CONCURRENCY`) or a component is unavailable.

The Rust backend has no page at `/`; the browser interface is the Next.js server. There is no upload, arbitrary filesystem browse, benchmark HTTP endpoint or authentication endpoint in this application. The benchmark exercises are offline examples; see the [benchmark methodology](BENCHMARK-METHODOLOGY.md).

## Passage provenance

Directory results can include `relative_path` and `passage_metadata`. Passage metadata carries optional section context: section heading, parent heading path, one-based source line range, content token count, chunking strategy, tail-balanced flag and, when enabled, separate semantic/BM25 inputs and context diagnostics. The original passage text remains `passage_text`.

## Executable examples

```sh
curl -sS http://127.0.0.1:8080/api/health
curl -sS http://127.0.0.1:8080/api/info | jq .
curl -sS http://127.0.0.1:8080/api/documents | jq '.[:3]'
curl -sS http://127.0.0.1:8080/api/documents/<ID> | jq .
curl -sS -X POST http://127.0.0.1:8080/api/search/compare-all \
  -H 'content-type: application/json' \
  -d '{"query":"SPEC-482","top_k":5}' | jq .
```

The interface uses the same API through `/api/backend/...`. See [RUN-AND-TEST.md](RUN-AND-TEST.md) for the complete setup and acceptance sequence.
