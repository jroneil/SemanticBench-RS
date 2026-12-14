import { test, expect } from "@playwright/test";
import { api, overlap, type SearchResult } from "../lib/api";
const result = (id: string): SearchResult => ({
  rank: 1,
  document_id: id,
  passage_id: `${id}:0`,
  title: id,
  passage_text: id,
  score: 0.5,
});
test("overlap counts unique document IDs and handles empty inputs", () => {
  expect(overlap([], [])).toEqual({
    shared: [],
    leftOnly: [],
    rightOnly: [],
    union: 0,
  });
  expect(
    overlap(
      [result("A"), result("A"), result("B")],
      [result("B"), result("C")],
    ),
  ).toEqual({ shared: ["B"], leftOnly: ["A"], rightOnly: ["C"], union: 3 });
});
test("typed client constructs requests and rejects invalid responses", async () => {
  const original = globalThis.fetch;
  let request: RequestInit | undefined;
  try {
    globalThis.fetch = async (_input, init) => {
      request = init;
      return new Response(
        JSON.stringify({
          query: "q",
          method: "bm25",
          top_k: 3,
          returned_count: 0,
          score_meaning: "BM25",
          results: [],
          timings: {
            query_processing_ms: 0,
            query_embedding_ms: null,
            ranking_ms: 0,
            total_ms: 0,
          },
        }),
        { status: 200 },
      );
    };
    const response = await api.search("bm25", "q", 3);
    expect("method" in response && response.method).toBe("bm25");
    expect(JSON.parse(String(request?.body))).toEqual({ query: "q", top_k: 3 });
    globalThis.fetch = async () =>
      new Response(JSON.stringify({ bad: true }), { status: 200 });
    await expect(api.health()).rejects.toThrow("unexpected response");
    globalThis.fetch = async () => {
      throw new TypeError("network");
    };
    await expect(api.health()).rejects.toThrow("Unable to connect");
  } finally {
    globalThis.fetch = original;
  }
});
