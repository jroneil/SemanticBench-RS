# Phase 10 — Configurable Document Directory

> **Privacy and reproducibility (Phase 16A).** Private query text, source paths and identifiers in this historical acceptance record have been replaced with anonymous labels in the current tree. The measurements remain historical observations on an unavailable private collection, not reproducible public results. Private references remain in Git history; see the [history assessment](PHASE-16A-HISTORY-ASSESSMENT.md). For reproducible public experiments, use the [synthetic chunking collection](../datasets/chunking/README.md).


Status: Implemented and verified on 2026-12-14. Starting revision: `10144c9`.

This phase extends SemanticBench from a fixed synthetic manufacturing dataset into a local retrieval application that can index a configured directory of Markdown and plain-text files. The original demonstration collection remains the default. The design, commands and verification results are recorded here. The tutorial chapter [Chapter 10](../tutorial/10-configurable-document-directory.md) now teaches the directory contract; this guide remains the detailed historical reference.

> Phase 11 update: directory chunking is now configurable. Heading-aware 128-token/zero-overlap chunking became the directory default after the Phase 11 evaluation; fixed-token 128/0 remains the Phase 10 comparison baseline. The Phase 10 measurements and transcript below remain the historical record. See [Phase 11](11-heading-aware-chunking.md) for the chunking configuration and benchmark.

## 1. What changed

- Added `DOCUMENT_SOURCE`-based selection between the bundled synthetic dataset and a configured local directory.
- Added a read-only recursive directory loader for `.md` and `.txt` files with path, metadata, safety and determinism rules.
- Added in-memory semantic, BM25 and hybrid index construction for directory collections at backend startup.
- Extended the API, search responses and document endpoints with collection, source metadata and relative source paths.
- Extended the frontend with active-collection information, source paths, collection metadata and safe Markdown rendering.
- Preserved the synthetic dataset, its existing semantic/BM25 indexes, the hybrid ranking algorithm and the committed Phase 09 benchmark.

The implementation reuses the existing `search::Passage` representation and existing embedding, BM25 and hybrid ranking code. No generative model, external inference service, vector database, PDF/Word parser or filesystem browser was added.

## 2. Default demonstration mode

`DOCUMENT_SOURCE` defaults to `synthetic`. With no document environment variables, the backend loads `datasets/manufacturing/documents.json` and the existing generated semantic and BM25 indexes, exactly as before. No external document directory is required.

Start the demonstration backend from the repository root:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
unset DOCUMENT_SOURCE DOCUMENT_ROOT DATASET_NAME DOCUMENT_EXCLUDE
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

Observed startup on the verification machine:

```text
source: synthetic; collection: synthetic-manufacturing-v1; documents: 48; passages: 48
startup: model 128.63 ms; indexes 261.98 ms; total 390.73 ms; listening 127.0.0.1:8080
```

The backend logs `source: synthetic` and the demonstration collection name. `GET /api/info` reports:

- `source_type: "synthetic"`
- `collection_name: "synthetic-manufacturing-v1"`
- `supported_file_types: ["json"]`
- `document_count: 48`, `passage_count: 48`
- `index_ready: true`
- `index_build_ms: null` (the persisted indexes are loaded, not rebuilt)

The semantic, BM25 and hybrid methods, all example queries, the document browser and the complete-source-document view remain available. The committed `chapter-09` benchmark remains the synthetic benchmark.

`backend/tests/startup.rs` starts this mode in a child process with the document variables removed and checks `/api/health` and `/api/info`. That is the automated acceptance test for starting without additional configuration.

## 3. Directory mode

Directory mode is selected with environment variables. It requires no source-code change:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
DOCUMENT_SOURCE=directory \
DOCUMENT_ROOT=/path/to/project/docs \
DATASET_NAME=my-project-docs \
DOCUMENT_EXCLUDE=drafts,generated,*.draft.md \
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

