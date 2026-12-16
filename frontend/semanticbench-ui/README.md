# SemanticBench-RS frontend

The local Next.js App Router interface compares the Rust semantic and BM25 search endpoints. Start the model and indexes and run the Axum API first; see [Chapter 8](../../tutorial/08-nextjs-search-interface.md) for complete setup, browser tests and offline instructions.

```sh
npm ci
npm run dev
```

The documented `npm run dev` and `npm run start` scripts pass `-H 127.0.0.1`, so the Next.js server listens on loopback. Open http://localhost:3000. For production mode run `npm run build` and `npm run start`. Set the server-side `BACKEND_URL` when the backend is not on `http://127.0.0.1:8080`. The default demonstration is synthetic data; directory collections, persistent/incremental indexes, contextual metadata and retrieval-input inspection are also supported. See the [root README](../../README.md), [configuration reference](../../docs/CONFIGURATION.md) and [API reference](../../docs/API.md). The application is unauthenticated and its same-origin proxy forwards the selected backend collection, including document retrieval. Loopback binding is the intended local security boundary, not authentication. Directory collections may contain sensitive documents, and persisted indexes may contain original source text and embeddings. Explicit network exposure is outside the supported educational configuration; a loopback backend alone does not protect an externally accessible frontend proxy. This is an educational application, not a production search service.
