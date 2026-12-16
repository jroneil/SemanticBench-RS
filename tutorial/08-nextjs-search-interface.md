# Chapter 8: Next.js search interface

> **Historical scope.** This chapter belongs to the Chapters 01–08 build sequence. The current checkout includes Phases 09–14. Existing Git checkpoint: `chapter-08`. For the current integrated application, see the [tutorial index](README.md) and the [Phase 14C reconciliation report](../docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md).

## Objectives and prerequisites

Build a local interface for the Chapter 7 Axum API: submit queries, compare ranked passages, open source documents and inspect application information. Complete Chapters 1–7, install Node.js/npm and Rust, and cache the model and dependencies. The existing App Router project lives in `frontend/semanticbench-ui/`. Its lockfile records Next.js 16.5.1, React 19.3.1, TypeScript, Tailwind CSS 4.3.3, ESLint and Playwright 1.66.0. The interface retrieves existing synthetic documents; it does not use a generative model or remote inference.

## A first API integration

The complete [app/example/page.tsx](../frontend/semanticbench-ui/app/example/page.tsx) demonstrates health, information and semantic requests through the typed client:

```tsx
"use client";
import Link from "next/link";
import { useState } from "react";
import { api } from "@/lib/api";
export default function Example() {
  const [output, setOutput] = useState("");
  const [loading, setLoading] = useState(false);
  async function run() {
    setLoading(true);
    try {
      const health = await api.health();
      const info = await api.info();
      const result = await api.search("semantic", "calibration failure", 2);
      setOutput(JSON.stringify({ health, info, result }, null, 2));
    } catch (e) {
      setOutput(e instanceof Error ? e.message : "Request failed");
    } finally {
      setLoading(false);
    }
  }
  return (
    <main className="example">
      <Link href="/">← Back to search</Link>
      <h1>API integration example</h1>
      <p>
        Request health, model information and a semantic search through the
        same-origin proxy.
      </p>
      <button onClick={run} disabled={loading}>
        {loading ? "Loading…" : "Run example"}
      </button>
      <pre>{output}</pre>
    </main>
  );
}
```

The `"use client"` directive marks this page as interactive: state, event handlers and browser fetches belong in a Client Component. The root layout and page are Server Components by default and render the client workspace. `async` functions wait for API responses, JSON carries data between the processes, and `try`/`catch` and `finally` handle errors and loading state. In a local browser run, pressing **Run example** returned health `ok`, model `sentence-transformers/all-MiniLM-L6-v2`, two results and `CAL-002` as the first result. The page displays the complete actual JSON.

## Quick start: start and test the application

The complete standalone guide is [docs/RUN-AND-TEST.md](../docs/RUN-AND-TEST.md). It covers prerequisites, fresh-checkout setup, manual acceptance testing, every API endpoint, each automated test target and troubleshooting. The commands below are enough to run and test the demonstration from this chapter without returning to previous chapters.

You need a stable Rust/Cargo toolchain, Node.js with npm (the installed Next.js requires Node.js 20.9 or newer), and the repository checkout. Python is optional and is needed only to regenerate or test the Chapter 2 reference embeddings. A browser is needed for the interface and Playwright tests; the tests launch `/usr/bin/google-chrome` unless `CHROME_PATH` names another Chrome or Chromium executable.

### One-time setup from the repository root

If you do not already have a checkout, clone it first:

```sh
git clone https://github.com/jroneil/SemanticBench-RS.git
cd SemanticBench-RS
```

From the repository root, fetch the Rust dependencies, download the pinned model into the shared cache, compile the backend and build both indexes. The first pass needs network access for Cargo crates, npm packages and the public model; no Hugging Face token is required. Later runs can be offline.

```sh
cargo fetch --manifest-path backend/Cargo.toml --locked
export HF_HOME="$PWD/reference-python/.cache/huggingface"
unset HF_HUB_OFFLINE
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example simple
cargo build --release --manifest-path backend/Cargo.toml --locked --offline
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example semantic_search -- build
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example bm25_search -- build
(cd frontend/semanticbench-ui && npm ci)
```

Expected: `simple` prints `Embedding dimensions: (3, 384)` and cosine similarities, `semantic_search` prints `Indexed 48 documents, 48 passages, 384 dimensions` and the path `backend/indexes/manufacturing-v1.json`, `bm25_search` prints `Indexed 48 documents, 48 passages` and `index size`, and `npm ci` installs packages and exits 0. The cache under `HF_HOME` is about 88 MB; the generated indexes are ignored by Git. `build` refuses to overwrite an existing index. Reuse the files for an unchanged corpus, or run the same examples with `rebuild` instead of `build` after changing documents or configuration.

