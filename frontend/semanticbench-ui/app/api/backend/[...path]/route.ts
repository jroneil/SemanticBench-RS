import { NextRequest } from "next/server";

async function forward(
  request: NextRequest,
  context: { params: Promise<{ path: string[] }> },
) {
  const { path } = await context.params;
  const route = path.join("/");
  const allowed =
    request.method === "GET"
      ? /^(health|info|documents(?:\/[A-Za-z0-9-]+)?)$/.test(route)
      : /^(search\/(semantic|bm25|hybrid|compare|compare-all))$/.test(route);
  if (!allowed)
    return Response.json({ error: "Unknown API endpoint" }, { status: 404 });
  try {
    const base = process.env.BACKEND_URL || "http://127.0.0.1:8080";
    const upstream = await fetch(`${base.replace(/\/$/, "")}/api/${route}`, {
      method: request.method,
      headers: { "content-type": "application/json" },
      body: request.method === "POST" ? await request.text() : undefined,
      cache: "no-store",
      signal: AbortSignal.timeout(15000),
    });
    return new Response(await upstream.text(), {
      status: upstream.status,
      headers: {
        "content-type": "application/json",
        "cache-control": "no-store",
      },
    });
  } catch (error) {
    const timeout = error instanceof Error && error.name === "TimeoutError";
    return Response.json(
      {
        error: timeout
          ? "Backend request timed out"
          : "Backend connection unavailable",
      },
      { status: timeout ? 504 : 503 },
    );
  }
}
export const GET = forward;
export const POST = forward;
