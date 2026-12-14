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