`DOCUMENT_ROOT` may be absolute or relative to the backend process working directory. `DATASET_NAME` is optional; it defaults to the root directory name. `DOCUMENT_EXCLUDE` is optional. The configured root is read-only from the application's point of view.

The example configuration file is [`backend/document-source.example.env`](../backend/document-source.example.env). The backend reads process environment variables only and does not load this file automatically. A typical local workflow is:

```sh
cp backend/document-source.example.env /tmp/semanticbench-docs.env
# Edit /tmp/semanticbench-docs.env: select directory mode and set DOCUMENT_ROOT.
set -a
. /tmp/semanticbench-docs.env
set +a
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

### Configuration variables

| Variable | Mode | Default | Behavior |
|---|---|---|---|
| `DOCUMENT_SOURCE` | Both | `synthetic` | Selects `synthetic` or `directory`. Matching is case-insensitive. Other values fail startup. |
| `DOCUMENT_ROOT` | Directory | Required | Root of the local document collection. Absolute or relative to the backend working directory. Missing, inaccessible or non-directory values fail startup. |
| `DATASET_NAME` | Directory | Root directory name | Collection identifier reported by the API and UI. |
| `DOCUMENT_EXCLUDE` | Directory | None | Comma-separated exclusion patterns matched against relative path components and full relative paths. Hidden paths are always excluded. |
| `DATASET_PATH` | Synthetic | Built-in JSON path | Synthetic corpus override. Ignored in directory mode. |
| `SEMANTIC_INDEX_PATH` | Synthetic | Built-in semantic index path | Synthetic semantic index override. Ignored in directory mode. |
| `BM25_INDEX_PATH` | Synthetic | Built-in BM25 index path | Synthetic BM25 index override. Ignored in directory mode. |

`SEMANTIC_CONCURRENCY`, `LISTEN_ADDRESS` and `PORT` retain their existing behavior. `SEMANTIC_CONCURRENCY` accepts 1–64.

Configuration is resolved once at startup. Directory mode ignores the synthetic path variables, and synthetic mode ignores the directory-only variables. A directory failure never falls back to the synthetic collection. Returning to demonstration mode requires only setting `DOCUMENT_SOURCE=synthetic` (or removing the variables) and restarting the backend.

The Next.js server's `BACKEND_URL` is separate from these backend variables. It is still configured in the frontend process environment or `frontend/semanticbench-ui/.env.local` as described in [RUN-AND-TEST](RUN-AND-TEST.md). The frontend uses the same proxy regardless of source mode.

## 4. Directory discovery and safety

The loader is implemented in `backend/src/source.rs`. A minimal loader-only demonstration is [`backend/examples/simple_directory.rs`](../backend/examples/simple_directory.rs): it uses the public chunking fixture, shows `.md`/`.txt` inclusion, relative paths, document IDs, provenance, deterministic ordering and an exclusion without loading the model. The integrated application below adds chunking, embeddings, retrieval and persistence.

Discovery rules:

- Recursively discover `.md` and `.txt` files. Unsupported file types are ignored.
- Paths are normalized to `/` separators and processed in deterministic lexicographic order by relative path.
- Hidden files and hidden directories (any component beginning with `.`) are ignored.
- `DOCUMENT_EXCLUDE` uses comma-separated glob patterns with `*` and `?`; `*` does not cross `/`. Patterns are matched against relative path components and the full relative path.
- Symbolic links are skipped. The configured root is canonicalized, and each discovered regular file is checked to remain under that root. Path traversal is therefore rejected by construction.
- Source files are read only. Nothing under `DOCUMENT_ROOT` is modified.
- Empty files and files with no searchable tokens are skipped with a startup warning. Missing, unreadable or invalid-UTF-8 files fail startup explicitly.
- If no indexable documents remain, startup fails with an explicit empty-collection error.

Document identity and metadata:

- Document IDs are generated from a URL-safe slug and an FNV-1a 64-bit hash of the normalized relative path, in the form `doc-<slug>-<16hex>`. Duplicate filenames in different directories therefore remain distinct and stable across restarts.
- The title comes from the first Markdown H1 heading when present; otherwise it is the filename stem.
- Metadata preserves the document ID, title, filename, normalized relative path, extension, byte size and FNV-1a content hash. The metadata is carried into `/api/documents/{id}`; the document list and search results include the relative source path.
- Absolute filesystem paths are not returned by the public API.

## 5. Passage and index lifecycle

Directory mode reuses the existing passage representation. Passages retain their `document_id`, title, ordinal and `passage_id` in the form `<document_id>:<ordinal>`.

- Semantic segmentation uses the existing chunker with a 128-token maximum and zero overlap in directory mode. The synthetic mode retains its existing 128-token/16-token overlap configuration.
- The chunker's retokenization guard was corrected so that a split-word boundary that retokenizes over the token budget reduces the boundary and retries instead of failing startup. This is a segmentation fix, not a ranking change. It prevents long real-world documents from aborting indexing and does not silently truncate content. The existing synthetic documents do not trigger this guard.
- BM25 for directory mode is built from exactly the same semantic passages through `bm25::Index::build_from_passages`. The semantic and BM25 indexes are checked for aligned passage content at startup. Passages that contain no BM25-searchable tokens (for example, table-formatting segments) are retained for semantic/document continuity and accepted by the passage builder as zero-length lexical entries. The synthetic BM25 `build` path retains its original behavior for a wholly searchless document.
- Hybrid mode builds its identifier map from those same in-memory passages; its RRF fusion and exact-identifier constraint are unchanged.
- Directory indexes are built in memory at backend startup. The synthetic semantic and BM25 index files are not used and no directory index is persisted. This prevents a stale persisted index from being associated with a different source.
- Startup reports discovery counts and duration, the beginning of in-memory index construction, the active collection and the indexing duration. Readiness/HTTP binding happens only after the active indexes are available.

No source mode can mix with another. A process has exactly one active collection.

## 6. API behavior

The existing endpoints are unchanged; directory mode adds fields:

- `GET /api/health`: unchanged readiness booleans. The server does not bind until all active indexes exist.
- `GET /api/info`: adds `collection_name`, `source_type`, `supported_file_types`, `index_ready` and `index_build_ms`. `index_build_ms` is numeric in directory mode and `null` in synthetic mode.
- `GET /api/documents`: adds `relative_path` to each summary (null for synthetic documents).
- `GET /api/documents/{id}`: directory documents carry `metadata` with the preserved fields; synthetic documents retain their existing shape.
- `POST /api/search/semantic|bm25|hybrid|compare|compare-all`: directory result records include `relative_path`. Ranking and timing fields are unchanged.

Example directory collection info from a small verification collection:

```json
{
  "source_type": "directory",
  "collection_name": "phase10-acceptance",
  "supported_file_types": ["md", "txt"],
  "document_count": 3,
  "passage_count": 3,
  "index_ready": true,
  "index_build_ms": 133.022779
}
```

Example document list entries:

```json
[
  {
    "id": "doc-readme-md-3f15cf6f633a5d62",
    "relative_path": "README.md",
    "title": "Demonstration Notes"
  },
  {
    "id": "doc-guides-inspection-md-31866aff5839daee",
    "relative_path": "guides/inspection.md",
    "title": "Inspection Failure"
  }
]
```

## 7. Next.js interface

The interface maintains its existing layout and visual design and adds:

- An active-collection line on the search page with the collection name, source type, document count and passage count.
- Collection information in **About this lab**: collection name, source type, supported file types, indexed documents and passages, index readiness, embedding model, index build duration when available, methods, hybrid strategy, BM25 parameters and index versions.
- Hiding of the synthetic manufacturing example-query buttons while a directory collection is active; the example panel explains why they are hidden.
- Relative source paths on search result cards for directory documents.
- Document-browser support for directory documents, including filtering by path, ID or title and display of the preserved metadata.
- Safe Markdown rendering with `react-markdown` and `skipHtml`. Raw HTML is not rendered, and link URLs are limited to `http:`, `https:` and `mailto:` by a URL transform. Text files are shown as preformatted text.
- No directory picker, upload, or arbitrary filesystem browsing.

The complete-document view shows the title, relative source path, ID, filename, extension, size, content hash and the source content. The existing `/example` page still exercises the API through the proxy.

## 8. Starting and verifying the application

### 8.1 Start the backend

Synthetic demonstration mode:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

Directory mode: use the directory command in Section 3. Large directories can take noticeably longer before `/api/health` responds; the process does not bind the port until indexing has completed. Keep the terminal open.

For a three-document verification collection (started on temporary port 18083 so the normal 8080 instance could remain running), observed startup was:

```text
documents: discovered 3 documents from 3 candidate files in 0.13 ms; skipped empty 0, unsupported 0, hidden 0, excluded 1, symlinks 0
indexing: building semantic, BM25 and hybrid indexes in memory for 3 documents
source: directory; collection: phase10-acceptance; documents: 3; passages: 3
index build: 133.02 ms
startup: model 114.31 ms; indexes 133.02 ms; total 247.34 ms; listening 127.0.0.1:18083
```

### 8.2 Configure the frontend

From `frontend/semanticbench-ui`, an optional `.env.local` sets the backend address used by the Next.js proxy:

```sh
cd frontend/semanticbench-ui
cat > .env.local <<'EOF'
BACKEND_URL=http://127.0.0.1:8080
EOF
```

Use `KEY=value` lines only. If the backend uses another port, change `BACKEND_URL` and restart Next.js. The file is ignored by Git.

### 8.3 Start the frontend

```sh
cd frontend/semanticbench-ui
npm run dev
```

Open <http://localhost:3000>. The backend is API-only; <http://127.0.0.1:8080/> returns `{"error":"endpoint not found"}`.

### 8.4 Verify readiness and the active collection

```sh
curl -sS http://127.0.0.1:8080/api/health
curl -sS http://127.0.0.1:8080/api/info
```

Expected: health reports `semantic_ready`, `bm25_ready` and `model_ready` as `true`. Info identifies the active collection and, in directory mode, reports the directory source type, file types, counts and index build duration. The backend logs discovery, indexing and startup measurements; the port is not open before the indexes are available.

### 8.5 Search local documentation

Use the browser search form and select **Compare all three** for semantic, BM25 and hybrid results. Query terms should come from the configured documents. The synthetic example buttons are hidden in directory mode; enter a query directly.

For a direct API check:

```sh
curl -sS -X POST http://127.0.0.1:8080/api/search/compare-all \
  -H 'content-type: application/json' \
  -d '{"query":"receiving inspection","top_k":5}'
