# Chapter 5: Local semantic document search

> **Historical scope.** This chapter belongs to the Chapters 01–08 build sequence. The current checkout includes Phases 09–14. Existing Git checkpoint: `chapter-05`. For the current integrated application, see the [tutorial index](README.md) and the [Phase 14C reconciliation report](../docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md).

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

## Building the Reusable Semantic Search Engine

The [search module](../backend/src/search.rs) separates input data, passages, an index and ranked hits. The code excerpts below are from that file; `Result` and the model constants come from the existing `semanticbench` library. The complete module remains the authoritative runnable implementation.

### Represent documents, passages and an index


```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    pub id: String,
    pub title: String,
    pub text: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Corpus {
    pub dataset_id: String,
    pub documents: Vec<Document>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkConfig {
    pub max_tokens: usize,
    pub overlap: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Passage {
    pub document_id: String,
    pub title: String,
    pub passage_id: String,
    pub ordinal: usize,
    pub text: String,
    pub embedding: Vec<f32>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Index {
    pub format_version: u32,
    pub dataset_id: String,
    pub fingerprint: String,
    pub model: String,
    pub revision: String,
    pub dimensions: usize,
    pub chunking: ChunkConfig,
    pub document_count: usize,
    pub passages: Vec<Passage>,
}
#[derive(Debug)]
pub struct Hit<'a> {
    pub passage: &'a Passage,
    pub score: f32,
}
```

`Document` is the retrieval source: stable ID, title and text. `Corpus` groups documents under a dataset identity. `ChunkConfig` stores the maximum **content** tokens and desired overlap. A `Passage` keeps both document and passage identifiers, its position, exact text and normalized vector. `Index` records the model and revision, dimension, chunk settings, source fingerprint and passages, so a later load can check compatibility. `Hit` borrows the passage and adds its score; a hit does not own or duplicate the stored vector. Serde derives encode and decode the JSON structures.

One actual document from [documents.json](../datasets/manufacturing/documents.json) looks like:

```json
{
  "id": "CAL-001",
  "title": "Out-of-Tolerance Instrument Disposition",
  "text": "When a gauge produces unreliable measurements, stop using it, attach a hold tag, and notify quality. Assess products measured since its last acceptable verification."
}
```

The enclosing object contains `dataset_id` and a `documents` array. An actual saved index has this shape (the embedding and remaining passages are **abbreviated**; ellipses below are explanatory and this is not valid JSON):

```text
{
  "format_version": 1,
  "dataset_id": "synthetic-manufacturing-v1",
  "fingerprint": "fnv1a64:6c3fb6484bcf9bab",
  "model": "sentence-transformers/all-MiniLM-L6-v2",
  "revision": "1110a243fdf4706b3f48f1d95db1a4f5529b4d41",
  "dimensions": 384,
  "chunking": {"max_tokens": 128, "overlap": 16},
  "document_count": 48,
  "passages": [{
    "document_id": "CAL-001", "title": "Out-of-Tolerance Instrument Disposition",
    "passage_id": "CAL-001:0", "ordinal": 0,
    "text": "When a gauge produces unreliable measurements, stop using it, attach a hold tag, and notify quality. Assess products measured since its last acceptable verification.",
    "embedding": [-0.07217068, 0.02445651, -0.042998623, ... 381 more numbers ...]
  }, ... 47 more passages ...]
}
```

### Load, validate and fingerprint source data


```rust
pub fn load_corpus(path: &Path) -> Result<(Corpus, String)> {
    let bytes = fs::read(path)?;
    let corpus: Corpus = serde_json::from_slice(&bytes)?;
    validate_corpus(&corpus)?;
    // FNV-1a is a stable change detector, not a cryptographic integrity check.
    let mut hash = 0xcbf29ce484222325u64;
    for byte in &bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    Ok((corpus, format!("fnv1a64:{hash:016x}")))
}
pub fn validate_corpus(c: &Corpus) -> Result<()> {
    let mut ids = HashSet::new();
    if c.dataset_id.trim().is_empty() || c.documents.is_empty() {
        return Err(invalid("empty dataset identity or corpus"));
    }
    for d in &c.documents {
        if d.id.trim().is_empty() || d.title.trim().is_empty() || d.text.trim().is_empty() {
            return Err(invalid("document ID, title and text must be nonempty"));
        }
        if !ids.insert(&d.id) {
            return Err(invalid("duplicate document ID"));
        }
    }
    Ok(())
}
```

