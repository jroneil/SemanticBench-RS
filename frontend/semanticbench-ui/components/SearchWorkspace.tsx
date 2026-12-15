"use client";
import Link from "next/link";
import ReactMarkdown from "react-markdown";
import { useEffect, useRef, useState } from "react";
import {
  api,
  overlap,
  type Comparison,
  type ComparisonAll,
  type Document,
  type DocumentSummary,
  type Health,
  type HybridResult,
  type HybridSearchResponse,
  type Info,
  type Method,
  type SearchResponse,
  type SearchResult,
} from "@/lib/api";

type SearchData =
  | SearchResponse
  | HybridSearchResponse
  | Comparison
  | ComparisonAll;
type ResultsResponse = SearchResponse | HybridSearchResponse;
type AnyResult = SearchResult | HybridResult;
interface Peer {
  title: string;
  response: ResultsResponse;
}
const examples = [
  {
    group: "Semantic paraphrases",
    description: "Different words for an operational issue",
    queries: [
      "equipment giving incorrect readings",
      "how to handle defective incoming material",
    ],
  },
  {
    group: "Informal language",
    description: "Everyday phrasing and sensitivity",
    queries: ["vendor sent us bad parts"],
  },
  {
    group: "Keyword matching",
    description: "Terminology found in a procedure",
    queries: ["calibration failure"],
  },
  {
    group: "Exact identifiers",
    description: "Parts, equipment, document and compound IDs",
    queries: [
      "SPEC-482",
      "PX-482",
      "T-118",
      "CAL-002",
      "CAL-SPEC-17",
      "G-204",
    ],
  },
  {
    group: "Identifier not found",
    description: "Verify that no exact match is claimed",
    queries: ["SPEC-452"],
  },
  {
    group: "Mixed identifier and meaning",
    description: "An identifier constraint plus natural language",
    queries: ["inspection requirements for SPEC-482"],
  },
  {
    group: "Unrelated query",
    description: "Inspect nearest results with no answer",
    queries: ["how to cook pasta"],
  },
];
function isComparison(v: SearchData): v is Comparison {
  return "semantic" in v && !("hybrid" in v);
}
function isComparisonAll(v: SearchData): v is ComparisonAll {
  return "semantic" in v && "hybrid" in v;
}
function methodTitle(method: "semantic" | "bm25" | "hybrid") {
  return method === "semantic"
    ? "Semantic"
    : method === "bm25"
      ? "BM25"
      : "Hybrid";
}
function formatIndexTimestamp(value: number | null) {
  if (value === null) return "not recorded";
  return `${new Date(value).toISOString().replace("T", " ").slice(0, 19)} UTC`;
}
function formatBytes(value: number | null) {
  if (value === null) return "not available";
  if (value < 1024) return `${value} B`;
  if (value < 1024 * 1024) return `${(value / 1024).toFixed(1)} KiB`;
  return `${(value / (1024 * 1024)).toFixed(2)} MiB`;
}
function shortIndexId(value: string | null) {
  if (value === null) return "not applicable";
  return value.length > 12 ? `${value.slice(0, 12)}…` : value;
}
function ResultColumn({
  title,
  response,
  peers = [],
  open,
}: {
  title: string;
  response: ResultsResponse;
  peers?: Peer[];
  open: (id: string) => void;
}) {
  const peerRows = peers.map((peer) => ({
    ...peer,
    byId: new Map(
      peer.response.results.map((result) => [result.document_id, result.rank]),
    ),
  }));
  const hybridResponse = response.method === "hybrid" ? response : null;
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
          : response.method === "bm25"
            ? "BM25 score · lexical matching"
            : "RRF k=60 · semantic + BM25 ranks"}{" "}
        <span>· ranking {response.timings.ranking_ms.toFixed(2)} ms</span>
      </p>
      {hybridResponse &&
        hybridResponse.identifier.mode !== "none" &&
        hybridResponse.identifier.found && (
          <div className="identifier-note">
            Exact identifier match:{" "}
            {hybridResponse.identifier.identifiers.join(", ")}
          </div>
        )}
      {response.results.length === 0 ? (
        <div className="empty-card">
          {hybridResponse?.identifier.message ??
            `No results returned by ${title}.`}
        </div>
      ) : (
        <div className="cards">
          {(response.results as AnyResult[]).map((r) => {
            const exact = hybridResponse
              ? (r as HybridResult)
              : null;
            const presentPeers = peerRows.filter((peer) =>
              peer.byId.has(r.document_id),
            );
            let overlapLabel = "";
            if (peerRows.length === 1) {
              const peer = peerRows[0];
              overlapLabel = peer.byId.has(r.document_id)
                ? `In both · other rank ${peer.byId.get(r.document_id)}`
                : `Only ${title}`;
            } else if (peerRows.length > 1) {
              overlapLabel =
                presentPeers.length === 0
                  ? `Only ${title}`
                  : `Also in ${presentPeers
                      .map(
                        (peer) =>
                          `${peer.title} #${peer.byId.get(r.document_id)}`,
                      )
                      .join(" · ")}`;
            }
            return (
              <article className="result-card" key={r.passage_id}>
                <div className="card-top">
                  <span className="rank">
                    {String(r.rank).padStart(2, "0")}
                  </span>
                  <span className="doc-id">{r.document_id}</span>
                  {exact?.identifier_match && (
                    <span className="identifier-badge">EXACT ID</span>
                  )}
                  <span className="score">
                    {r.score.toFixed(response.method === "hybrid" ? 6 : 4)}
                  </span>
                </div>
                <button
                  className="result-title"
                  onClick={() => open(r.document_id)}
                >
                  {r.title} <span aria-hidden="true">↗</span>
                </button>
                {r.relative_path && (
                  <div className="source-path">{r.relative_path}</div>
                )}
                {r.passage_metadata && (
                  <div className="passage-context">
                    {r.passage_metadata.heading_path.length > 0 && (
                      <span className="heading-path">
                        Source headings:{" "}
                        {r.passage_metadata.heading_path.join(" › ")}
                      </span>
                    )}
                    <span className="location">
                      L{r.passage_metadata.line_start}–L
                      {r.passage_metadata.line_end} ·{" "}
                      {r.passage_metadata.token_count} tokens
                    </span>
                    {r.passage_metadata.tail_balanced && (
                      <span className="tail-balanced">tail-balanced</span>
                    )}
                  </div>
                )}
                <span className="field-label">Original source passage</span>
                <p>{r.passage_text}</p>
                {r.passage_metadata?.context && (
                  <details className="retrieval-context">
                    <summary>Retrieval context</summary>
                    <div className="context-row">
                      <span className="field-label">Semantic context</span>
                      {r.passage_metadata.context.semantic_prefix ? (
                        <pre>
                          {r.passage_metadata.context.semantic_prefix}
                        </pre>
                      ) : (
                        <span className="context-omitted">
                          {r.passage_metadata.context.semantic_omitted
                            ? "omitted because no heading context level fit the budget"
                            : "not applied"}
                        </span>
                      )}
                      <span className="context-note">
                        {r.passage_metadata.context.semantic_prefix_tokens}{" "}
                        prefix tokens ·{" "}
                        {r.passage_metadata.context.semantic_input_tokens} total
                        input tokens
                        {r.passage_metadata.context.semantic_truncated
                          ? " · trimmed to fit"
                          : ""}
                      </span>
                    </div>
                    <div className="context-row">
                      <span className="field-label">BM25 context</span>
                      {r.passage_metadata.context.bm25_prefix ? (
                        <pre>{r.passage_metadata.context.bm25_prefix}</pre>
                      ) : (
                        <span className="context-omitted">
                          {r.passage_metadata.context.bm25_omitted
                            ? "omitted because no heading context level fit the budget"
                            : "not applied"}
                        </span>
                      )}
                      <span className="context-note">
                        {r.passage_metadata.context.bm25_prefix_tokens} prefix
                        tokens · {r.passage_metadata.context.bm25_content_tokens}{" "}
                        content tokens ·{" "}
                        {r.passage_metadata.context.bm25_terms} BM25 terms
                        {r.passage_metadata.context.bm25_truncated
                          ? " · trimmed to fit"
                          : ""}
                      </span>
                    </div>
                    {r.passage_metadata.semantic_input && (
                      <details className="retrieval-input">
                        <summary>Full semantic retrieval input</summary>
                        <pre>{r.passage_metadata.semantic_input}</pre>
                      </details>
                    )}
                    {r.passage_metadata.bm25_input && (
                      <details className="retrieval-input">
                        <summary>Full BM25 retrieval input</summary>
                        <pre>{r.passage_metadata.bm25_input}</pre>
                      </details>
                    )}
                  </details>
                )}
                {exact && (
                  <div className="card-detail">
                    Semantic rank {exact.semantic_rank ?? "—"} · BM25 rank{" "}
                    {exact.bm25_rank ?? "—"}
                  </div>
                )}
                <div className="card-foot">
                  <span>PASSAGE {r.passage_id}</span>
                  {overlapLabel && (
                    <span
                      className={
                        presentPeers.length > 0 ? "shared" : "unique"
                      }
                    >
                      {overlapLabel}
                    </span>
                  )}
                </div>
              </article>
            );
          })}
        </div>
      )}
    </section>
  );
}
export default function SearchWorkspace() {
  const [query, setQuery] = useState("");
  const [method, setMethod] = useState<Method>("compare");
  const [topK, setTopK] = useState(5);
  const [data, setData] = useState<SearchData | null>(null);
  const [health, setHealth] = useState<Health | null>(null);
  const [info, setInfo] = useState<Info | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [panel, setPanel] = useState<"search" | "documents" | "info">("search");
  const [docs, setDocs] = useState<DocumentSummary[]>([]);
  const [filter, setFilter] = useState("");
  const [selected, setSelected] = useState<Document | null>(null);
  const [docError, setDocError] = useState("");
  const [docLoading, setDocLoading] = useState(false);
  const active = useRef<AbortController | null>(null);
  const docRequest = useRef(0);
  useEffect(() => {
    let live = true;
    Promise.all([api.health(), api.info()])
      .then(([h, i]) => {
        if (live) {
          setHealth(h);
          setInfo(i);
        }
      })
      .catch(() => {
        if (live) setHealth(null);
      });
    return () => {
      live = false;
      active.current?.abort();
    };
  }, []);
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
  const ready =
    health?.status === "ok" &&
    health.model_ready &&
    health.semantic_ready &&
    health.bm25_ready;
  const directoryCollection = info?.source_type === "directory";
  const showExamples = !directoryCollection;
  const compared =
    data && isComparison(data)
      ? overlap(data.semantic.results, data.bm25.results)
      : null;
  const comparedAll =
    data && isComparisonAll(data)
      ? [
          {
            label: "Semantic ↔ BM25",
            value: overlap(data.semantic.results, data.bm25.results),
          },
          {
            label: "Semantic ↔ Hybrid",
            value: overlap(data.semantic.results, data.hybrid.results),
          },
          {
            label: "BM25 ↔ Hybrid",
            value: overlap(data.bm25.results, data.hybrid.results),
          },
        ]
      : null;
  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <div className="brand-mark">
            S<span>.</span>
          </div>
          <div>
            <strong>SemanticBench</strong>
            <small>RETRIEVAL LAB / RS</small>
          </div>
        </div>
        <div className="side-label">WORKSPACE</div>
        <nav aria-label="Main navigation">
          <button
            className={panel === "search" ? "nav active" : "nav"}
            onClick={() => setPanel("search")}
          >
            <span>⌕</span> Search <b>01</b>
          </button>
          <button
            className={panel === "documents" ? "nav active" : "nav"}
            onClick={browse}
          >
            <span>▤</span> Documents <b>02</b>
          </button>
          <button
            className={panel === "info" ? "nav active" : "nav"}
            onClick={() => setPanel("info")}
          >
            <span>◉</span> About this lab <b>03</b>
          </button>
        </nav>
        <div className="side-bottom">
          <div className="side-label">SYSTEM STATUS</div>
          <div className="status-line">
            <i className={ready ? "status-dot ready" : "status-dot"} />
            {ready ? "Backend ready" : "Backend unavailable"}
          </div>
          <p>
            Local CPU inference
            <br />
            Synthetic dataset · educational use
          </p>
          <Link href="/example">API example ↗</Link>
        </div>
      </aside>
      <main className="main">
        <header className="topbar">
          <div>
            <span className="crumb">WORKSPACE</span>
            <span className="slash">/</span>
            <span>
              {panel === "search"
                ? "Search"
                : panel === "documents"
                  ? "Documents"
                  : "About"}
            </span>
          </div>
          <div className="top-right">
            <span>
              <i className={ready ? "status-dot ready" : "status-dot"} />
              {ready ? "SYSTEM ONLINE" : "OFFLINE"}
            </span>
            <span>LOCAL / CPU</span>
          </div>
        </header>
        {panel === "search" && (
          <div className="content">
            <div className="intro">
              <div>
                <div className="eyebrow">
                  RETRIEVAL WORKSPACE <span> / 01</span>
                </div>
                <h1>
                  Search by meaning.
                  <br />
                  <em>Compare the difference.</em>
                </h1>
                <p>
                  Explore how semantic, keyword and identifier-aware hybrid
                  search retrieve the active document collection.
                </p>
                {info && (
                  <p className="collection-line">
                    Active collection:{" "}
                    <strong>{info.collection_name}</strong> ·{" "}
                    {info.source_type === "synthetic"
                      ? "synthetic demonstration"
                      : "local directory"}{" "}
                    · {info.document_count} documents · {info.passage_count}{" "}
                    passages
                  </p>
                )}
              </div>
              <div className="dataset-note">
                <div className="note-icon">⌁</div>
                <div>
                  <strong>One dataset. Three approaches.</strong>
                  <p>
                    Compare rankings, inspect source passages, and see where
                    each method succeeds or falls short.
                  </p>
                </div>
              </div>
            </div>
            <section className="search-box" aria-label="Search documents">
              <div className="section-heading">
                <div>
                  <span className="section-number">01</span>
                  <strong>Configure your search</strong>
                </div>
                <span className="micro">NATURAL LANGUAGE OR EXACT TERMS</span>
              </div>
              <form onSubmit={submit}>
                <label htmlFor="query">SEARCH QUERY</label>
                <div className="query-row">
                  <span className="search-icon">⌕</span>
                  <input
                    id="query"
                    value={query}
                    onChange={(e) => setQuery(e.target.value)}
                    placeholder="Describe what you're looking for…"
                    maxLength={2048}
                  />
                  <button className="search-button" type="submit">
                    {busy ? "Search again" : "Search"}
                    <span aria-hidden="true">↗</span>
                  </button>
                </div>
                <div className="controls">
                  <label>
                    SEARCH METHOD{" "}
                    <select
                      value={method}
                      onChange={(e) => setMethod(e.target.value as Method)}
                    >
                      <option value="compare">Compare both</option>
                      <option value="compare-all">Compare all three</option>
                      <option value="semantic">Semantic</option>
                      <option value="bm25">BM25</option>
                      <option value="hybrid">Hybrid</option>
                    </select>
                  </label>
                  <label>
                    RESULTS{" "}
                    <select
                      value={topK}
                      onChange={(e) => setTopK(Number(e.target.value))}
                    >
                      <option value="3">Top 3</option>
                      <option value="5">Top 5</option>
                      <option value="10">Top 10</option>
                      <option value="20">Top 20</option>
                    </select>
                  </label>
                  <span className="controls-help">
                    Press Enter to search <kbd>↵</kbd>
                  </span>
                </div>
              </form>
              {error && (
                <div role="alert" className="error">
                  {error}
                </div>
              )}
              {busy && (
                <p role="status" className="loading">
                  Searching local indexes… Previous results remain visible.
                </p>
              )}
            </section>
            <div className="workspace-grid">
              <div className="results-area">
                <div className="results-heading">
                  <div>
                    <span className="section-number">02</span>
                    <strong>Search results</strong>
                    {data && (
                      <span className="result-query">for “{data.query}”</span>
                    )}
                  </div>
                  <span className="micro">RANKED PASSAGES</span>
                </div>
                {!data ? (
                  <div className="placeholder">
                    <div className="placeholder-icon">⌕</div>
                    <strong>Your results will appear here</strong>
                    <p>
                      Enter a query or choose an example to explore the
                      collection.
                    </p>
                  </div>
                ) : (
                  <>
                    {compared && (
                      <div className="overlap">
                        <span>RESULT OVERLAP</span>
                        <strong>
                          {compared.shared.length} shared of {compared.union}{" "}
                          unique documents
                        </strong>
                        <small>
                          Intersection ÷ union ·{" "}
                          {compared.union
                            ? `${((compared.shared.length / compared.union) * 100).toFixed(0)}%`
                            : "0% (both empty)"}{" "}
                          · descriptive, not accuracy
                        </small>
                      </div>
                    )}
                    {comparedAll && (
                      <div className="overlap">
                        <span>RESULT OVERLAP</span>
                        {comparedAll.map(({ label, value }) => (
                          <strong key={label}>
                            {label}: {value.shared.length} shared of{" "}
                            {value.union} unique documents
                          </strong>
                        ))}
                        <small>
                          Pairwise intersection ÷ union · descriptive, not
                          accuracy
                        </small>
                      </div>
                    )}
                    <div
                      className={
                        isComparisonAll(data)
                          ? "result-grid three"
                          : isComparison(data)
                          ? "result-grid"
                          : "result-grid single"
                      }
                    >
                      {isComparisonAll(data) ? (
                        <>
                          <ResultColumn
                            title="Semantic"
                            response={data.semantic}
                            peers={[
                              { title: "BM25", response: data.bm25 },
                              { title: "Hybrid", response: data.hybrid },
                            ]}
                            open={open}
                          />
                          <ResultColumn
                            title="BM25"
                            response={data.bm25}
                            peers={[
                              { title: "Semantic", response: data.semantic },
                              { title: "Hybrid", response: data.hybrid },
                            ]}
                            open={open}
                          />
                          <ResultColumn
                            title="Hybrid"
                            response={data.hybrid}
                            peers={[
                              { title: "Semantic", response: data.semantic },
                              { title: "BM25", response: data.bm25 },
                            ]}
                            open={open}
                          />
                        </>
                      ) : isComparison(data) ? (
                        <>
                          <ResultColumn
                            title="Semantic"
                            response={data.semantic}
                            peers={[{ title: "BM25", response: data.bm25 }]}
                            open={open}
                          />
                          <ResultColumn
                            title="BM25"
                            response={data.bm25}
                            peers={[
                              { title: "Semantic", response: data.semantic },
                            ]}
                            open={open}
                          />
                        </>
                      ) : (
                        <ResultColumn
                          title={methodTitle(data.method)}
                          response={data}
                          open={open}
                        />
                      )}
                    </div>
                  </>
                )}
              </div>
              <aside className="examples">
                <div className="examples-title">
                  <span className="section-number">03</span>
                  <strong>
                    {showExamples ? "Try an example" : "Collection notes"}
                  </strong>
                  <span>↘</span>
                </div>
                {showExamples ? (
                  <>
                    <p>Choose a query to explore how the methods behave.</p>
                    {examples.map((group) => (
                      <div className="example-group" key={group.group}>
                        <strong>{group.group}</strong>
                        <small>{group.description}</small>
                        {group.queries.map((q) => (
                          <button
                            key={q}
                            onClick={() => {
                              setQuery(q);
                              document.getElementById("query")?.focus();
                            }}
                          >
                            {q}
                            <span>↗</span>
                          </button>
                        ))}
                      </div>
                    ))}
                  </>
                ) : (
                  <p>
                    Manufacturing example queries are specific to the synthetic
                    demonstration collection and are hidden while a local
                    directory collection is active. Enter a query for the
                    indexed documents above.
                  </p>
                )}
                <div className="disclaimer">
                  ⓘ{" "}
                  <span>
                    Scores use different scales, including rank-fusion scores,
                    and are not confidence levels.
                  </span>
                </div>
              </aside>
            </div>
          </div>
        )}
        {panel === "documents" && (
          <div className="content panel">
            <button
              className="back"
              onClick={() => {
                docRequest.current++;
                setPanel("search");
              }}
            >
              ← Back to search results
            </button>
            <div className="eyebrow">COLLECTION / 02</div>
            <h1>
              Document browser<span className="accent">.</span>
            </h1>
            <p>
              {directoryCollection
                ? "Documents are loaded read-only from the active directory collection."
                : "Fictional educational material · not operational instructions."}
            </p>
            <div className="browser-grid">
              <section>
                <label htmlFor="filter">FILTER BY PATH, ID OR TITLE</label>
                <input
                  id="filter"
                  value={filter}
                  onChange={(e) => setFilter(e.target.value)}
                  placeholder="Filter documents…"
                />
                <div className="document-list">
                  {docs
                    .filter((d) =>
                      `${d.id} ${d.title} ${d.relative_path ?? ""}`
                        .toLowerCase()
                        .includes(filter.toLowerCase()),
                    )
                    .map((d) => (
                      <button key={d.id} onClick={() => open(d.id)}>
                        <span>{d.relative_path ?? d.id}</span>
                        {d.title}
                      </button>
                    ))}
                </div>
              </section>
              <section className="source-document">
                {docLoading && <p role="status">Loading document…</p>}
                {docError && (
                  <p role="alert" className="error">
                    {docError}
                  </p>
                )}
                {selected ? (
                  <>
                    <div className="eyebrow">COMPLETE SOURCE DOCUMENT</div>
                    <h2>{selected.title}</h2>
                    <p className="doc-id">
                      {selected.metadata?.relative_path ?? selected.id}
                    </p>
                    {selected.metadata && (
                      <dl className="doc-meta">
                        <div>
                          <dt>Document ID</dt>
                          <dd>{selected.id}</dd>
                        </div>
                        <div>
                          <dt>Filename</dt>
                          <dd>{selected.metadata.filename}</dd>
                        </div>
                        <div>
                          <dt>Extension</dt>
                          <dd>{selected.metadata.extension}</dd>
                        </div>
                        <div>
                          <dt>Size</dt>
                          <dd>{selected.metadata.size_bytes} bytes</dd>
                        </div>
                        <div>
                          <dt>Content hash</dt>
                          <dd>{selected.metadata.content_hash}</dd>
                        </div>
                      </dl>
                    )}
                    {selected.metadata?.extension === "md" ? (
                      <div className="markdown-body">
                        <ReactMarkdown
                          skipHtml
                          urlTransform={(url) =>
                            /^(https?:|mailto:)/i.test(url) ? url : ""
                          }
                        >
                          {selected.text}
                        </ReactMarkdown>
                      </div>
                    ) : (
                      <p className="source-text">{selected.text}</p>
                    )}
                  </>
                ) : (
                  !docLoading && (
                    <p>Select a document to view its complete source text.</p>
                  )
                )}
              </section>
            </div>
          </div>
        )}
        {panel === "info" && (
          <div className="content panel">
            <div className="eyebrow">SYSTEM INFORMATION / 03</div>
            <h1>
              About this lab<span className="accent">.</span>
            </h1>
            <p>
              Semantic search uses local neural inference. BM25 uses traditional
              mathematical information retrieval. Hybrid search fuses semantic
              and BM25 ranks with exact identifier constraints. None of them
              generates answers.
            </p>
            {info ? (
              <>
                <p className="collection-note">
                  {info.source_type === "synthetic"
                    ? "The bundled synthetic demonstration collection is active."
                    : "A local directory collection is active. Source files are read-only."}
                </p>
                <dl className="info-grid">
                  {Object.entries({
                    "Backend version": info.version,
                    "Embedding model": info.model,
                    "Model revision": info.revision,
                    Dimensions: info.dimensions,
                    Collection: info.collection_name,
                    "Source type":
                      info.source_type === "synthetic"
                        ? "synthetic (demonstration)"
                        : "directory",
                    "Supported file types": info.supported_file_types.join(", "),
                    "Indexed documents": info.document_count,
                    "Indexed passages": info.passage_count,
                    "Index readiness": info.index_ready ? "Ready" : "Unavailable",
                    "Index startup mode":
                      info.index_lifecycle.initialization_mode,
                    "Index compatibility": info.index_lifecycle.compatibility,
                    "Index validation": info.index_lifecycle.validation,
                    "Index created": formatIndexTimestamp(
                      info.index_lifecycle.build_timestamp_unix_ms,
                    ),
                    "Index initialization": `${info.index_lifecycle.initialization_ms.toFixed(1)} ms`,
                    "Index footprint": formatBytes(
                      info.index_lifecycle.disk_footprint_bytes,
                    ),
                    "Index identity": shortIndexId(
                      info.index_lifecycle.index_id,
                    ),
                    "Index schema": info.index_lifecycle.schema_version
                      ? `v${info.index_lifecycle.schema_version}`
                      : "not recorded",
                    ...(info.last_index_operation
                      ? {
                          "Last index operation": `${info.last_index_operation.mode === "incremental" ? "incremental update" : "complete rebuild"} · ${info.last_index_operation.duration_ms.toFixed(1)} ms`,
                          "Last document changes":
                            info.last_index_operation.document_changes
                              ? `${info.last_index_operation.document_changes.unchanged} unchanged · ${info.last_index_operation.document_changes.added} added · ${info.last_index_operation.document_changes.modified} modified · ${info.last_index_operation.document_changes.deleted} deleted · ${info.last_index_operation.document_changes.renamed} renamed`
                              : "not applicable (complete rebuild)",
                          "Last embedding reuse": `${info.last_index_operation.embeddings.reused} reused / ${info.last_index_operation.embeddings.total} (${info.last_index_operation.embeddings.reuse_percentage.toFixed(1)}%) · ${info.last_index_operation.embeddings.generated} generated`,
                          "Last fallback": info.last_index_operation.fallback_reason
                            ? info.last_index_operation.fallback_reason
                            : "none",
                        }
                      : {}),
                    "Active chunking": `${info.chunking.strategy} · ${info.chunking.max_tokens} tokens · overlap ${info.chunking.overlap}`,
                    "Tail balancing": info.tail_balancing.enabled
                      ? `enabled · minimum tail ${info.tail_balancing.minimum_tail_tokens} tokens`
                      : "disabled",
                    "Semantic heading context": `${info.context_enrichment.semantic.policy} · budget ${info.context_enrichment.semantic.max_tokens} tokens`,
                    "BM25 heading context": `${info.context_enrichment.bm25.policy} · budget ${info.context_enrichment.bm25.max_tokens} tokens`,
                    "Context token policy": info.context_budget_policy,
                    "Context application": `${info.context_statistics.semantic_context_passages} semantic · ${info.context_statistics.bm25_context_passages} BM25 · ${info.context_statistics.tail_balanced_passages} tail-balanced passages`,
                    "Passage transform": info.passage_transform_version,
                    Methods: info.methods.join(", "),
                    "Hybrid strategy": "RRF k=60 + exact identifier constraint",
                    "BM25 k1 / b": `${info.bm25_parameters.k1} / ${info.bm25_parameters.b}`,
                    "Index versions": `semantic ${info.index_format_versions.semantic} · BM25 ${info.index_format_versions.bm25}`,
                  }).map(([k, v]) => (
                    <div key={k}>
                      <dt>{k}</dt>
                      <dd>{v}</dd>
                    </div>
                  ))}
                </dl>
                {info.last_index_operation && (
                  <p className="collection-note">
                    Last index operation describes the persisted build that
                    produced the active index; Index startup mode describes the
                    current process.
                  </p>
                )}
              </>
            ) : (
              <div className="error">Backend information unavailable.</div>
            )}
          </div>
        )}
        <footer>
          <span>
            SEMANTICBENCH-RS <b> / </b> RETRIEVAL RESEARCH
          </span>
          <span>SYNTHETIC DATA · LOCAL EXECUTION</span>
        </footer>
      </main>
    </div>
  );
}
