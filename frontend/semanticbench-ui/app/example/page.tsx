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
