# Chapter 5: Local semantic document search

## Objectives and prerequisites

Turn the verified CPU embedding model into a small local search tool. You will index synthetic manufacturing documents, split long content into token-aware passages, save a local index and rank passages by meaning. Complete Chapters 1–4 and cache the pinned model and Rust dependencies first. This is retrieval of existing text: no generative language model, hosted inference or paid service is involved. All example procedures are fictional and must not be used operationally.

## A first search

Keyword search looks for matching terms; semantic search compares vector representations of meaning. Neither always wins: exact part numbers can be particularly important to keyword search. This complete [simple example](../backend/examples/simple_search.rs) embeds five short passages with the existing `Embedder`, embeds one question, computes dot products between normalized vectors, and sorts the scores:

```rust
use semanticbench::{Embedder, Result};
fn main() -> Result<()> {
    let documents = [
        (
            "Out-of-Tolerance Instrument Disposition",
            "Stop using a gauge with unreliable readings, tag it and notify quality.",
        ),
        (
            "Calibration Failure Procedure",
            "Isolate a measuring device that fails calibration and arrange adjustment.",
        ),
        (
            "Equipment Preventive Maintenance",
            "Lubricate bearings and replace worn belts on scheduled machines.",
        ),
        (
            "Purchase Order Approval",
            "Purchasing reviews price and authorizes the supplier order.",
        ),
        (
            "Employee Training Requirements",
            "Employees complete role-specific training before working independently.",
        ),
    ];
    let query = "What should I do when a measuring device is giving incorrect readings?";
    let model = Embedder::load()?;
    let texts: Vec<&str> = documents.iter().map(|(_, text)| *text).collect();
    let vectors = model.embed_batch(&texts)?;
    let q = model.embed(query)?;
    let mut ranked: Vec<_> = documents
        .iter()
        .zip(vectors.iter())
        .map(|(doc, vector)| {
            let score: f32 = q.iter().zip(vector).map(|(a, b)| a * b).sum();
            (doc, score)
        })
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0 .0.cmp(b.0 .0)));
    println!("Query: {query}");
    for (rank, ((title, text), score)) in ranked.iter().enumerate() {
        println!("{}. {} ({:.4})\n   {}", rank + 1, title, score, text);
    }
    Ok(())
}
```

From the repository root, use Chapter 3's cache and run entirely offline once dependencies and model files are present:

```sh
export HF_HOME="$PWD/reference-python/.cache/huggingface"
HF_HUB_OFFLINE=1 cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example simple_search
```

Observed CPU output:

```text
Query: What should I do when a measuring device is giving incorrect readings?
1. Calibration Failure Procedure (0.6993)
   Isolate a measuring device that fails calibration and arrange adjustment.
2. Out-of-Tolerance Instrument Disposition (0.6366)
   Stop using a gauge with unreliable readings, tag it and notify quality.
3. Purchase Order Approval (0.0971)
   Purchasing reviews price and authorizes the supplier order.
4. Equipment Preventive Maintenance (0.0711)
   Lubricate bearings and replace worn belts on scheduled machines.
5. Employee Training Requirements (-0.0740)
   Employees complete role-specific training before working independently.
```

The model connects a question about wrong readings with calibration and a gauge, although those terms differ. Scores are cosine similarities, not probabilities, and ordering is not guaranteed for every question.

## Indexing and searching

```mermaid
flowchart LR
 A[Documents] --> B[Token-aware passages]
 B --> C[Embed passages once]
 C --> D[Save vectors with document IDs]
```

```mermaid
flowchart LR
 Q[Question] --> E[Embed question]
 E --> S[Compare against saved vectors]
 D[Saved index] --> S
 S --> R[Rank and return passages]
```

Indexing reads documents, breaks long content into passages, embeds each passage, and retains vectors alongside IDs and text. Searching embeds only the new question, scans the existing vectors and returns the highest scores. Recomputing document embeddings for every query wastes work when the corpus has not changed. These passages are existing source content; the system does not compose an answer.