`load_corpus` reads bytes once, deserializes and validates the data, then computes FNV-1a over those same bytes. Even whitespace-only changes to the JSON change the fingerprint and require a rebuild. This simple fingerprint detects ordinary accidental changes; it is not collision-resistant or an authenticity check. Validation rejects an empty dataset, missing content and duplicate IDs, preventing ambiguous passage references. `deny_unknown_fields` on the input structures also catches unexpected document fields.

### Split using the model tokenizer


```rust
pub fn chunk(text: &str, tokenizer: &Tokenizer, config: ChunkConfig) -> Result<Vec<String>> {
    if config.max_tokens == 0 || config.max_tokens > 254 || config.overlap >= config.max_tokens {
        return Err(invalid(
            "chunk size must be 1..=254 and overlap smaller than chunk size",
        ));
    }
    if text.trim().is_empty() {
        return Err(invalid("empty document text"));
    }
    let mut tok = tokenizer.clone();
    tok.with_padding(None);
    tok.with_truncation(None::<TruncationParams>)?;
    let encoding = tok.encode(text, false)?;
    let offsets = encoding.get_offsets();
    if offsets.is_empty() {
        return Err(invalid("document contains no tokens"));
    }
    let mut result = Vec::new();
    let mut start = 0usize;
    let mut start_byte = 0usize;
    while start < offsets.len() {
        let mut end = (start + config.max_tokens).min(offsets.len());
        // Prefer ending after a sentence or paragraph when there is a useful boundary.
        if end < offsets.len() {
            for i in ((start + 1)..=end).rev() {
                let boundary = offsets[i].0;
                if text[..boundary].trim_end().ends_with(['.', '!', '?'])
                    || text[..boundary].ends_with("\n\n")
                {
                    end = i;
                    break;
                }
            }
        }
        let end_byte = if end == offsets.len() {
            text.len()
        } else {
            offsets[end].0
        };
        if end_byte <= start_byte
            || !text.is_char_boundary(start_byte)
            || !text.is_char_boundary(end_byte)
        {
            return Err(invalid("token offsets cannot form a valid passage"));
        }
        let passage = &text[start_byte..end_byte];
        // Retokenizing a split word can change token count: fail rather than truncate.
        if tok.encode(passage, true)?.len() > 256
            || tok.encode(passage, false)?.len() > config.max_tokens
        {
            return Err(invalid("passage exceeds token budget after retokenization"));
        }
        result.push(passage.to_owned());
        if end == offsets.len() {
            break;
        }
        let next = end.saturating_sub(config.overlap).max(start + 1);
        start = next;
        start_byte = offsets[next].0;
    }
    Ok(result)
}
```

The function clones the actual inference tokenizer and disables truncation and padding before reading token offsets. It selects up to `max_tokens` content tokens and looks backward for a sentence or paragraph boundary. Byte offsets preserve original Unicode text; the code checks UTF-8 boundaries before slicing. The next window backs up by `overlap` tokens when possible and advances by at least one token. Near short boundaries the actual overlap can be smaller than requested.

Retokenizing a piece can change its token count, for example when a word is split. The function rechecks both the content budget and the 256-token limit including special tokens. If it cannot form a valid passage, it returns an error instead of passing silently truncated content to the model. The original 48-document dataset has one passage per document, so the next section uses a deliberately longer input.

### Observe a long document and overlap

The following complete [demonstration](../backend/examples/chunking_demo.rs) constructs 24 numbered sentences, uses the existing `chunk` function with 64 content tokens and eight overlapping tokens, and verifies that the returned slices cover every original byte. It retokenizes each passage without truncation to count both content and special tokens.


