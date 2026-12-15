import { test, expect, type Page } from "@playwright/test";
const result = (method: string, id = "CAL-002") => ({
  query: "calibration failure",
  method,
  top_k: 5,
  returned_count: 1,
  score_meaning:
    method === "semantic" ? "cosine similarity" : "BM25 relevance score",
  results: [
    {
      rank: 1,
      document_id: id,
      passage_id: `${id}:0`,
      title: "Calibration Failure Procedure",
      passage_text: "Isolate the measuring device.",
      score: 0.61,
    },
  ],
  timings: {
    query_processing_ms: 1,
    query_embedding_ms: method === "semantic" ? 2 : null,
    ranking_ms: 0.1,
    total_ms: 3,
  },
});
const hybridResult = (id = "QIN-001") => ({
  query: "SPEC-482",
  method: "hybrid",
  top_k: 5,
  returned_count: 1,
  score_meaning: "RRF score (k=60, higher is better)",
  identifier: {
    mode: "identifier_only",
    identifiers: ["SPEC-482"],
    found: true,
    message: null,
  },
  results: [
    {
      rank: 1,
      document_id: id,
      passage_id: `${id}:0`,
      title: "Incoming Dimensional Inspection",
      passage_text: "Measure received shafts against drawing SPEC-482.",
      score: 0.0328,
      identifier_match: true,
      semantic_rank: 3,
      bm25_rank: 1,
    },
  ],
  timings: {
    query_processing_ms: 1,
    query_embedding_ms: 2,
    ranking_ms: 0.1,
    total_ms: 3,
  },
});
const missingHybrid = (query = "SPEC-452") => ({
  ...hybridResult(),
  query,
  returned_count: 0,
  identifier: {
    mode: "identifier_only",
    identifiers: [query],
    found: false,
    message: `No exact identifier match for ${query} in the indexed collection.`,
  },
  results: [],
});
async function mock(page: Page) {
  await page.route("**/api/backend/**", async (route) => {
    const url = new URL(route.request().url());
    const path = url.pathname.split("/api/backend/")[1];
    let value: unknown;
    if (path === "health")
      value = {
        status: "ok",
        semantic_ready: true,
        bm25_ready: true,
        model_ready: true,
      };
    else if (path === "info")
      value = {
        version: "0.1.0",
        model: "model",
        revision: "abc",
        dimensions: 384,
        dataset_id: "synthetic",
        collection_name: "synthetic",
        source_type: "synthetic",
        supported_file_types: ["json"],
        document_count: 1,
        passage_count: 1,
        index_ready: true,
        index_build_ms: null,
        index_lifecycle: {
          initialization_mode: "loaded",
          compatibility: "compatible",
          validation: "valid",
          index_id: null,
          build_timestamp_unix_ms: null,
          initialization_ms: 1.5,
          disk_footprint_bytes: null,
          schema_version: 1,
        },
        chunking: { strategy: "fixed", max_tokens: 128, overlap: 16 },
        tail_balancing: { enabled: false, minimum_tail_tokens: 32 },
        context_enrichment: {
          semantic: { policy: "none", max_tokens: 48 },
          bm25: { policy: "none", max_tokens: 48 },
        },
        context_budget_policy:
          "preserve the full source passage; cap the heading prefix",
        context_statistics: {
          tail_balanced_passages: 0,
          semantic_context_passages: 0,
          bm25_context_passages: 0,
        },
        passage_transform_version: "phase13-tail-balancing-context-v1",
        methods: ["semantic", "bm25", "hybrid"],
        bm25_parameters: { k1: 1.2, b: 0.75 },
        index_format_versions: { semantic: 1, bm25: 1 },
      };
    else if (path === "documents")
      value = [{ id: "CAL-002", title: "Calibration Failure Procedure" }];
    else if (path === "documents/CAL-002")
      value = {
        id: "CAL-002",
        title: "Calibration Failure Procedure",
        text: "Complete document text.",
      };
    else if (path === "search/compare")
      value = {
        query: "calibration failure",
        semantic: result("semantic"),
        bm25: result("bm25"),
        total_ms: 5,
      };
    else if (path === "search/compare-all")
      value = {
        query: "SPEC-482",
        semantic: result("semantic", "QIN-001"),
        bm25: result("bm25", "QIN-001"),
        hybrid: hybridResult(),
        total_ms: 5,
      };
    else if (path === "search/hybrid") value = hybridResult();
    else if (path === "search/semantic") value = result("semantic");
    else if (path === "search/bm25") value = result("bm25");
    else return route.fulfill({ status: 404, json: { error: "not found" } });
    await route.fulfill({ json: value });
  });
}
test.beforeEach(async ({ page }) => {
  await mock(page);
  await page.goto("/");
});
test("comparison, request fields, overlap and source document", async ({
  page,
}) => {
  let posted: Record<string, unknown> | undefined;
  page.on("request", (r) => {
    if (r.url().endsWith("/search/compare")) posted = r.postDataJSON();
  });
  await page.getByRole("button", { name: /calibration failure/ }).click();
  await page.getByLabel("RESULTS").selectOption("10");
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(page.getByText("1 shared of 1 unique documents")).toBeVisible();
  expect(posted).toEqual({ query: "calibration failure", top_k: 10 });
  await page
    .getByRole("region", { name: "Semantic results" })
    .getByRole("button", { name: /Calibration Failure Procedure/ })
    .click();
  await expect(page.getByText("Complete document text.")).toBeVisible();
  await page.getByRole("button", { name: /Back to search results/ }).click();
  await expect(page.getByText("1 shared of 1 unique documents")).toBeVisible();
});
test("method selection, empty result, invalid query and backend error", async ({
  page,
}) => {
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(page.locator(".error[role=alert]")).toContainText(
    "Enter a search query",
  );
  await page.getByLabel("SEARCH METHOD").selectOption("bm25");
  await page.getByLabel("SEARCH QUERY").fill("xyz");
  await page.route("**/api/backend/search/bm25", (route) =>
    route.fulfill({
      json: { ...result("bm25"), query: "xyz", returned_count: 0, results: [] },
    }),
  );
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(page.getByText("No results returned by BM25.")).toBeVisible();
  await page.route("**/api/backend/search/bm25", (route) =>
    route.fulfill({ status: 503, json: { error: "backend unavailable" } }),
  );
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(page.locator(".error[role=alert]")).toContainText(
    "backend unavailable",
  );
});
test("loading keeps old result and ignores superseded response", async ({
  page,
}) => {
  await page.getByLabel("SEARCH METHOD").selectOption("semantic");
  await page.getByLabel("SEARCH QUERY").fill("first");
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(
    page.getByRole("region", { name: "Semantic results" }),
  ).toContainText("CAL-002");
  await page.route("**/api/backend/search/semantic", async (route) => {
    const body = route.request().postDataJSON();
    if (body.query === "slow") await new Promise((r) => setTimeout(r, 1200));
    await route
      .fulfill({
        json: {
          ...result("semantic", body.query === "slow" ? "CAL-001" : "CAL-004"),
          query: body.query,
        },
      })
      .catch(() => {});
  });
  await page.getByLabel("SEARCH QUERY").fill("slow");
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(page.getByRole("status")).toContainText(
    "Previous results remain visible",
  );
  await expect(
    page.getByRole("region", { name: "Semantic results" }),
  ).toContainText("CAL-002");
  await page.getByLabel("SEARCH QUERY").fill("new");
  await page.getByRole("button", { name: "Search again" }).click();
  await expect(
    page.getByRole("region", { name: "Semantic results" }),
  ).toContainText("CAL-004");
  await page.waitForTimeout(1300);
  await expect(
    page.getByRole("region", { name: "Semantic results" }),
  ).toContainText("CAL-004");
});
test("document filter and application information", async ({ page }) => {
  await page.getByRole("button", { name: /Documents/ }).click();
  await page.getByLabel("FILTER BY PATH, ID OR TITLE").fill("cal-002");
  await page.getByRole("button", { name: /CAL-002/ }).click();
  await expect(page.getByText("COMPLETE SOURCE DOCUMENT")).toBeVisible();
  await page.getByRole("button", { name: /About this lab/ }).click();
  await expect(page.getByText("synthetic", { exact: true })).toBeVisible();
  await expect(page.getByText("384", { exact: true })).toBeVisible();
  await expect(
    page.getByText("fixed · 128 tokens · overlap 16"),
  ).toBeVisible();
});
test("malformed API data is reported", async ({ page }) => {
  await page.route("**/api/backend/search/semantic", (route) =>
    route.fulfill({ json: { bad: true } }),
  );
  await page.getByLabel("SEARCH METHOD").selectOption("semantic");
  await page.getByLabel("SEARCH QUERY").fill("test");
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(page.locator(".error[role=alert]")).toContainText(
    "unexpected response",
  );
});