### Terminal 1 — Rust backend

From the repository root:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
```

The backend listens on `127.0.0.1:8080` by default and prints a line such as `startup: model 120.30 ms; indexes 225.17 ms; total 345.73 ms; listening 127.0.0.1:8080`. Timings vary. In another terminal, verify it:

```sh
curl -sS http://127.0.0.1:8080/api/health
```

Expected: `{"bm25_ready":true,"model_ready":true,"semantic_ready":true,"status":"ok"}`. If port 8080 is occupied, start with `PORT=18080` and use that port in the health check and in the frontend's `BACKEND_URL`. The Rust server is API-only: opening `http://127.0.0.1:8080/` in a browser returns `{"error":"endpoint not found"}`. The browser interface is the Next.js URL on port 3000.

### Terminal 2 — Next.js frontend

From `frontend/semanticbench-ui`:

```sh
npm run dev
```

Expected: Next.js 16.5.1 prints `Local: http://localhost:3000` and `Ready`. The `npm run dev` script passes `-H 127.0.0.1`, so the listener is loopback; Next.js itself otherwise defaults to `0.0.0.0`. Open `http://localhost:3000`. The sidebar should show **Backend ready**. Keep both terminals running. If the backend is not on 8080, start the frontend with the matching server-side address and, if needed, another port:

```sh
BACKEND_URL=http://127.0.0.1:18080 PORT=3000 npm run dev
```

`BACKEND_URL` is read by the Next.js server and is not a `NEXT_PUBLIC_` browser variable. `PORT` is supported by the Next.js CLI for both `dev` and `start`. The scripts bind to loopback; the application is unauthenticated and its proxy exposes the active collection. Directory collections and persisted indexes can contain sensitive source text. Explicit network exposure is outside this local educational setup and requires a separate design and security review; a loopback backend alone does not protect an externally accessible frontend proxy.

### Optimized frontend build

Stop the development server, then run from `frontend/semanticbench-ui`:

```sh
npm run build
BACKEND_URL=http://127.0.0.1:8080 PORT=3000 npm run start
```

Open `http://localhost:3000`. Rebuild after changing frontend source or `next.config.ts`; `npm run start` passes `-H 127.0.0.1` and serves the existing build. The Rust backend is already compiled with `--release`; its executable is `backend/target/release/semanticbench`.

### Minimal automated verification

From the repository root, the full Rust suite needs the cached model and both indexes and starts no HTTP server. The frontend checks run from `frontend/semanticbench-ui`:

```sh
cargo test --release --manifest-path backend/Cargo.toml --locked --offline
cargo fmt --manifest-path backend/Cargo.toml --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings
```

```sh
cd frontend/semanticbench-ui
npm run typecheck
npm run lint
npm run build
```

The browser tests need running servers and are covered by the complete three-terminal procedure in [docs/RUN-AND-TEST.md](../docs/RUN-AND-TEST.md): `npm run test:fixtures` needs a Next.js server, while `npm run test:integration` needs the Rust backend on 18080 and Next.js on 13000 with `BACKEND_URL=http://127.0.0.1:18080`. Those are test ports, not the normal application defaults of 8080 and 3000. The recorded Chapter 8 verification also used 18080 and 13000 because port 8080 was occupied on that machine. This is a local educational tool, not a public service.

## Same-origin proxy and API contracts

The browser sends requests to `/api/backend/...` on the Next.js origin. This server-side [route handler](../frontend/semanticbench-ui/app/api/backend/[...path]/route.ts) forwards only the supported API paths to Axum; the backend address stays on the server and no CORS setup is necessary:

```ts
import { NextRequest } from "next/server";

async function forward(
  request: NextRequest,
  context: { params: Promise<{ path: string[] }> },
) {
  const { path } = await context.params;
  const route = path.join("/");
  const allowed =
    request.method === "GET"
      ? /^(health|info|documents(?:\/[A-Za-z0-9-]+)?)$/.test(route)
      : /^(search\/(semantic|bm25|compare))$/.test(route);
  if (!allowed)
    return Response.json({ error: "Unknown API endpoint" }, { status: 404 });
  try {
    const base = process.env.BACKEND_URL || "http://127.0.0.1:8080";
    const upstream = await fetch(`${base.replace(/\/$/, "")}/api/${route}`, {
      method: request.method,
      headers: { "content-type": "application/json" },
      body: request.method === "POST" ? await request.text() : undefined,
      cache: "no-store",
      signal: AbortSignal.timeout(15000),
    });
    return new Response(await upstream.text(), {
      status: upstream.status,
      headers: {
        "content-type": "application/json",
        "cache-control": "no-store",
      },
    });
  } catch (error) {
    const timeout = error instanceof Error && error.name === "TimeoutError";
    return Response.json(
      {
        error: timeout
          ? "Backend request timed out"
          : "Backend connection unavailable",
      },
      { status: timeout ? 504 : 503 },
    );
  }
}
export const GET = forward;
export const POST = forward;
```