```

The result records contain `relative_path`; the semantic, BM25 and hybrid sections use their existing ranking fields. Scores use different scales.

### 8.6 Open a complete source document

Click a result title, or use **Documents**, filter by path/ID/title and select a document. The complete-source view displays the source content and, for directory documents, the relative path and preserved metadata. Markdown is rendered without raw HTML or scripts.

### 8.7 Automated verification commands

From the repository root with the model cached:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo test --release --manifest-path backend/Cargo.toml --locked --offline
cargo fmt --manifest-path backend/Cargo.toml --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings
```

Directory-specific targets:

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test directory
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test directory_api
cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test startup
```

Frontend:

```sh
cd frontend/semanticbench-ui
npm run typecheck
npm run lint
npm run build
npm run test:fixtures
```

The integrated browser procedure uses test ports 18080/13000; see [RUN-AND-TEST](RUN-AND-TEST.md). The synthetic benchmark command remains:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example benchmark_hybrid -- /tmp/chapter-09-comparison.json
```

Writing to `/tmp` avoids overwriting the committed benchmark when inspecting a run. See [Phase 09](09-identifier-aware-hybrid-retrieval.md) for the benchmark protocol.

## 9. Automated test coverage

At the Phase 10 verification, the Rust suite contained 33 tests: 6 source-configuration unit tests, 4 API tests, 5 BM25 tests, 5 directory-loader tests, 1 directory API test, 1 embedding test, 3 hybrid tests, 2 parity tests, 3 search tests and 3 startup tests. Phase 11 adds chunking, dataset and heading-API coverage; the Phase 11 suite had 42 tests; the Phase 15B/16 suite has 85. See [RUN-AND-TEST](RUN-AND-TEST.md).