test("original passage, source headings and retrieval context are distinct", async ({
  page,
}) => {
  const base = result("semantic");
  await page.route("**/api/backend/search/semantic", (route) =>
    route.fulfill({
      json: {
        ...base,
        query: "pump isolation",
        results: [
          {
            ...base.results[0],
            passage_text: "Isolate the pump.",
            passage_metadata: {
              relative_path: "equipment/pumps.md",
              section_heading: "Preparation",
              heading_path: ["Service Manual", "Pump A", "Preparation"],
              line_start: 9,
              line_end: 21,
              token_count: 126,
              chunking_strategy: "heading",
              semantic_input:
                "Service Manual > Pump A > Preparation\n\nIsolate the pump.",
              bm25_input: "Service Manual > Pump A\n\nIsolate the pump.",
              context: {
                semantic_prefix: "Service Manual > Pump A > Preparation\n\n",
                bm25_prefix: "Service Manual > Pump A\n\n",
                semantic_prefix_tokens: 7,
                bm25_prefix_tokens: 5,
                semantic_content_tokens: 12,
                semantic_input_tokens: 14,
                bm25_content_tokens: 10,
                bm25_terms: 8,
                semantic_truncated: false,
                semantic_omitted: false,
                bm25_truncated: false,
                bm25_omitted: false,
              },
              tail_balanced: true,
            },
          },
        ],
      },
    }),
  );
  await page.getByLabel("SEARCH METHOD").selectOption("semantic");
  await page.getByLabel("SEARCH QUERY").fill("pump isolation");
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(page.getByText("Original source passage")).toBeVisible();
  await expect(
    page.getByText("Source headings: Service Manual › Pump A › Preparation"),
  ).toBeVisible();
  await expect(page.getByText("tail-balanced")).toBeVisible();
  await page.getByText("Retrieval context", { exact: true }).click();
  await expect(page.getByText("Semantic context", { exact: true })).toBeVisible();
  await expect(page.getByText("BM25 context", { exact: true })).toBeVisible();
  await expect(
    page.getByText("Service Manual > Pump A > Preparation", { exact: true }),
  ).toBeVisible();
});