The proxy forwards the backend status and JSON, times out a backend request after 15 seconds, and returns an error when the connection fails. The browser client has its own 20-second timeout. The [typed client](../frontend/semanticbench-ui/lib/api.ts) declares the actual Rust contracts:

```ts
export type Method = "semantic" | "bm25" | "compare";
export interface Health {
  status: string;
  semantic_ready: boolean;
  bm25_ready: boolean;
  model_ready: boolean;
}
export interface Info {
  version: string;
  model: string;
  revision: string;
  dimensions: number;
  dataset_id: string;
  document_count: number;
  passage_count: number;
  methods: string[];
  bm25_parameters: { k1: number; b: number };
  index_format_versions: { semantic: number; bm25: number };
}
export interface DocumentSummary {
  id: string;
  title: string;
}
export interface Document extends DocumentSummary {
  text: string;
}
export interface SearchResult {
  rank: number;
  document_id: string;
  passage_id: string;
  title: string;
  passage_text: string;
  score: number;
}
export interface Timings {
  query_processing_ms: number;
  query_embedding_ms: number | null;
  ranking_ms: number;
  total_ms: number;
}
export interface SearchResponse {
  query: string;
  method: "semantic" | "bm25";
  top_k: number;
  returned_count: number;
  score_meaning: string;
  results: SearchResult[];
  timings: Timings;
}
export interface Comparison {
  query: string;
  semantic: SearchResponse;
  bm25: SearchResponse;
  total_ms: number;
}
```

The client serializes `{ query, top_k }`, sends JSON with `fetch`, validates response shapes at runtime, surfaces the backend's error message and distinguishes connection and timeout failures. It provides health, info, semantic/BM25/compare search, document list and document detail calls. TypeScript types help at compile time; runtime guards catch a malformed response from another process. Search algorithms and model weights stay in Rust.

## Search form, loading and results

The [SearchWorkspace](../frontend/semanticbench-ui/components/SearchWorkspace.tsx) client component holds the query, method, K, readiness, results and selected document in React state. The form has labeled controls and uses the form submit event, so Enter works. This is the actual submit handler:

```tsx
async function submit(e: React.FormEvent) {
    e.preventDefault();
    if (!query.trim()) {
      setError("Enter a search query.");
      return;
    }
    active.current?.abort();
    const controller = new AbortController();
    active.current = controller;
    setBusy(true);
    setError("");
    try {
      const result = await api.search(method, query, topK, controller.signal);
      if (active.current === controller) setData(result);
    } catch (e) {
      if (
        active.current === controller &&
        !(e instanceof Error && e.name === "AbortError")
      )
        setError(e instanceof Error ? e.message : "Search failed.");
    } finally {
      if (active.current === controller) {
        setBusy(false);
        active.current = null;
      }
    }
  }
```

It rejects blank queries, aborts the previous request and checks that the controller still belongs to the latest request before updating state. An older response cannot replace a newer search. Existing results remain visible while the new request is in flight, and errors appear in an alert. Axum supplies the authoritative byte, token and top-K validation. The example-query buttons only fill the input; rankings come from the backend.

Each result column uses the same component:

```tsx
function ResultColumn({
  title,
  response,
  other,
  open,
}: {
  title: string;
  response: SearchResponse;
  other?: SearchResponse;
  open: (id: string) => void;
}) {
  const otherIds = new Set(other?.results.map((x) => x.document_id));
  return (
    <section className="result-column" aria-label={`${title} results`}>
      <div className="column-head">
        <div>
          <span className={`dot ${response.method}`} /> <strong>{title}</strong>
          <span className="count">{response.returned_count} results</span>
        </div>
        <span className="timing">
          {response.timings.total_ms.toFixed(1)} ms
        </span>
      </div>
      <p className="column-meta">
        {response.method === "semantic"
          ? "Cosine similarity · local embeddings"
          : "BM25 score · lexical matching"}{" "}
        <span>· ranking {response.timings.ranking_ms.toFixed(2)} ms</span>
      </p>
      {response.results.length === 0 ? (
        <div className="empty-card">No results returned by {title}.</div>
      ) : (
        <div className="cards">
          {response.results.map((r: SearchResult) => (
            <article className="result-card" key={r.passage_id}>
              <div className="card-top">
                <span className="rank">{String(r.rank).padStart(2, "0")}</span>
                <span className="doc-id">{r.document_id}</span>
                <span className="score">{r.score.toFixed(4)}</span>
              </div>
              <button
                className="result-title"
                onClick={() => open(r.document_id)}
              >
                {r.title} <span aria-hidden="true">↗</span>
              </button>
              <p>{r.passage_text}</p>
              <div className="card-foot">
                <span>PASSAGE {r.passage_id}</span>
                {other && (
                  <span
                    className={
                      otherIds.has(r.document_id) ? "shared" : "unique"
                    }
                  >
                    {otherIds.has(r.document_id)
                      ? `In both · other rank ${other.results.find((x) => x.document_id === r.document_id)?.rank}`
                      : `Only ${title}`}
                  </span>
                )}
              </div>
            </article>
          ))}
        </div>
      )}
    </section>
  );
}
```

Each card displays rank, document and passage IDs, title, passage text and a labeled score. The two raw score scales are not compared and are not confidence percentages. A document appearing in both columns is marked and the rank in the other result set is shown; unique documents are marked by method. The layout uses two columns on desktop and stacks them on small screens.

## Overlap and the document browser

The actual overlap calculation uses unique document IDs:

```ts
export function overlap(a: SearchResult[], b: SearchResult[]) {
  const left = new Set(a.map((x) => x.document_id)),
    right = new Set(b.map((x) => x.document_id));
  const shared = [...left].filter((id) => right.has(id));
  return {
    shared,
    leftOnly: [...left].filter((id) => !right.has(id)),
    rightOnly: [...right].filter((id) => !left.has(id)),
    union: new Set([...left, ...right]).size,
  };
}
```

The UI displays intersection divided by union and labels it descriptive, not accuracy. If both result sets are empty, it displays zero shared and zero percent rather than dividing by zero. Multiple passages from the same document count once.

The browser loads the document list, filters ID and title in the browser and retrieves the selected complete source document. A request counter avoids replacing a newer document selection with an older response. The handlers are:

```tsx
async function browse() {
    setPanel("documents");
    setSelected(null);
    setDocError("");
    setDocLoading(true);
    try {
      setDocs(await api.documents());
    } catch (e) {
      setDocError(e instanceof Error ? e.message : "Could not load documents.");
    } finally {
      setDocLoading(false);
    }
  }
  async function open(id: string) {
    if (!docs.length)
      api
        .documents()
        .then(setDocs)
        .catch(() => {});
    setPanel("documents");
    setDocError("");
    setSelected(null);
    setDocLoading(true);
    const request = ++docRequest.current;
    try {
      const d = await api.document(id);
      if (request === docRequest.current) setSelected(d);
    } catch (e) {
      if (request === docRequest.current)
        setDocError(
          e instanceof Error ? e.message : "Could not load document.",
        );
    } finally {
      if (request === docRequest.current) setDocLoading(false);
    }
  }
```

The complete source document is clearly labeled and the user can return to the retained search results. All documents are fictional educational material. The information panel displays backend version, model, revision, dimensions, dataset, counts, methods, BM25 parameters, index versions and readiness.

## Observed browser comparisons

Playwright exercised all nine examples against the running local Rust backend, verified every displayed ID and rounded score against each actual API response, opened a full source document and checked the mobile layout. These are exploratory observations, not accuracy measurements. The table lists the first three documents from each method and shared/union document counts across the requested top five; full rankings and backend timings are in [chapter-08-observations.json](../benchmarks/chapter-08-observations.json).

| Query | Semantic top results | BM25 top results | Shared / union |
|---|---|---|---|
| `equipment giving incorrect readings` | CAL-002, CAL-001, CAL-004 | CAL-002, MNT-004, SAF-002 | 1/7 |
| `how to handle defective incoming material` | SUP-004, NCR-004, CAPA-001 | SUP-004, QIN-003, RCV-003 | 2/8 |
| `vendor sent us bad parts` | NCR-004, QIN-002, RCV-001 | MNT-004, QIN-002 | 1/6 |
| `calibration failure` | CAL-002, CAL-001, CAL-004 | CAL-004, CAL-002 | 2/5 |
| `SPEC-482` | RCV-002, CAL-003, QIN-001 | QIN-001 | 1/5 |
| `PX-482` | RCV-002, QIN-001, CAL-003 | RCV-002 | 1/5 |
| `T-118` | CAL-004, CAL-003, RCV-002 | CAL-004 | 1/5 |
| `CAL-002` | CAL-003, RCV-002, CAL-004 | None | 0/5 |
| `how to cook pasta` | RCV-003, WI-004, TRN-003 | RCV-003, SAF-004, CAPA-002 | 1/9 |