Directory coverage includes recursive discovery, nested Markdown and text files, duplicate filenames, stable identifiers, unsupported files, empty files, missing and non-directory roots, unreadable files, invalid UTF-8, long unbroken text, symbolic links, source-document retrieval, semantic/BM25/hybrid retrieval, collection isolation and the default demonstration startup. The directory API test builds a temporary in-memory collection and asserts that synthetic identifiers such as `CAL-002` are not found.

At Phase 11 the frontend fixture/unit suite had 11 tests; the current Phase 15B/16 suite has 12, including a directory-collection test that verifies hidden synthetic examples, active collection information, search result source paths, document metadata and safe Markdown rendering. The two real-backend integration tests remain in `tests/integrated.spec.ts`.

## 10. Real-world acceptance

On 2026-12-14 the directory source was tested read-only against an existing local private development collection documentation tree, using `DATASET_NAME=private-docs`. The source tree was not copied into this repository, committed, or published. The acceptance collection was started on a temporary port (18082) so the normal 8080 synthetic instance could remain available.

> **Sanitization note.** The historical private-collection references in this section use anonymous labels (`PRIVATE-Q###`, `PRIVATE-SOURCE-###`, `PRIVATE-ID-###`). Private source paths, filenames, query text and document descriptions were replaced or generalized; the private collection is not distributed. All measured counts, timings and qualitative conclusions are preserved.