## Corpus and chunking

The versioned [synthetic dataset](../datasets/manufacturing/README.md) contains 48 fictional documents across calibration, maintenance, quality, inventory, safety and other topics. [documents.json](../datasets/manufacturing/documents.json) contains `dataset_id`, document IDs, titles and text. [queries.json](../datasets/manufacturing/queries.json) contains 24 preliminary queries and independently assigned relevant document IDs, including no-answer queries. They are not a validated evaluation set. Preserve the labels for future comparison rather than changing them to match current results.

MiniLM accepts at most 256 tokens including special tokens. The [search module](../backend/src/search.rs) copies the exact inference tokenizer with truncation disabled to obtain token offsets, then creates ordered text passages with configurable content-token size and overlap. It prefers sentence or paragraph boundaries, keeps document and passage IDs and checks each retokenized passage against the limit before indexing. The example uses 128 content tokens and 16 overlap; special tokens have room within 256. Empty documents are rejected and Unicode text uses tokenizer byte offsets. Splitting can lose context; larger chunks may dilute the specific information in a vector, while smaller chunks may omit context. An unusually difficult token boundary that cannot satisfy the budget produces an explicit error instead of silently discarding text.

## Reusable search and persistence

`Index::build` validates the corpus, chunks it, embeds passages in batches and stores normalized vectors. `Index::rank` uses dot products and an exact linear scan, with document ID and passage ordinal breaking ties. `timed_search` embeds the query and ranks it; empty or overlong queries are rejected. There is no vector database or approximate index. The code loads the model once per command.

The local JSON index stores version, dataset identity, a stable FNV-1a fingerprint of the source bytes, model revision, dimension, chunk settings, passage metadata and vectors. On reload, the program verifies these against the current source and tokenizer, including vector finiteness and norms; incompatible or stale indexes must be rebuilt. FNV-1a is a change detector, not a cryptographic integrity guarantee. Generated indexes are ignored by Git. The CLI's `build` avoids overwriting an existing index; `rebuild` explicitly replaces it.

## Complete runnable example

The full [semantic_search.rs](../backend/examples/semantic_search.rs) provides the command-line interface around the reusable implementation:

```rust
use semanticbench::{
    search::{load_corpus, timed_search, ChunkConfig, Index},
    Embedder, Result,
};
use std::{env, io, path::PathBuf, time::Instant};
fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let corpus_path = root.join("../datasets/manufacturing/documents.json");
    let index_path = root.join("indexes/manufacturing-v1.json");
    let config = ChunkConfig {
        max_tokens: 128,
        overlap: 16,
    };
    let (corpus, fingerprint) = load_corpus(&corpus_path)?;
    let start = Instant::now();
    let model = Embedder::load()?;
    println!(
        "Model load: {:.2} ms",
        start.elapsed().as_secs_f64() * 1000.
    );
    match args.first().map(String::as_str) {
        Some("build") | Some("rebuild") if args.len() == 1 => {
            if args[0] == "build" && index_path.exists() {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "index exists; use rebuild",
                )
                .into());
            }
            let start = Instant::now();
            let index = Index::build(&model, &corpus, fingerprint, config)?;
            let elapsed = start.elapsed().as_secs_f64() * 1000.;
            index.save(&index_path)?;
            println!(
                "Indexed {} documents, {} passages, {} dimensions",
                index.document_count,
                index.passages.len(),
                index.dimensions
            );
            println!(
                "Index creation: {:.2} ms; index size: {} bytes",
                elapsed,
                std::fs::metadata(&index_path)?.len()
            );
            println!("Index: {}", index_path.display());
        }
        Some("search") if args.len() == 2 || (args.len() == 4 && args[2] == "--top-k") => {
            let k = if args.len() == 4 {
                args[3].parse::<usize>()?
            } else {
                5
            };
            let index = Index::load(
                &index_path,
                &corpus,
                &fingerprint,
                config,
                &model.tokenizer(),
            )?;
            println!(
                "Loaded {} documents, {} passages, {} dimensions; index size: {} bytes",
                index.document_count,
                index.passages.len(),
                index.dimensions,
                std::fs::metadata(&index_path)?.len()
            );
            let (hits, embed_ms, rank_ms) = timed_search(&index, &model, &args[1], k)?;
            println!(
                "Query: {}\nQuery embedding: {:.2} ms; ranking: {:.2} ms",
                args[1], embed_ms, rank_ms
            );
            for (i, hit) in hits.iter().enumerate() {
                println!(
                    "{}. {} — {} [{}] {:.4}\n   {}",
                    i + 1,
                    hit.passage.document_id,
                    hit.passage.title,
                    hit.passage.passage_id,
                    hit.score,
                    hit.passage.text
                );
            }
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "usage: semantic_search build|rebuild | search QUERY [--top-k N]",
            )
            .into())
        }
    }
    Ok(())
}
```