For `vendor sent us bad parts`, semantic ranked NCR-004 first and BM25 ranked MNT-004 first; QIN-002 was shared. For `SPEC-482`, BM25 put QIN-001 first while semantic placed it third. `CAL-002` produced no BM25 text match because document IDs are metadata, and an unrelated cooking query still produced nearest results. Timings and rankings may vary by machine and are not a controlled benchmark.

![Desktop comparison using the local backend](../docs/screenshots/chapter-08-comparison.png)

![Narrow-screen stacked results](../docs/screenshots/chapter-08-mobile.png)

## Verification and limitations

The complete commands, port table, API examples and troubleshooting are in [docs/RUN-AND-TEST.md](../docs/RUN-AND-TEST.md). The short form is:

From the repository root, with the cached model and both indexes present:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
export HF_HUB_OFFLINE=1
cargo test --release --manifest-path backend/Cargo.toml --locked --offline
cargo fmt --manifest-path backend/Cargo.toml --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings
```

From `frontend/semanticbench-ui` (stop a running `next dev` before the build):

```sh
npm run typecheck
npm run lint
npm run build
```

The browser tests need running servers. `npm run test:fixtures` requires a Next.js server at `TEST_BASE_URL` (default `http://127.0.0.1:13000`) and mocks the backend, so the Rust server is not needed. `npm run test:integration` requires the Rust backend at `127.0.0.1:18080` and Next.js at `TEST_BASE_URL` with `BACKEND_URL=http://127.0.0.1:18080`; the complete three-terminal sequence is in the guide. Run them with:

```sh
npm run test:fixtures
npm run test:integration
```

On the recorded environment the full Rust suite passed 12 tests, the fixture/unit command passed 8 tests, and the integrated test (one test) passed. `npm ci` completed with exit code 0 while warning that some existing Next.js ESLint plugins declare peers through ESLint 9 while this scaffold uses ESLint 10; lint and the build still passed. The Playwright configuration uses `/usr/bin/google-chrome` by default; set `CHROME_PATH` for another Chromium executable. `TEST_BASE_URL` defaults to `http://127.0.0.1:13000`; the integrated test also expects the backend at `127.0.0.1:18080`, does not read an environment variable for that direct request, and does not silently skip it. Fixture tests cover request construction, modes, K, comparison, empty results, invalid inputs, failures, stale responses, documents and information. The integrated test records observations and screenshots from the real backend. During verification, the fixture tests initially failed against the development server because the tests use `127.0.0.1` and Next.js blocked its development resources for that origin. `next.config.ts` now sets `allowedDevOrigins: ["127.0.0.1"]`; using another hostname for `next dev` requires adding it there and restarting.

The 48-document synthetic corpus is small, relevance labels are preliminary, and overlap is not quality. Semantic and BM25 scores have different scales. Some Unicode normalization, relevance thresholds, authorization and production deployment concerns remain outside this tutorial. Chapter 9 will evaluate retrieval and timing systematically rather than treating these demonstrations as a benchmark.

Phase 09 extends this interface with **Hybrid** and **Compare all three** modes, exact identifier indicators and an initial measured comparison; see [the Phase 09 guide](../docs/09-identifier-aware-hybrid-retrieval.md). Phase 10 adds configurable document sources, active-collection metadata, relative source paths and safe Markdown source viewing; see [the Phase 10 guide](../docs/10-configurable-document-directory.md). Phase 11 adds directory passage context (section breadcrumb and source line range) and an active chunking configuration row in **About this lab**; see [the Phase 11 guide](../docs/11-heading-aware-chunking.md). The semantic and BM25 ranking behavior described in this chapter is unchanged.

## Chapter navigation

**Previous:** [Chapter 7 — Axum REST API](07-axum-rest-api.md) · **Tutorial index:** [tutorial/README.md](README.md) · **Next:** [Chapter 9 — Identifier-aware hybrid retrieval](09-identifier-aware-hybrid-retrieval.md)