test("empty comparison defines zero overlap", async ({ page }) => {
  await page.route("**/api/backend/search/compare", (route) =>
    route.fulfill({
      json: {
        query: "none",
        semantic: {
          ...result("semantic"),
          query: "none",
          returned_count: 0,
          results: [],
        },
        bm25: {
          ...result("bm25"),
          query: "none",
          returned_count: 0,
          results: [],
        },
        total_ms: 1,
      },
    }),
  );
  await page.getByLabel("SEARCH QUERY").fill("none");
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(page.getByText("0 shared of 0 unique documents")).toBeVisible();
  await expect(page.getByText(/0% \(both empty\)/)).toBeVisible();
});
test("hybrid identifier indicators and compare-all columns", async ({ page }) => {
  let posted: Record<string, unknown> | undefined;
  page.on("request", (request) => {
    if (request.url().endsWith("/search/hybrid"))
      posted = request.postDataJSON();
  });
  await page.getByLabel("SEARCH METHOD").selectOption("hybrid");
  await page.getByLabel("SEARCH QUERY").fill("SPEC-482");
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(
    page.getByRole("region", { name: "Hybrid results" }),
  ).toContainText("QIN-001");
  await expect(
    page.getByRole("region", { name: "Hybrid results" }),
  ).toContainText("Exact identifier match: SPEC-482");
  await expect(
    page.getByRole("region", { name: "Hybrid results" }),
  ).toContainText("EXACT ID");
  await expect(
    page.getByRole("region", { name: "Hybrid results" }),
  ).toContainText("Semantic rank 3 · BM25 rank 1");
  expect(posted).toEqual({ query: "SPEC-482", top_k: 5 });
  await page.getByLabel("SEARCH METHOD").selectOption("compare-all");
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(
    page.getByRole("region", { name: "Semantic results" }),
  ).toBeVisible();
  await expect(
    page.getByRole("region", { name: "BM25 results" }),
  ).toBeVisible();
  await expect(
    page.getByRole("region", { name: "Hybrid results" }),
  ).toBeVisible();
  await expect(
    page.getByText("Semantic ↔ BM25: 1 shared of 1 unique documents"),
  ).toBeVisible();
  await expect(
    page.getByText("Semantic ↔ Hybrid: 1 shared of 1 unique documents"),
  ).toBeVisible();
  await expect(
    page.getByText("BM25 ↔ Hybrid: 1 shared of 1 unique documents"),
  ).toBeVisible();
});
test("missing identifier keeps semantic results visible", async ({ page }) => {
  await page.route("**/api/backend/search/compare-all", (route) =>
    route.fulfill({
      json: {
        query: "SPEC-452",
        semantic: { ...result("semantic"), query: "SPEC-452" },
        bm25: { ...result("bm25"), query: "SPEC-452" },
        hybrid: missingHybrid(),
        total_ms: 5,
      },
    }),
  );
  await page.getByLabel("SEARCH METHOD").selectOption("compare-all");
  await page.getByLabel("SEARCH QUERY").fill("SPEC-452");
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(
    page.getByRole("region", { name: "Semantic results" }),
  ).toContainText("CAL-002");
  await expect(
    page.getByRole("region", { name: "Hybrid results" }),
  ).toContainText("No exact identifier match for SPEC-452");
  await expect(
    page
      .getByRole("region", { name: "Hybrid results" })
      .locator(".result-card"),
  ).toHaveCount(0);
});
test("directory collection hides synthetic examples and renders Markdown safely", async ({
  page,
}) => {
  await page.route("**/api/backend/info", (route) =>
    route.fulfill({
      json: {
        version: "0.1.0",
        model: "model",
        revision: "abc",
        dimensions: 384,
        dataset_id: "forgelogicworks-docs",
        collection_name: "forgelogicworks-docs",
        source_type: "directory",
        supported_file_types: ["md", "txt"],
        document_count: 2,
        passage_count: 2,
        index_ready: true,
        index_build_ms: 123.4,
        index_lifecycle: {
          initialization_mode: "built",
          compatibility: "missing",
          validation: "valid",
          index_id:
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
          build_timestamp_unix_ms: 1765000000000,
          initialization_ms: 123.4,
          disk_footprint_bytes: 295364,
          schema_version: 3,
        },
        last_index_operation: {
          mode: "incremental",
          previous_index_id:
            "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210",
          previous_source_fingerprint: "sha256:previous",
          fallback_reason: null,
          documents: 2,
          document_changes: {
            previous_documents: 2,
            current_documents: 2,
            unchanged: 1,
            added: 0,
            modified: 1,
            deleted: 0,
            renamed: 0,
            incompatible: 0,
          },
          passages: { total: 2, reused: 1, generated: 1, removed: 1 },
          embeddings: {
            total: 2,
            reused: 1,
            generated: 1,
            removed: 1,
            reuse_percentage: 50,
          },
          duration_ms: 123.4,
          source_revalidated: true,
        },
        chunking: { strategy: "heading", max_tokens: 128, overlap: 16 },
        tail_balancing: { enabled: false, minimum_tail_tokens: 32 },
        context_enrichment: {
          semantic: { policy: "none", max_tokens: 48 },
          bm25: { policy: "none", max_tokens: 48 },
        },
        context_budget_policy:
          "preserve the full source passage; cap the heading prefix",
        context_statistics: {
          tail_balanced_passages: 0,
          semantic_context_passages: 0,
          bm25_context_passages: 0,
        },
        passage_transform_version: "phase13-tail-balancing-context-v1",
        methods: ["semantic", "bm25", "hybrid"],
        bm25_parameters: { k1: 1.2, b: 0.75 },
        index_format_versions: { semantic: 2, bm25: 1 },
      },
    }),
  );
  await page.route("**/api/backend/documents", (route) =>
    route.fulfill({
      json: [
        {
          id: "doc-guide-md-1",
          title: "Guide",
          relative_path: "guide/guide.md",
        },
        {
          id: "doc-notes-txt-2",
          title: "Notes",
          relative_path: "notes.txt",
        },
      ],
    }),
  );
  await page.route("**/api/backend/documents/doc-guide-md-1", (route) =>
    route.fulfill({
      json: {
        id: "doc-guide-md-1",
        title: "Guide",
        relative_path: "guide/guide.md",
        text: "# Guide\n\n<script>window.__markdownExecuted = true</script>\n\nBody **text**. [unsafe](javascript:alert(1))",
        metadata: {
          filename: "guide.md",
          relative_path: "guide/guide.md",
          extension: "md",
          size_bytes: 74,
          content_hash: "fnv1a64:abcdef0123456789",
        },
      },
    }),
  );
  await page.route("**/api/backend/search/semantic", (route) =>
    route.fulfill({
      json: {
        query: "guide",
        method: "semantic",
        top_k: 5,
        returned_count: 1,
        score_meaning: "cosine similarity",
        results: [
          {
            rank: 1,
            document_id: "doc-guide-md-1",
            passage_id: "doc-guide-md-1:0",
            title: "Guide",
            passage_text: "Body text.",
            score: 0.5,
            relative_path: "guide/guide.md",
            passage_metadata: {
              relative_path: "guide/guide.md",
              section_heading: "Receipt reversal",
              heading_path: ["Guide", "Receipt reversal"],
              line_start: 5,
              line_end: 9,
              token_count: 42,
              chunking_strategy: "heading",
            },
          },
        ],
        timings: {
          query_processing_ms: 1,
          query_embedding_ms: 2,
          ranking_ms: 0.1,
          total_ms: 3,
        },
      },
    }),
  );
  await page.reload();
  await expect(page.locator(".collection-line")).toContainText(
    "forgelogicworks-docs",
  );
  await expect(page.locator(".collection-line")).toContainText(
    "local directory",
  );
  await page.getByRole("button", { name: /About this lab/ }).click();
  await expect(page.locator(".info-grid")).toContainText("Last index operation");
  await expect(page.locator(".info-grid")).toContainText("incremental update");
  await expect(page.locator(".info-grid")).toContainText("1 unchanged");
  await expect(page.locator(".info-grid")).toContainText(
    "1 reused / 2 (50.0%)",
  );
  await expect(
    page.getByText("Last index operation describes the persisted build"),
  ).toBeVisible();
  await page.getByRole("navigation").getByRole("button", { name: /Search/ }).click();
  await expect(
    page.getByRole("button", { name: /calibration failure/ }),
  ).toHaveCount(0);
  await expect(page.getByText("Collection notes")).toBeVisible();
  await page.getByLabel("SEARCH METHOD").selectOption("semantic");
  await page.getByLabel("SEARCH QUERY").fill("guide");
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(
    page.getByRole("region", { name: "Semantic results" }),
  ).toContainText("guide/guide.md");
  await expect(
    page.getByRole("region", { name: "Semantic results" }),
  ).toContainText("Guide › Receipt reversal");
  await expect(
    page.getByRole("region", { name: "Semantic results" }),
  ).toContainText("L5–L9");
  await page.getByRole("button", { name: /Documents/ }).click();
  await page.getByLabel("FILTER BY PATH, ID OR TITLE").fill("guide/guide");
  await page.getByRole("button", { name: /guide\/guide\.md/ }).click();
  await expect(page.locator(".source-document h2")).toHaveText("Guide");
  await expect(page.locator(".source-document .doc-meta")).toContainText(
    "guide.md",
  );
  await expect(page.locator(".source-document .doc-meta")).toContainText(
    "fnv1a64:abcdef0123456789",
  );
  await expect(page.locator(".source-document .markdown-body h1")).toHaveText(
    "Guide",
  );
  await expect(page.locator(".source-document script")).toHaveCount(0);
  await expect(
    page.locator('.markdown-body a[href^="javascript"]'),
  ).toHaveCount(0);
  expect(
    await page.evaluate(
      () =>
        (window as unknown as { __markdownExecuted?: boolean })
          .__markdownExecuted,
    ),
  ).toBeUndefined();
});