Run these from the repository root, keeping `HF_HOME` set as above:

```sh
HF_HUB_OFFLINE=1 cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example semantic_search -- build
HF_HUB_OFFLINE=1 cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example semantic_search -- search "equipment giving incorrect readings" --top-k 5
HF_HUB_OFFLINE=1 cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example semantic_search -- rebuild
```

`build` is the first-time operation; use `rebuild` after corpus changes or when an index already exists. Search reloads the saved index and embeds only the query. Both build and search were verified offline with cached model files. The index lives at `backend/indexes/manufacturing-v1.json`; it is regenerated locally, not committed.

## Observed results and limitations

On Ubuntu 26.04.1 x86_64, Rust 1.100.0, a CPU release build and cached model, one build loaded the model in 112.18 ms and created an index in 646.07 ms: 48 documents, 48 passages, 384 dimensions and 237,293 bytes. Separate concurrent search processes reported query embedding from 42.45–108.51 ms and ranking about 0.03 ms. These are isolated preliminary observations, not a controlled benchmark; scheduling, warm-up and hardware affect them. Full recorded examples are in [chapter-05-observations.json](../benchmarks/chapter-05-observations.json).

| Query | Observed top results (cosine) | Interpretation |
|---|---|---|
| Measuring device giving incorrect readings | CAL-002 0.7268; CAL-001 0.6124 | Both labeled procedures appeared first. |
| `calibration failure` | CAL-002 0.6197 | Exact terminology retrieved the expected procedure. |
| `PX-482` | RCV-002 0.5924 | The matching part appeared first. |
| `SPEC-482` | RCV-002 0.4215; CAL-003 0.4056; QIN-001 0.3760 | The document containing the exact specification appeared third. |
| `how to cook pasta` | RCV-003 0.1410; WI-004 0.1209; TRN-003 0.1064 | The system still returns nearest documents for a no-answer query. |

These short synthetic documents each produce one passage; the chunk tests exercise longer documents. Results are passage-level, so multiple passages from one document can appear separately. There is no learned relevance threshold. Exact identifier behavior and no-answer queries need careful evaluation, and this small artificial corpus cannot establish real-world accuracy.

## Verification and next steps

```sh
HF_HUB_OFFLINE=1 cargo test --manifest-path backend/Cargo.toml --locked --offline
cargo fmt --manifest-path backend/Cargo.toml --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings
```

The [tests](../backend/tests/search.rs) cover validation, deterministic ties and top-K using hand-built vectors, Unicode, overlap and long-document coverage, index round trips, and stale or malformed files. Existing embedding and numerical parity tests also run. If a cache file is missing, populate the pinned model online as described in Chapter 3 before retrying offline. If the corpus changes, explicitly rebuild the index. Scores and timings may vary by platform.

This pattern can help locate relevant maintenance or quality records in an educational collection. Chapter 6 will introduce a keyword baseline over the same documents; no BM25 or hybrid search has been implemented here.