```rust
use semanticbench::{
    search::{chunk, ChunkConfig},
    Embedder, Result,
};
use std::io;
use tokenizers::TruncationParams;

fn main() -> Result<()> {
    let model = Embedder::load()?;
    let mut tokenizer = model.tokenizer();
    tokenizer.with_padding(None);
    tokenizer.with_truncation(None::<TruncationParams>)?;
    let text = (1..=24)
        .map(|i| format!("Step {i}: Inspect gauge G-204 and record the reading. "))
        .collect::<String>();
    let config = ChunkConfig {
        max_tokens: 64,
        overlap: 8,
    };
    let passages = chunk(&text, &tokenizer, config)?;
    println!(
        "Original content tokens: {}",
        tokenizer.encode(text.as_str(), false)?.len()
    );
    println!(
        "Original bytes: {}; passages: {}",
        text.len(),
        passages.len()
    );
    let mut covered_end = 0;
    let mut previous_start = 0;
    for (i, passage) in passages.iter().enumerate() {
        let search_start = if i == 0 { 0 } else { previous_start + 1 };
        let start = text[search_start..]
            .find(passage)
            .ok_or_else(|| io::Error::other("passage not found in original"))?
            + search_start;
        let end = start + passage.len();
        if start > covered_end {
            return Err(io::Error::other("gap in passage coverage").into());
        }
        let overlap = covered_end.saturating_sub(start);
        let content_tokens = tokenizer.encode(passage.as_str(), false)?.len();
        let total_tokens = tokenizer.encode(passage.as_str(), true)?.len();
        if total_tokens > 256 {
            return Err(io::Error::other("passage exceeds model limit").into());
        }
        println!("Passage {i}: bytes [{start}, {end}), content tokens {content_tokens}, with special tokens {total_tokens}, overlap bytes {overlap}");
        if overlap > 0 {
            println!("  overlapping text: {:?}", &text[start..covered_end]);
        }
        println!("  text: {passage}");
        previous_start = start;
        covered_end = covered_end.max(end);
    }
    if covered_end != text.len() {
        return Err(io::Error::other("document tail not covered").into());
    }
    println!(
        "Coverage: all {} original bytes covered without gaps",
        text.len()
    );
    Ok(())
}
```

```sh
HF_HUB_OFFLINE=1 cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example chunking_demo
```

Set `HF_HOME` as shown earlier and populate the pinned cache before running offline. Actual output is summarized below; byte ranges are half-open, and token counts include the tokenizer's special tokens in the final column.

| Passage | Original byte range | Content tokens | With special tokens | Overlap with previous |
|---|---:|---:|---:|---:|
| 0 | `[0, 208)` | 52 | 54 | 0 bytes |
| 1 | `[178, 416)` | 60 | 62 | 30 bytes |
| 2 | `[386, 627)` | 60 | 62 | 30 bytes |
| 3 | `[597, 839)` | 60 | 62 | 30 bytes |
| 4 | `[809, 1051)` | 60 | 62 | 30 bytes |
| 5 | `[1021, 1263)` | 60 | 62 | 30 bytes |

The original was **312 content tokens and 1,263 bytes**. Each overlap in this example is `"G-204 and record the reading. "`; passage 0 ends with it and passage 1 starts with it, and the same pattern repeats. The program reported `Coverage: all 1263 original bytes covered without gaps`. Because it verifies both the union of ranges and each untruncated passage's token count, this specific demonstration shows no source text was silently truncated. Those checks do not prove behavior for every possible Unicode input.

### Build the index and batch embeddings

The following method is inside `impl Index`:

```rust
    pub fn build(
        model: &Embedder,
        corpus: &Corpus,
        fingerprint: String,
        config: ChunkConfig,
    ) -> Result<Self> {
        validate_corpus(corpus)?;
        let tokenizer = model.tokenizer();
        let mut passages = Vec::new();
        for d in &corpus.documents {
            for (ordinal, text) in chunk(&d.text, &tokenizer, config)?.into_iter().enumerate() {
                passages.push(Passage {
                    document_id: d.id.clone(),
                    title: d.title.clone(),
                    passage_id: format!("{}:{ordinal}", d.id),
                    ordinal,
                    text,
                    embedding: Vec::new(),
                });
            }
        }
        for batch in passages.chunks_mut(8) {
            let inputs: Vec<&str> = batch.iter().map(|p| p.text.as_str()).collect();
            let embeddings = model.embed_batch(&inputs)?;
            for (passage, embedding) in batch.iter_mut().zip(embeddings) {
                passage.embedding = embedding;
            }
        }
        Ok(Self {
            format_version: 1,
            dataset_id: corpus.dataset_id.clone(),
            fingerprint,
            model: MODEL.into(),
            revision: REVISION.into(),
            dimensions: 384,
            chunking: config,
            document_count: corpus.documents.len(),
            passages,
        })
    }
```

First validate the corpus, then chunk each document in source order. The document ID and zero-based ordinal form a stable passage ID such as `CAL-001:0`. `chunks_mut(8)` groups passages in small batches: `embed_batch` performs inference using the already-loaded model, and the returned vectors are assigned in the same order. Finally, the method stores the exact configuration and model identity alongside the vectors. Calling `Embedder::load()` once before this method avoids loading the weights for each passage.

### Save, reload and reject stale data

These methods are also inside `impl Index`:

