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
        document_count: 1,
        passage_count: 1,
        methods: ["semantic", "bm25"],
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
  await page.getByLabel("FILTER BY ID OR TITLE").fill("cal-002");
  await page.getByRole("button", { name: /CAL-002/ }).click();
  await expect(page.getByText("COMPLETE SOURCE DOCUMENT")).toBeVisible();
  await page.getByRole("button", { name: /About this lab/ }).click();
  await expect(page.getByText("synthetic", { exact: true })).toBeVisible();
  await expect(page.getByText("384", { exact: true })).toBeVisible();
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
