export type Method = "semantic" | "bm25" | "hybrid" | "compare" | "compare-all";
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
  collection_name: string;
  source_type: "synthetic" | "directory";
  supported_file_types: string[];
  document_count: number;
  passage_count: number;
  index_ready: boolean;
  index_build_ms: number | null;
  index_lifecycle: IndexLifecycle;
  last_index_operation?: IndexOperation | null;
  chunking: {
    strategy: "fixed" | "heading";
    max_tokens: number;
    overlap: number;
  };
  tail_balancing: {
    enabled: boolean;
    minimum_tail_tokens: number;
  };
  context_enrichment: {
    semantic: ChannelContextConfig;
    bm25: ChannelContextConfig;
  };
  context_budget_policy: string;
  context_statistics: {
    tail_balanced_passages: number;
    semantic_context_passages: number;
    bm25_context_passages: number;
  };
  passage_transform_version: string;
  methods: string[];
  bm25_parameters: { k1: number; b: number };
  index_format_versions: { semantic: number; bm25: number };
}
export type ContextPolicy =
  | "none"
  | "current-heading"
  | "heading-hierarchy"
  | "title-and-heading-hierarchy";
export interface ChannelContextConfig {
  policy: ContextPolicy;
  max_tokens: number;
}
export interface PassageContext {
  semantic_prefix?: string | null;
  bm25_prefix?: string | null;
  semantic_prefix_tokens: number;
  bm25_prefix_tokens: number;
  semantic_content_tokens: number;
  semantic_input_tokens: number;
  bm25_content_tokens: number;
  bm25_terms: number;
  semantic_truncated: boolean;
  semantic_omitted: boolean;
  bm25_truncated: boolean;
  bm25_omitted: boolean;
}
export interface IndexLifecycle {
  initialization_mode: "built" | "loaded";
  compatibility:
    | "compatible"
    | "missing"
    | "stale"
    | "incompatible"
    | "forced-rebuild"
    | "invalid-cache";
  validation: "valid" | "invalid";
  index_id: string | null;
  build_timestamp_unix_ms: number | null;
  initialization_ms: number;
  disk_footprint_bytes: number | null;
  schema_version?: number | null;
}
export interface DocumentChangeCounts {
  previous_documents: number;
  current_documents: number;
  unchanged: number;
  added: number;
  modified: number;
  deleted: number;
  renamed: number;
  incompatible: number;
}
export interface IndexOperation {
  mode: "full" | "incremental";
  previous_index_id: string | null;
  previous_source_fingerprint: string | null;
  fallback_reason: string | null;
  documents: number;
  document_changes: DocumentChangeCounts | null;
  passages: {
    total: number;
    reused: number;
    generated: number;
    removed: number;
  };
  embeddings: {
    total: number;
    reused: number;
    generated: number;
    removed: number;
    reuse_percentage: number;
  };
  duration_ms: number;
  source_revalidated: boolean;
}
export interface DocumentMetadata {
  filename: string;
  relative_path: string;
  extension: string;
  size_bytes: number;
  content_hash: string;
}
export interface PassageMetadata {
  relative_path: string;
  section_heading?: string | null;
  heading_path: string[];
  line_start: number;
  line_end: number;
  token_count: number;
  chunking_strategy: "fixed" | "heading";
  semantic_input?: string | null;
  bm25_input?: string | null;
  context?: PassageContext | null;
  tail_balanced?: boolean;
}
export interface DocumentSummary {
  id: string;
  title: string;
  relative_path?: string | null;
}
export interface Document extends DocumentSummary {
  text: string;
  metadata?: DocumentMetadata;
}
export interface SearchResult {
  rank: number;
  document_id: string;
  passage_id: string;
  title: string;
  passage_text: string;
  score: number;
  relative_path?: string | null;
  passage_metadata?: PassageMetadata | null;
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
export interface IdentifierInfo {
  mode: "none" | "identifier_only" | "mixed";
  identifiers: string[];
  found: boolean | null;
  message: string | null;
}
export interface HybridResult extends SearchResult {
  identifier_match: boolean;
  semantic_rank: number | null;
  bm25_rank: number | null;
}
export interface HybridSearchResponse {
  query: string;
  method: "hybrid";
  top_k: number;
  returned_count: number;
  score_meaning: string;
  identifier: IdentifierInfo;
  results: HybridResult[];
  timings: Timings;
}
export interface Comparison {
  query: string;
  semantic: SearchResponse;
  bm25: SearchResponse;
  total_ms: number;
}
export interface ComparisonAll {
  query: string;
  semantic: SearchResponse;
  bm25: SearchResponse;
  hybrid: HybridSearchResponse;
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
  object(v) &&
  str(v.id) &&
  str(v.title) &&
  (v.relative_path === undefined ||
    v.relative_path === null ||
    str(v.relative_path));
const metadata = (v: unknown): v is DocumentMetadata =>
  object(v) &&
  str(v.filename) &&
  str(v.relative_path) &&
  str(v.extension) &&
  num(v.size_bytes) &&
  str(v.content_hash);
const chunkingStrategy = (v: unknown): v is "fixed" | "heading" =>
  v === "fixed" || v === "heading";
const contextPolicy = (v: unknown): v is ContextPolicy =>
  v === "none" ||
  v === "current-heading" ||
  v === "heading-hierarchy" ||
  v === "title-and-heading-hierarchy";
const channelContext = (v: unknown): v is ChannelContextConfig =>
  object(v) && contextPolicy(v.policy) && num(v.max_tokens);
const passageContext = (v: unknown): v is PassageContext =>
  object(v) &&
  (v.semantic_prefix === undefined ||
    v.semantic_prefix === null ||
    str(v.semantic_prefix)) &&
  (v.bm25_prefix === undefined ||
    v.bm25_prefix === null ||
    str(v.bm25_prefix)) &&
  num(v.semantic_prefix_tokens) &&
  num(v.bm25_prefix_tokens) &&
  num(v.semantic_content_tokens) &&
  num(v.semantic_input_tokens) &&
  num(v.bm25_content_tokens) &&
  num(v.bm25_terms) &&
  typeof v.semantic_truncated === "boolean" &&
  typeof v.semantic_omitted === "boolean" &&
  typeof v.bm25_truncated === "boolean" &&
  typeof v.bm25_omitted === "boolean";
const indexLifecycle = (v: unknown): v is IndexLifecycle =>
  object(v) &&
  (v.initialization_mode === "built" || v.initialization_mode === "loaded") &&
  (v.compatibility === "compatible" ||
    v.compatibility === "missing" ||
    v.compatibility === "stale" ||
    v.compatibility === "incompatible" ||
    v.compatibility === "forced-rebuild" ||
    v.compatibility === "invalid-cache") &&
  (v.validation === "valid" || v.validation === "invalid") &&
  (v.index_id === null || str(v.index_id)) &&
  (v.build_timestamp_unix_ms === null ||
    num(v.build_timestamp_unix_ms)) &&
  num(v.initialization_ms) &&
  (v.disk_footprint_bytes === null || num(v.disk_footprint_bytes)) &&
  (v.schema_version === undefined ||
    v.schema_version === null ||
    num(v.schema_version));
const documentChangeCounts = (v: unknown): v is DocumentChangeCounts =>
  object(v) &&
  num(v.previous_documents) &&
  num(v.current_documents) &&
  num(v.unchanged) &&
  num(v.added) &&
  num(v.modified) &&
  num(v.deleted) &&
  num(v.renamed) &&
  num(v.incompatible);
const indexOperation = (v: unknown): v is IndexOperation =>
  object(v) &&
  (v.mode === "full" || v.mode === "incremental") &&
  (v.previous_index_id === null || str(v.previous_index_id)) &&
  (v.previous_source_fingerprint === null ||
    str(v.previous_source_fingerprint)) &&
  (v.fallback_reason === null || str(v.fallback_reason)) &&
  num(v.documents) &&
  (v.document_changes === null ||
    documentChangeCounts(v.document_changes)) &&
  object(v.passages) &&
  num(v.passages.total) &&
  num(v.passages.reused) &&
  num(v.passages.generated) &&
  num(v.passages.removed) &&
  object(v.embeddings) &&
  num(v.embeddings.total) &&
  num(v.embeddings.reused) &&
  num(v.embeddings.generated) &&
  num(v.embeddings.removed) &&
  num(v.embeddings.reuse_percentage) &&
  num(v.duration_ms) &&
  typeof v.source_revalidated === "boolean";
const passageMetadata = (v: unknown): v is PassageMetadata =>
  object(v) &&
  str(v.relative_path) &&
  (v.section_heading === undefined ||
    v.section_heading === null ||
    str(v.section_heading)) &&
  Array.isArray(v.heading_path) &&
  v.heading_path.every(str) &&
  num(v.line_start) &&
  num(v.line_end) &&
  num(v.token_count) &&
  chunkingStrategy(v.chunking_strategy) &&
  (v.semantic_input === undefined ||
    v.semantic_input === null ||
    str(v.semantic_input)) &&
  (v.bm25_input === undefined || v.bm25_input === null || str(v.bm25_input)) &&
  (v.context === undefined || v.context === null || passageContext(v.context)) &&
  (v.tail_balanced === undefined || typeof v.tail_balanced === "boolean");
const document = (v: unknown): v is Document =>
  summary(v) &&
  object(v) &&
  str(v.text) &&
  (v.metadata === undefined || metadata(v.metadata));
const info = (v: unknown): v is Info =>
  object(v) &&
  str(v.version) &&
  str(v.model) &&
  str(v.revision) &&
  num(v.dimensions) &&
  str(v.dataset_id) &&
  str(v.collection_name) &&
  (v.source_type === "synthetic" || v.source_type === "directory") &&
  Array.isArray(v.supported_file_types) &&
  v.supported_file_types.every(str) &&
  num(v.document_count) &&
  num(v.passage_count) &&
  typeof v.index_ready === "boolean" &&
  (v.index_build_ms === null || num(v.index_build_ms)) &&
  indexLifecycle(v.index_lifecycle) &&
  (v.last_index_operation === undefined ||
    v.last_index_operation === null ||
    indexOperation(v.last_index_operation)) &&
  object(v.chunking) &&
  chunkingStrategy(v.chunking.strategy) &&
  num(v.chunking.max_tokens) &&
  num(v.chunking.overlap) &&
  object(v.tail_balancing) &&
  typeof v.tail_balancing.enabled === "boolean" &&
  num(v.tail_balancing.minimum_tail_tokens) &&
  object(v.context_enrichment) &&
  channelContext(v.context_enrichment.semantic) &&
  channelContext(v.context_enrichment.bm25) &&
  str(v.context_budget_policy) &&
  object(v.context_statistics) &&
  num(v.context_statistics.tail_balanced_passages) &&
  num(v.context_statistics.semantic_context_passages) &&
  num(v.context_statistics.bm25_context_passages) &&
  str(v.passage_transform_version) &&
  Array.isArray(v.methods) &&
  v.methods.every(str) &&
  object(v.bm25_parameters) &&
  num(v.bm25_parameters.k1) &&
  num(v.bm25_parameters.b) &&
  object(v.index_format_versions) &&
  num(v.index_format_versions.semantic) &&
  num(v.index_format_versions.bm25);
const timings = (v: unknown): v is Timings =>
  object(v) &&
  num(v.query_processing_ms) &&
  (v.query_embedding_ms === null || num(v.query_embedding_ms)) &&
  num(v.ranking_ms) &&
  num(v.total_ms);
const result = (v: unknown): v is SearchResult =>
  object(v) &&
  num(v.rank) &&
  str(v.document_id) &&
  str(v.passage_id) &&
  str(v.title) &&
  str(v.passage_text) &&
  num(v.score) &&
  (v.relative_path === undefined ||
    v.relative_path === null ||
    str(v.relative_path)) &&
  (v.passage_metadata === undefined ||
    v.passage_metadata === null ||
    passageMetadata(v.passage_metadata));
const identifier = (v: unknown): v is IdentifierInfo =>
  object(v) &&
  (v.mode === "none" ||
    v.mode === "identifier_only" ||
    v.mode === "mixed") &&
  Array.isArray(v.identifiers) &&
  v.identifiers.every(str) &&
  (typeof v.found === "boolean" || v.found === null) &&
  (typeof v.message === "string" || v.message === null);
const hybridResult = (v: unknown): v is HybridResult =>
  result(v) &&
  typeof (v as HybridResult).identifier_match === "boolean" &&
  ((v as HybridResult).semantic_rank === null ||
    num((v as HybridResult).semantic_rank)) &&
  ((v as HybridResult).bm25_rank === null ||
    num((v as HybridResult).bm25_rank));
const search = (v: unknown): v is SearchResponse =>
  object(v) &&
  str(v.query) &&
  (v.method === "semantic" || v.method === "bm25") &&
  num(v.top_k) &&
  num(v.returned_count) &&
  str(v.score_meaning) &&
  Array.isArray(v.results) &&
  v.results.every(result) &&
  timings(v.timings);
const hybrid = (v: unknown): v is HybridSearchResponse =>
  object(v) &&
  str(v.query) &&
  v.method === "hybrid" &&
  num(v.top_k) &&
  num(v.returned_count) &&
  str(v.score_meaning) &&
  identifier(v.identifier) &&
  Array.isArray(v.results) &&
  v.results.every(hybridResult) &&
  timings(v.timings);
const comparison = (v: unknown): v is Comparison =>
  object(v) &&
  str(v.query) &&
  search(v.semantic) &&
  v.semantic.method === "semantic" &&
  search(v.bm25) &&
  v.bm25.method === "bm25" &&
  num(v.total_ms);
const comparisonAll = (v: unknown): v is ComparisonAll =>
  object(v) &&
  str(v.query) &&
  search(v.semantic) &&
  v.semantic.method === "semantic" &&
  search(v.bm25) &&
  v.bm25.method === "bm25" &&
  hybrid(v.hybrid) &&
  v.hybrid.method === "hybrid" &&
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
  ): Promise<
    SearchResponse | HybridSearchResponse | Comparison | ComparisonAll
  > => {
    const options: RequestInit = {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ query, top_k }),
      signal,
    };
    if (method === "compare") return call(`search/${method}`, comparison, options);
    if (method === "compare-all")
      return call(`search/${method}`, comparisonAll, options);
    if (method === "hybrid") return call(`search/${method}`, hybrid, options);
    return call(`search/${method}`, search, options);
  },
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