The final run indexed **1,126 documents** and **16,612 passages**. Discovery skipped 414 unsupported file entries and reported zero hidden, excluded, symlinked or empty files. Discovery took **129.37 ms**, model loading took **105.28 ms**, and the in-memory semantic/BM25/hybrid build took **682,763.78 ms** (about 11.4 minutes). Startup reported **682,872.32 ms** total. The HTTP port was not bound until the build completed.

The first full attempts exposed two real-document integration defects, both fixed before the final run:

- Eight Markdown files contained token boundaries where a split word retokenized over the configured budget. The chunker now reduces the boundary instead of rejecting the document; this is recorded in Section 5.
- Four generated passages contained no BM25-searchable tokens (for example, table-formatting segments). The directory BM25 builder now retains them as zero-length lexical passages aligned with the semantic index.

### Query observations

Six prompt-derived queries were issued through `/api/search/compare-all` with `top_k=5`, then the returned source documents were inspected read-only. The hybrid top-ranked result and the qualitative outcome were:

| Query | Hybrid top-ranked source path | Assessment |
|---|---|---|
| PRIVATE-Q001 | `<private-collection>/PRIVATE-SOURCE-001` | Directly relevant: the returned passage contained the expected operational scenario and outcome. Semantic also ranked an implementation document first. |
| PRIVATE-Q002 | `<private-collection>/PRIVATE-SOURCE-002` | Relevant technical evidence: the passage covered failure handling, fail-closed disposition and acceptance gates. The more process-oriented user-guide explanation was not in the hybrid top five. |
| PRIVATE-Q003 | `<private-collection>/PRIVATE-SOURCE-003` | Partially relevant at rank 1: it discusses role scope and open access-control decisions. The access-control requirements document with role, permission and assignment content was hybrid rank 3. |
| PRIVATE-Q004 | `<private-collection>/PRIVATE-SOURCE-004` | Directly relevant: the operational screen entry covers the approval workflow; the user guide also appeared at hybrid rank 2. |
| PRIVATE-Q005 | `<private-collection>/PRIVATE-SOURCE-005` | Directly relevant: the passage describes the recovery procedure. The recovery runbook appeared in the hybrid top five and ranked first in BM25. |
| PRIVATE-Q006 | `<private-collection>/PRIVATE-SOURCE-006` | Partially relevant at rank 1: the returned summary lists remaining work. The release-readiness summary with priority blockers appeared at hybrid rank 4, and the roadmap at rank 5. |