```rust
    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent().filter(|x| !x.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, serde_json::to_vec(self)?)?;
        Ok(())
    }
    pub fn load(
        path: &Path,
        corpus: &Corpus,
        fingerprint: &str,
        config: ChunkConfig,
        tokenizer: &Tokenizer,
    ) -> Result<Self> {
        let index: Self = serde_json::from_slice(&fs::read(path)?)?;
        index.validate(corpus, fingerprint, config, tokenizer)?;
        Ok(index)
    }
    pub fn validate(
        &self,
        corpus: &Corpus,
        fingerprint: &str,
        config: ChunkConfig,
        tokenizer: &Tokenizer,
    ) -> Result<()> {
        validate_corpus(corpus)?;
        if self.format_version != 1
            || self.dataset_id != corpus.dataset_id
            || self.fingerprint != fingerprint
            || self.model != MODEL
            || self.revision != REVISION
            || self.dimensions != 384
            || self.chunking != config
            || self.document_count != corpus.documents.len()
        {
            return Err(invalid("stale or incompatible index; rebuild it"));
        }
        let mut expected = Vec::new();
        for d in &corpus.documents {
            for (ordinal, text) in chunk(&d.text, tokenizer, config)?.into_iter().enumerate() {
                expected.push((d, ordinal, text));
            }
        }
        if self.passages.len() != expected.len() {
            return Err(invalid("malformed index passage count"));
        }
        for (p, (d, i, text)) in self.passages.iter().zip(expected) {
            let norm = p.embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
            if p.document_id != d.id
                || p.title != d.title
                || p.ordinal != i
                || p.passage_id != format!("{}:{i}", d.id)
                || p.text != text
                || p.embedding.len() != 384
                || p.embedding.iter().any(|x| !x.is_finite())
                || (norm - 1.).abs() > 1e-5
            {
                return Err(invalid("malformed index passage or embedding"));
            }
        }
        Ok(())
    }
```

`save` creates the parent directory and writes compact JSON. `load` deserializes and calls `validate` before exposing the index. Validation checks version, dataset, fingerprint, model, revision, dimensions, chunk settings and document count. It then recreates the expected passages with the current tokenizer and checks every ID, title, ordinal and passage text. Each stored vector must be finite, 384-dimensional and approximately unit length. This verifies structure and compatibility; it does not cryptographically prove that an otherwise valid vector was generated from its passage. A stale or incompatible index must be rebuilt.

### Score, sort and select results

The next methods are inside `impl Index`:

```rust
    pub fn rank<'a>(&'a self, query: &[f32], top_k: usize) -> Result<Vec<Hit<'a>>> {
        if self.passages.is_empty() {
            return Err(invalid("empty index"));
        }
        if query.len() != 384
            || query.iter().any(|x| !x.is_finite())
            || (query.iter().map(|x| x * x).sum::<f32>().sqrt() - 1.).abs() > 1e-5
        {
            return Err(invalid(
                "query embedding must be a finite normalized 384-vector",
            ));
        }
        let mut hits: Vec<Hit<'_>> = self
            .passages
            .iter()
            .map(|p| Hit {
                passage: p,
                score: p.embedding.iter().zip(query).map(|(a, b)| a * b).sum(),
            })
            .collect();
        hits.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| a.passage.document_id.cmp(&b.passage.document_id))
                .then_with(|| a.passage.ordinal.cmp(&b.passage.ordinal))
        });
        hits.truncate(top_k);
        Ok(hits)
    }
    pub fn search<'a>(
        &'a self,
        model: &Embedder,
        query: &str,
        top_k: usize,
    ) -> Result<Vec<Hit<'a>>> {
        if query.trim().is_empty() {
            return Err(invalid("query cannot be empty"));
        }
        // Reject long queries instead of silently truncating them.
        let mut tokenizer = model.tokenizer();
        tokenizer.with_truncation(None::<TruncationParams>)?;
        tokenizer.with_padding(None);
        if tokenizer.encode(query, true)?.len() > 256 {
            return Err(invalid("query exceeds 256 tokens"));
        }
        self.rank(&model.embed(query)?, top_k)
    }
}
```

`search` rejects blank and overlong questions, embeds the query once, then calls `rank`. Since both query and stored vectors are normalized, their dot product is cosine similarity. `rank` rejects an empty index or invalid query vector, computes a score for every passage, sorts descending with `total_cmp`, and breaks equal scores by document ID and ordinal for deterministic output. `truncate(top_k)` selects at most K results; K of zero returns none. This is an exact linear scan, and results are passages rather than deduplicated documents.

