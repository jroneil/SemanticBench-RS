"use client";
import Link from "next/link";
import { useEffect, useRef, useState } from "react";
import {
  api,
  overlap,
  type Comparison,
  type Document,
  type DocumentSummary,
  type Health,
  type Info,
  type Method,
  type SearchResponse,
  type SearchResult,
} from "@/lib/api";

type SearchData = SearchResponse | Comparison;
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
    description: "Parts, equipment and document IDs",
    queries: ["SPEC-482", "PX-482", "T-118", "CAL-002"],
  },
  {
    group: "Unrelated query",
    description: "Inspect nearest results with no answer",
    queries: ["how to cook pasta"],
  },
];
function isComparison(v: SearchData): v is Comparison {
  return "semantic" in v;
}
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
  const compared =
    data && isComparison(data)
      ? overlap(data.semantic.results, data.bm25.results)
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
                  Explore how semantic and keyword search retrieve the same
                  collection of manufacturing documents.
                </p>
              </div>
              <div className="dataset-note">
                <div className="note-icon">⌁</div>
                <div>
                  <strong>One dataset. Two approaches.</strong>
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
                      <option value="semantic">Semantic</option>
                      <option value="bm25">BM25</option>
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
                    <div
                      className={
                        isComparison(data)
                          ? "result-grid"
                          : "result-grid single"
                      }
                    >
                      {isComparison(data) ? (
                        <>
                          <ResultColumn
                            title="Semantic"
                            response={data.semantic}
                            other={data.bm25}
                            open={open}
                          />
                          <ResultColumn
                            title="BM25"
                            response={data.bm25}
                            other={data.semantic}
                            open={open}
                          />
                        </>
                      ) : (
                        <ResultColumn
                          title={
                            data.method === "semantic" ? "Semantic" : "BM25"
                          }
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
                  <strong>Try an example</strong>
                  <span>↘</span>
                </div>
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
                <div className="disclaimer">
                  ⓘ{" "}
                  <span>
                    Scores use different scales and are not confidence levels.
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
              Fictional educational material · not operational instructions.
            </p>
            <div className="browser-grid">
              <section>
                <label htmlFor="filter">FILTER BY ID OR TITLE</label>
                <input
                  id="filter"
                  value={filter}
                  onChange={(e) => setFilter(e.target.value)}
                  placeholder="Filter documents…"
                />
                <div className="document-list">
                  {docs
                    .filter((d) =>
                      `${d.id} ${d.title}`
                        .toLowerCase()
                        .includes(filter.toLowerCase()),
                    )
                    .map((d) => (
                      <button key={d.id} onClick={() => open(d.id)}>
                        <span>{d.id}</span>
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
                    <p className="doc-id">{selected.id}</p>
                    <p>{selected.text}</p>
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
              mathematical information retrieval. Both retrieve existing
              content; neither generates answers.
            </p>
            {info ? (
              <dl className="info-grid">
                {Object.entries({
                  "Backend version": info.version,
                  Model: info.model,
                  "Model revision": info.revision,
                  Dimensions: info.dimensions,
                  Dataset: info.dataset_id,
                  Documents: info.document_count,
                  Passages: info.passage_count,
                  Methods: info.methods.join(", "),
                  "BM25 k1 / b": `${info.bm25_parameters.k1} / ${info.bm25_parameters.b}`,
                  "Index versions": `semantic ${info.index_format_versions.semantic} · BM25 ${info.index_format_versions.bm25}`,
                  Readiness: ready ? "Ready" : "Unavailable",
                }).map(([k, v]) => (
                  <div key={k}>
                    <dt>{k}</dt>
                    <dd>{v}</dd>
                  </div>
                ))}
              </dl>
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