The top five hybrid results contained relevant source material for all six queries. Top-ranked results were most direct for PRIVATE-Q001, PRIVATE-Q004 and PRIVATE-Q005. For PRIVATE-Q003 and PRIVATE-Q006, the most explanatory documents appeared lower in the top five; the collection is useful for discovery, but ranking quality on this unlabeled documentation tree is not established.

Identifier and isolation checks also ran against the same collection:

- `PRIVATE-ID-001` produced `identifier.mode=identifier_only`, `found=true`, and returned passages from `<private-collection>/PRIVATE-SOURCE-011`, where that identifier is defined.
- `CAL-002` produced `found=false`, no results, and the explicit message `No exact identifier match for CAL-002 in the indexed collection.` This confirms that the synthetic demonstration collection was not loaded.
- `GET /api/documents/<returned-id>` returned the source document with `filename`, `relative_path`, `extension`, `size_bytes` and `content_hash`. No absolute filesystem path appeared in `/api/info`, `/api/documents` or the captured search responses.

The same collection was checked through the production frontend on a temporary port:

- The active-collection line showed `private-docs`, `local directory`, 1,126 documents and 16,612 passages.
- The synthetic example-query groups were not rendered; the example panel showed the collection note instead.
- A compare-all search rendered 15 result cards with relative source paths.
- Opening a source document displayed its metadata and Markdown content; no raw `<script>` element was present.

Observed warm, single-run server timings from the six compare-all requests:

| Measurement | Range | Median |
|---|---|---|
| Semantic total | 70.8–92.6 ms | 80.1 ms |
| BM25 total | 0.84–1.26 ms | 1.11 ms |
| Hybrid total | 78.0–100.2 ms | 90.4 ms |
| Compare-all total | 152.7–197.2 ms | 170.4 ms |

These are local-process observations, not a controlled benchmark or labeled relevance measurement. No private development collection ground-truth labels, document content or copied source files are included in the repository.

## 11. Limitations

- Directory indexes are rebuilt in memory at every startup; there is no persisted directory index, incremental indexing or filesystem monitoring.
- Large collections have correspondingly long startup times. The verification run took about 11.4 minutes to build the 1,126-document private development collection tree in memory.
- At Phase 10, segmentation used the existing token-based chunker with zero overlap for directory mode. Phase 11 later added configurable heading-aware chunking, overlap experiments and a labeled retrieval evaluation; see [Phase 11](11-heading-aware-chunking.md). Fixed 128/0 remains the Phase 10 comparison baseline.
- Only `.md` and `.txt` are supported. PDF, Word, OCR and complex document pipelines are out of scope.
- Only one collection is active per process. There is no multi-collection API or UI.
- The browser cannot choose directories or browse files. Only files discovered by the backend are available.
- Real-world acceptance is qualitative. No labeled private development collection ground truth is created or claimed.
- The frontend renders a safe subset of Markdown; remote content and unsafe URLs are not treated as trusted. The focus is source-document viewing, not rich document publishing.
- The embedding model, CPU-only inference, chunk limits and hybrid identifier grammar retain their existing limitations.

## 12. Recommended Phase 11 scope (historical)