### Call the library directly

Another Rust application can depend on the `semanticbench` crate by path, for example `semanticbench = { path = "/path/to/SemanticBench-RS/backend" }` in its own `Cargo.toml`. The following complete program uses the library API directly; run it from the repository root after building the index with the command below. It uses relative paths, so adapt them if your application's working directory differs. To build an index in code instead, call `Index::build(&model, &corpus, fingerprint, config)?` followed by `index.save(path)?`.


```rust
use semanticbench::{search::{load_corpus, ChunkConfig, Index}, Embedder, Result};
use std::path::Path;

fn main() -> Result<()> {
    let model = Embedder::load()?;
    let (corpus, fingerprint) = load_corpus(Path::new("datasets/manufacturing/documents.json"))?;
    let config = ChunkConfig { max_tokens: 128, overlap: 16 };
    let index = Index::load(Path::new("backend/indexes/manufacturing-v1.json"), &corpus, &fingerprint, config, &model.tokenizer())?;
    for hit in index.search(&model, "calibration failure", 2)? {
        println!("{} {:.4}: {}", hit.passage.document_id, hit.score, hit.passage.text);
    }
    Ok(())
}
```

```sh
HF_HUB_OFFLINE=1 cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example semantic_search -- build
```

If the index already exists, the `build` command reports that fact; use the existing file or explicitly run `rebuild`. In an external application, run its own binary with the same `HF_HOME` and `HF_HUB_OFFLINE=1`. Executing the direct-call program against the existing index returned `CAL-002` at `0.6197` followed by `CAL-001` at `0.4080` for `calibration failure`.

### What the tests prove

The [search tests](../backend/tests/search.rs) include a model-independent ranking case with hand-built unit vectors. This excerpt creates equal-scoring `a` and `b` passages, checks ID-based tie ordering and verifies top-K behavior:

```rust
    let mut index = Index {
        format_version: 1,
        dataset_id: "test".into(),
        fingerprint: "x".into(),
        model: MODEL.into(),
        revision: REVISION.into(),
        dimensions: 384,
        chunking: ChunkConfig {
            max_tokens: 16,
            overlap: 2,
        },
        document_count: 2,
        passages: vec![
            passage("b", vector(0)),
            passage("a", vector(0)),
            passage("c", vector(1)),
        ],
    };
    let hits = index.rank(&vector(0), 2)?;
    assert_eq!(
        hits.iter()
            .map(|h| h.passage.document_id.as_str())
            .collect::<Vec<_>>(),
        vec!["a", "b"]
    );
    assert_eq!(hits[0].score, 1.);
    assert!(index.rank(&vector(0), 0)?.is_empty());
    assert_eq!(index.rank(&vector(0), 20)?.len(), 3);
```

The model-dependent test builds a long Unicode document, checks overlapping chunks and token counts, and confirms that zero-overlap chunks concatenate back to the original. It saves and reloads an index and checks rankings, then checks rejection of a changed revision, changed source, malformed JSON, blank queries and empty documents. These checks are focused examples, not an exhaustive proof of retrieval quality.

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

## Troubleshooting

- **The model cannot load.** Point `HF_HOME` at the cached model and set `HF_HUB_OFFLINE=1` only when the files are already cached; the first fetch needs network access. The complete environment and model setup is in [RUN-AND-TEST](../docs/RUN-AND-TEST.md#b-first-time-setup).
- **The index is missing or the example says it already exists.** Run the documented `semantic_search -- build` on a fresh checkout; on an existing synthetic index use `-- rebuild` or skip the build. The application's default synthetic indexes live under the ignored `backend/indexes/` directory.
- **A relative path fails.** Run from the repository root and use the documented `--manifest-path`; do not assume another working directory.
- **A semantic result has no query word.** That is expected: cosine similarity uses the learned vector and is not lexical matching. Use BM25 and the comparison view to see the difference; neither score is a probability.
- **The browser cannot reach the API.** Start the backend on `127.0.0.1:8080`, then check `BACKEND_URL` in the Next.js process. The authoritative startup and port troubleshooting is in [RUN-AND-TEST](../docs/RUN-AND-TEST.md#j-troubleshooting).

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

## Chapter navigation

**Previous:** [Chapter 4 — Embedding correctness and parity](04-embedding-correctness-and-parity.md) · **Tutorial index:** [tutorial/README.md](README.md) · **Next:** [Chapter 6 — BM25 keyword search](06-bm25-keyword-search.md)
