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
const object = (v: unknown): v is Record<string, unknown> =>
  typeof v === "object" && v !== null && !Array.isArray(v);
const str = (v: unknown): v is string => typeof v === "string";
const num = (v: unknown): v is number =>
  typeof v === "number" && Number.isFinite(v);
const health = (v: unknown): v is Health =>
  object(v) &&
  str(v.status) &&
  typeof v.semantic_ready === "boolean" &&
  typeof v.bm25_ready === "boolean" &&
  typeof v.model_ready === "boolean";
const summary = (v: unknown): v is DocumentSummary =>
  object(v) && str(v.id) && str(v.title);
const document = (v: unknown): v is Document =>
  summary(v) && object(v) && str(v.text);
const info = (v: unknown): v is Info =>
  object(v) &&
  str(v.version) &&
  str(v.model) &&
  str(v.revision) &&
  num(v.dimensions) &&
  str(v.dataset_id) &&
  num(v.document_count) &&
  num(v.passage_count) &&
  Array.isArray(v.methods) &&
  v.methods.every(str) &&
  object(v.bm25_parameters) &&
  num(v.bm25_parameters.k1) &&
  num(v.bm25_parameters.b) &&
  object(v.index_format_versions) &&
  num(v.index_format_versions.semantic) &&
  num(v.index_format_versions.bm25);
const search = (v: unknown): v is SearchResponse =>
  object(v) &&
  str(v.query) &&
  (v.method === "semantic" || v.method === "bm25") &&
  num(v.top_k) &&
  num(v.returned_count) &&
  str(v.score_meaning) &&
  Array.isArray(v.results) &&
  v.results.every(
    (x) =>
      object(x) &&
      num(x.rank) &&
      str(x.document_id) &&
      str(x.passage_id) &&
      str(x.title) &&
      str(x.passage_text) &&
      num(x.score),
  ) &&
  object(v.timings) &&
  num(v.timings.query_processing_ms) &&
  (v.timings.query_embedding_ms === null ||
    num(v.timings.query_embedding_ms)) &&
  num(v.timings.ranking_ms) &&
  num(v.timings.total_ms);
const comparison = (v: unknown): v is Comparison =>
  object(v) &&
  str(v.query) &&
  search(v.semantic) &&
  v.semantic.method === "semantic" &&
  search(v.bm25) &&
  v.bm25.method === "bm25" &&
  num(v.total_ms);
async function call<T>(
  path: string,
  guard: (v: unknown) => v is T,
  options: RequestInit = {},
): Promise<T> {
  let response: Response;
  try {
    response = await fetch(`/api/backend/${path}`, {
      ...options,
      cache: "no-store",
      signal: options.signal
        ? AbortSignal.any([options.signal, AbortSignal.timeout(20000)])
        : AbortSignal.timeout(20000),
    });
  } catch (error) {
    if (error instanceof Error && error.name === "AbortError") throw error;
    throw new Error(
      error instanceof Error && error.name === "TimeoutError"
        ? "Request timed out."
        : "Unable to connect to the backend.",
    );
  }
  let data: unknown;
  try {
    data = await response.json();
  } catch {
    throw new Error("The backend returned an invalid response.");
  }
  if (!response.ok)
    throw new Error(
      object(data) && str(data.error)
        ? data.error
        : `Request failed (${response.status}).`,
    );
  if (!guard(data))
    throw new Error("The backend returned an unexpected response.");
  return data;
}
export const api = {
  health: () => call("health", health),
  info: () => call("info", info),
  documents: () =>
    call(
      "documents",
      (v): v is DocumentSummary[] => Array.isArray(v) && v.every(summary),
    ),
  document: (id: string) =>
    call(`documents/${encodeURIComponent(id)}`, document),
  search: (
    method: Method,
    query: string,
    top_k: number,
    signal?: AbortSignal,
  ) =>
    call<SearchResponse | Comparison>(
      `search/${method}`,
      method === "compare" ? comparison : search,
      {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ query, top_k }),
        signal,
      },
    ),
};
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
