# SemanticBench-RS frontend

The local Next.js App Router interface compares the Rust semantic and BM25 search endpoints. Start the model and indexes and run the Axum API first; see [Chapter 8](../../tutorial/08-nextjs-search-interface.md) for complete setup, browser tests and offline instructions.

```sh
npm ci
npm run dev
```

Open http://localhost:3000. For production mode run `npm run build` and `npm run start`. Set the server-side `BACKEND_URL` when the backend is not on `http://127.0.0.1:8080`. The default demonstration is synthetic data; directory collections, persistent/incremental indexes, contextual metadata and retrieval-input inspection are also supported. See the [root README](../../README.md), [configuration reference](../../docs/CONFIGURATION.md) and [API reference](../../docs/API.md). This is an educational application, not a production search service.
