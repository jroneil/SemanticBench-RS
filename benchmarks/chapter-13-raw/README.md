# Phase 13 raw acceptance evidence

`private-acceptance.json` is the sanitized, merged evidence from the optional
read-only private development collection acceptance. It is not required for public
reproduction.

The file contains cold and cache-only results for the Phase 13 baseline A and
the combined candidate F. It records the source tree revision and SHA-256
fingerprint, index identities, 1,126 documents and 19,369 passages, persisted
footprint, startup timings, six category query signatures, top-five result
counts and scores, historical direct-source ranks, context statistics,
cold/warm parity and the `PRIVATE-ID-001` / `CAL-002` identifier checks.

The committed evidence deliberately omits query text, source text, document
titles, filenames, relative paths and the private filesystem root. The
collection name `private-docs` and the public source fingerprint appear
because they identify the acceptance configuration; they were already part of
the Phase 12 evidence. Result signatures are SHA-256 hashes of normalized
top-five result identifiers and scores.

The public harness merges this file with:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
  --example evaluate_contextual_enrichment -- \
  --private-acceptance benchmarks/chapter-13-raw/private-acceptance.json \
  --output /tmp/chapter-13-contextual-enrichment.json
```

The sanitized file was produced from two local server processes (baseline and
combined candidate) on separate temporary caches, each queried after an `auto`
build and again after a `cache-only` process restart. The private collection is
read-only and is never copied into this repository. See
[docs/13-contextual-passage-enrichment.md](../../docs/13-contextual-passage-enrichment.md)
for the full acceptance observations and limitations. The research analysis,
including the corrected stock-count direct-source rank, is
[Paper 04](../../docs/whitepapers/04-contextual-passage-enrichment.md).
