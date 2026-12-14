import { test, expect } from "@playwright/test";
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
test("real backend comparison, examples, documents and mobile", async ({
  page,
  request,
}) => {
  test.setTimeout(60000);
  const evidence = resolve(process.cwd(), "../../docs/screenshots");
  mkdirSync(evidence, { recursive: true });
  await page.setViewportSize({ width: 1440, height: 1000 });
  await page.goto("/");
  await expect(page.getByText("Backend ready")).toBeVisible();
  const queries = [
    "equipment giving incorrect readings",
    "how to handle defective incoming material",
    "vendor sent us bad parts",
    "calibration failure",
    "SPEC-482",
    "PX-482",
    "T-118",
    "CAL-002",
    "how to cook pasta",
  ];
  const observations = [];
  for (const query of queries) {
    await page
      .locator(".examples")
      .getByRole("button", { name: query, exact: false })
      .first()
      .click();
    const response = page.waitForResponse(
      (r) =>
        r.url().endsWith("/api/backend/search/compare") &&
        r.request().method() === "POST",
    );
    await page.getByRole("button", { name: "Search", exact: true }).click();
    const body = await (await response).json();
    await expect(
      page
        .getByRole("region", { name: "Semantic results" })
        .locator(".result-card"),
    ).toHaveCount(body.semantic.returned_count);
    await expect(
      page
        .getByRole("region", { name: "BM25 results" })
        .locator(".result-card"),
    ).toHaveCount(body.bm25.returned_count);
    for (const [label, results] of [
      ["Semantic", body.semantic.results],
      ["BM25", body.bm25.results],
    ] as const) {
      const cards = page
        .getByRole("region", { name: `${label} results` })
        .locator(".result-card");
      for (let i = 0; i < results.length; i++) {
        await expect(cards.nth(i)).toContainText(results[i].document_id);
        await expect(cards.nth(i)).toContainText(results[i].score.toFixed(4));
      }
    }
    const a = new Set<string>(
        body.semantic.results.map(
          (x: { document_id: string }) => x.document_id,
        ),
      ),
      b = new Set<string>(
        body.bm25.results.map((x: { document_id: string }) => x.document_id),
      );
    const shared = [...a].filter((x) => b.has(x)).length;
    observations.push({
      query,
      semantic: body.semantic.results.map(
        (x: { document_id: string }) => x.document_id,
      ),
      bm25: body.bm25.results.map(
        (x: { document_id: string }) => x.document_id,
      ),
      shared,
      union: new Set([...a, ...b]).size,
      semantic_timings: body.semantic.timings,
      bm25_timings: body.bm25.timings,
    });
    if (query === "vendor sent us bad parts")
      await page.screenshot({
        path: resolve(evidence, "chapter-08-comparison.png"),
        fullPage: true,
      });
  }
  writeFileSync(
    resolve(process.cwd(), "../../benchmarks/chapter-08-observations.json"),
    JSON.stringify(
      {
        description:
          "Browser requests to local release backend; exploratory single runs, not benchmarks.",
        queries: observations,
      },
      null,
      2,
    ) + "\n",
  );
  await page
    .locator(".examples")
    .getByRole("button", { name: "SPEC-482", exact: false })
    .first()
    .click();
  await page.getByRole("button", { name: "Search", exact: true }).click();
  await expect(
    page.getByRole("region", { name: "BM25 results" }),
  ).toContainText("QIN-001");
  await page
    .getByRole("region", { name: "BM25 results" })
    .getByRole("button", { name: /Incoming Dimensional Inspection/ })
    .click();
  await expect(page.getByText("COMPLETE SOURCE DOCUMENT")).toBeVisible();
  await expect(
    page.getByText(/Measure the diameter of received shafts/),
  ).toBeVisible();
  const direct = await request.get(
    "http://127.0.0.1:18080/api/documents/QIN-001",
  );
  expect((await direct.json()).text).toContain("SPEC-482");
  await page.getByRole("button", { name: /Back to search results/ }).click();
  await page.setViewportSize({ width: 390, height: 844 });
  await expect(
    page.getByRole("region", { name: "Semantic results" }),
  ).toBeVisible();
  await expect(
    page.getByRole("region", { name: "BM25 results" }),
  ).toBeVisible();
  await page.screenshot({
    path: resolve(evidence, "chapter-08-mobile.png"),
    fullPage: true,
  });
});
test("hybrid identifier constraints through compare-all and hybrid-only", async ({
  page,
}) => {
  test.setTimeout(60000);
  const evidence = resolve(process.cwd(), "../../docs/screenshots");
  mkdirSync(evidence, { recursive: true });
  await page.setViewportSize({ width: 1440, height: 1000 });
  await page.goto("/");
  await expect(page.getByText("Backend ready")).toBeVisible();

  await page.getByLabel("SEARCH METHOD").selectOption("compare-all");
  await page.getByLabel("SEARCH QUERY").fill("SPEC-482");
  const comparison = page.waitForResponse(
    (response) =>
      response.url().endsWith("/api/backend/search/compare-all") &&
      response.request().method() === "POST",
  );
  await page.getByRole("button", { name: "Search", exact: true }).click();
  const comparisonBody = await (await comparison).json();
  expect(comparisonBody.hybrid.identifier.mode).toBe("identifier_only");
  expect(comparisonBody.hybrid.identifier.found).toBe(true);
  expect(comparisonBody.hybrid.results[0].document_id).toBe("QIN-001");
  await expect(
    page.getByRole("region", { name: "Semantic results" }),
  ).toBeVisible();
  await expect(
    page.getByRole("region", { name: "BM25 results" }),
  ).toBeVisible();
  await expect(
    page
      .getByRole("region", { name: "Semantic results" })
      .locator(".result-card")
      .first(),
  ).toBeVisible();
  await expect(
    page.getByRole("region", { name: "Hybrid results" }),
  ).toContainText("QIN-001");
  await expect(
    page.getByRole("region", { name: "Hybrid results" }),
  ).toContainText("EXACT ID");
  await page.screenshot({
    path: resolve(evidence, "chapter-09-compare-all.png"),
    fullPage: true,
  });

  await page.getByLabel("SEARCH QUERY").fill("SPEC-452");
  const missing = page.waitForResponse(
    (response) =>
      response.url().endsWith("/api/backend/search/compare-all") &&
      response.request().method() === "POST",
  );
  await page.getByRole("button", { name: "Search", exact: true }).click();
  const missingBody = await (await missing).json();
  expect(missingBody.hybrid.results).toHaveLength(0);
  expect(missingBody.hybrid.identifier.found).toBe(false);
  await expect(
    page
      .getByRole("region", { name: "Semantic results" })
      .locator(".result-card")
      .first(),
  ).toBeVisible();
  await expect(
    page.getByRole("region", { name: "Hybrid results" }),
  ).toContainText("No exact identifier match for SPEC-452");
  await expect(
    page
      .getByRole("region", { name: "Hybrid results" })
      .locator(".result-card"),
  ).toHaveCount(0);
  await page.screenshot({
    path: resolve(evidence, "chapter-09-missing-identifier.png"),
    fullPage: true,
  });

  await page.getByLabel("SEARCH METHOD").selectOption("hybrid");
  await page.getByLabel("SEARCH QUERY").fill("CAL-SPEC-17");
  const hybridOnly = page.waitForResponse(
    (response) =>
      response.url().endsWith("/api/backend/search/hybrid") &&
      response.request().method() === "POST",
  );
  await page.getByRole("button", { name: "Search", exact: true }).click();
  const hybridBody = await (await hybridOnly).json();
  expect(hybridBody.identifier.mode).toBe("identifier_only");
  expect(hybridBody.results[0].document_id).toBe("CAL-003");
  await expect(
    page.getByRole("region", { name: "Hybrid results" }),
  ).toContainText("CAL-003");
  await expect(
    page.getByRole("region", { name: "Semantic results" }),
  ).toHaveCount(0);
});
