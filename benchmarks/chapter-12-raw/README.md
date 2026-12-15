# Phase 12 raw measurements

These files preserve the raw, machine-readable measurements behind
[`../chapter-12-persistence.json`](../chapter-12-persistence.json). They were
captured on the verification machine described in
[`../../docs/12-persistent-directory-indexes-and-performance.md`](../../docs/12-persistent-directory-indexes-and-performance.md).
They contain no private document text, relative source filenames or absolute
private filesystem paths. The retrospective research analysis is
[Paper 03: The Computational Cost of Local Semantic Search](../../docs/whitepapers/03-index-persistence-and-performance.md),
published after Paper 04 (Phase 13A).

| File | What it records |
|---|---|
| `baseline-public-profile.json` | Pre-optimization `profile_chunking` run on the public 10-document collection, using the Phase 11 FNV source fingerprint and the Phase 11 heading/fixed code. |
| `baseline-private-chunking-profile.json` | Pre-optimization chunking-only profiling on the read-only 1,126-document collection. It records counts, timings, tokenizer work and the old FNV fingerprint only. |
| `optimized-private-chunking-profile.json` | Post-optimization profiling of the same private collection, including the Phase 12 SHA-256 source fingerprint and tokenization counters. |
| `optimized-public-profile.json` | Final public full-pipeline profiling, including embedding, BM25, hybrid construction and process peak memory. |
| `evaluate-persistence-public.json` | Clean-run public benchmark output from `evaluate_persistence`, recording all repeated cold/warm samples, stale/corrupt scenarios, library stages and Git state. |
| `baseline-private-heading-hash.json` | Phase 11 heading-128/0 aggregate chunk digest and passage count. |
| `baseline-private-fixed-hash.json` | Phase 11 fixed-128/0 aggregate chunk digest and passage count. |
| `optimized-private-heading-hash.json` | Phase 12 heading-128/0 digest; it matches the Phase 11 baseline. |
| `optimized-private-fixed-hash.json` | Phase 12 fixed-128/0 digest; it matches the Phase 11 baseline. |
| `regression-phase9.json` | Rerun of the Phase 9 synthetic benchmark to a temporary path. The historical artifact was not overwritten. |
| `regression-phase11.json` | Rerun of the Phase 11 chunking benchmark to a temporary path. The historical artifact was not overwritten. |
| `public-storage.json` | Public cache component sizes and per-document/per-passage calculations. |
| `public-search-memory.json` | Public server resident memory before and after 20 representative `compare-all` calls, plus the filesystem-cache caveat. |
| `private-info-cold.json` | Private `/api/info` lifecycle after the cold build. Contains no source path. |
| `private-info-warm.json` | Private `/api/info` lifecycle after a warm cache-only start. |
| `private-inspect.txt` | `index inspect` output for the selected private cache. |
| `private-cache-probe.json` | Warm source-load, validation, decode, model and lifecycle timings from the library probe. |
| `private-query-cold.json`, `private-query-warm.json` | Normalized query-result signatures, result counts, provenance booleans and identifier outcomes. Query text is not stored; query hashes are opaque. |
| `private-startup-cold.txt`, `private-startup-warm.txt` | Public-safe server startup summary lines from the private acceptance. |
| `private-memory.json`, `private-storage.json` | Private memory and cache-component measurements. |
| `private-acceptance-summary.json` | Combined private acceptance counts, timings, memory, storage, query parity and identifier checks. |
| `private-phase11-top-result-comparison.json` | Direct comparison of the private top sources with the historical Phase 11 observations, using booleans only. |

The aggregate digests are SHA-256 hashes of deterministic passage fields; they
are evidence that the same passage text, order, boundaries, metadata and
identifiers were produced. They are not content files.

The pre-optimization measurements were taken before the Phase 12 chunking
changes. The post-optimization measurements use the final code. Timings are
single-run observations except where the public benchmark artifact records
repeated samples; they are not controlled guarantees. The harness did not drop
the operating-system page cache, so cold index builds are application-cold, not
cold-filesystem, measurements.