A focused Phase 11 could evaluate document segmentation rather than expand infrastructure:

1. Add heading-aware chunking and deterministic overlap, measured against labeled queries on a small synthetic documentation collection.
2. Compare chunk sizes, overlap and heading behavior for semantic, BM25 and hybrid results, recording recall/MRR and latency.
3. Decide whether a persisted directory index cache is worth the source-fingerprint and staleness handling it requires.
4. Improve startup progress output for large directory collections, including document/passage counts during indexing.
5. Add a small labeled directory-based evaluation set that can be shared without proprietary content.

That scope would preserve the current default demonstration mode and avoid turning the project into an incremental indexing platform before the chunking and evaluation questions are answered.

Phase 11 implemented the segmentation/evaluation items and added a labeled synthetic documentation collection. Persistent directory indexing and startup optimization were left for Phase 12; see [Phase 11](11-heading-aware-chunking.md).

## 13. Closeout report

- **Starting revision:** `10144c9` (Phase 09 documentation commit).
- **Ending revision:** the commit that contains this guide and the Phase 10 implementation; reported in the session closeout.
- **Files created:** `backend/src/source.rs`, `backend/tests/directory.rs`, `backend/tests/directory_api.rs`, `backend/tests/startup.rs`, `backend/document-source.example.env`, `docs/10-configurable-document-directory.md`, and the pre-existing `prompts/10-configurable-document-directory.md` prompt file.
- **Files modified:** backend API, BM25, hybrid, library, main, search and existing tests; frontend API types, workspace component, styles, lockfile, tests and package manifest; README, architecture, benchmark methodology, implementation status, run-and-test guide, Phase 09 guide, tutorial index and selected tutorial notes; integration-generated screenshots and observations.
- **Architectural decisions:** mode-based source selection; default synthetic source with persisted indexes; in-memory directory semantic/BM25/hybrid build; deterministic source IDs; relative-path-only public API; shared passages for directory BM25; token-safe segmentation and unsearchable-segment handling; safe Markdown rendering; no persisted directory index or directory browser.
- **Configuration decisions:** `DOCUMENT_SOURCE` (default `synthetic`), `DOCUMENT_ROOT`, optional `DATASET_NAME` and `DOCUMENT_EXCLUDE`; synthetic path variables ignored in directory mode; directory variables ignored in synthetic mode; explicit failure without fallback; example configuration file does not auto-load.
- **Demonstration collection:** 48 documents and 48 passages, unchanged, with all existing queries, browser behavior and benchmark functionality.
- **Directory acceptance collection:** 1,126 documents and 16,612 passages; 682,763.78 ms index build (about 11.4 minutes); 129.37 ms discovery; 414 unsupported file entries skipped.
- **Tests:** 33 Rust tests passed; `cargo fmt --check` and Clippy with `-D warnings` passed; frontend typecheck, lint and production build passed; 11 fixture/unit tests passed; 2 real-backend integration tests passed; `npm ci` audited 432 packages with 0 vulnerabilities.
- **Benchmark regression:** the synthetic Phase 09 benchmark metrics, per-query rankings and identifier outcomes are unchanged; only latency/setup timings differed. The committed benchmark file was not overwritten. The integration-regenerated `chapter-08` observations kept identical rankings and overlap counts; only timing samples changed.
- **Real-world acceptance:** read-only and qualitative; relevant source material was present in the hybrid top five for all six queries, with stronger top-rank relevance for PRIVATE-Q001, PRIVATE-Q004 and PRIVATE-Q005. Results are described in Section 10.
- **Limitations:** see Section 11. The main ones are full in-memory rebuilds, no incremental indexing or filesystem watching, no persisted directory index, basic token segmentation, supported Markdown/text only, one active collection and no labeled real-world evaluation.
- **Recommended Phase 11 scope:** the segmentation and evaluation work in Section 12, not additional infrastructure.
