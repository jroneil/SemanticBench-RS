# Chapter 6: BM25 keyword search

> **Historical scope.** This chapter belongs to the Chapters 01–08 build sequence. The current checkout includes Phases 09–14. Existing Git checkpoint: `chapter-06`. For the current integrated application, see the [tutorial index](README.md) and the [Phase 14C reconciliation report](../docs/TUTORIAL-AND-DOCUMENTATION-RECONCILIATION.md).

## Objectives and prerequisites

Build a lexical search engine in Rust, understand its scoring formula, persist an inverted index, and compare its rankings with the Chapter 5 semantic index. Complete Chapters 1–5 and have Rust/Cargo installed. BM25 itself uses no model, neural inference, GPU or network service. The semantic comparison additionally needs Chapter 5's cached model and index. The documents are synthetic educational material, not operating instructions.

## Traditional information retrieval and BM25

A tokenizer splits text into terms. **Term frequency** (TF) counts occurrences of a term within a passage; **document frequency** (DF) counts how many indexed passages contain that term. A term found in nearly every passage contributes less identifying information than a rare term. **Inverse document frequency** (IDF) captures that intuition. An **inverted index** maps each term to the passages containing it, instead of scanning every word in every passage for each query.

```mermaid
flowchart LR
 D[Passage text] --> T[Tokenize]
 T --> P[Term frequencies]
 P --> I[Term to postings index]
 Q[Query] --> U[Unique query terms]
 U --> I
 I --> S[BM25 scores]
 S --> R[Rank matching passages]
```

For a passage `d` and each distinct query term `t`, this tutorial uses:

```text
idf(t) = ln(1 + (N - df(t) + 0.5) / (df(t) + 0.5))
score(d, q) = sum over matching t of
    idf(t) * tf(t,d) * (k1 + 1)
    / (tf(t,d) + k1 * (1 - b + b * length(d) / average_length))
```

`N` is the number of indexed passages; `length` is the number of lexical tokens. The nonnegative smoothed IDF is a standard BM25 variant. TF saturation means that a second occurrence helps, but repeated words do not increase a score without bound. Length normalization reduces the advantage of a long passage containing more words. Here `k1 = 1.2` controls saturation and `b = 0.75` controls length normalization; `b = 0` disables that correction. We count each distinct query term once, and only passages with at least one match are returned. See the [Lucene BM25 documentation](https://lucene.apache.org/core/9_1_0/core/org/apache/lucene/search/similarities/BM25Similarity.html) and the [probabilistic retrieval overview](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/02/LearningBM25MSRTechReport.pdf).

### Work one score by hand

Suppose three passages have lengths 3, 2 and 2, so average length is `7/3`. The term `gauge` appears in two passages; in the first it appears twice. With `N=3`, `df=2`, `tf=2`, `k1=1.2`, `b=0.75`:

```text
idf = ln(1 + (3 - 2 + 0.5) / (2 + 0.5)) = 0.4700036292
score = 0.4700036292 * (2 * 2.2) / (2 + 1.2 * (0.25 + 0.75 * 3 / (7/3)))
      = 0.5981864372
```

The automated test independently checks this number. BM25 scores are ranking signals, not probabilities, and cannot be compared numerically with cosine scores.

## Standalone example

This complete [simple_bm25.rs](../backend/examples/simple_bm25.rs) implements the calculation directly over the five texts used in Chapter 5. Its simple tokenizer splits on punctuation; the reusable engine later in the chapter additionally preserves internal hyphens in identifiers.

```rust
use std::collections::{BTreeMap, BTreeSet};
fn tokens(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .collect()
}
fn main() {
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
    let words: Vec<Vec<String>> = documents.iter().map(|(_, text)| tokens(text)).collect();
    let average = words.iter().map(Vec::len).sum::<usize>() as f64 / words.len() as f64;
    let terms: BTreeSet<String> = tokens(query).into_iter().collect();
    let mut df = BTreeMap::new();
    for term in &terms {
        df.insert(term, words.iter().filter(|w| w.contains(term)).count());
    }
    let (k1, b) = (1.2, 0.75);
    let mut results: Vec<_> = documents
        .iter()
        .zip(&words)
        .map(|(doc, w)| {
            let mut score = 0.0;
            for term in &terms {
                let tf = w.iter().filter(|t| *t == term).count() as f64;
                if tf > 0.0 {
                    let count = df[term] as f64;
                    let idf = (1.0 + (words.len() as f64 - count + 0.5) / (count + 0.5)).ln();
                    score += idf * tf * (k1 + 1.0)
                        / (tf + k1 * (1.0 - b + b * w.len() as f64 / average));
                }
            }
            (doc, score)
        })
        .collect();
    results.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0 .0.cmp(b.0 .0)));
    println!("Query: {query}\nAverage document length: {average:.2} tokens");
    for (i, ((title, text), score)) in results.iter().enumerate() {
        println!("{}. {} ({:.4})\n   {}", i + 1, title, score, text);
    }
}
```

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example simple_bm25
```

Observed output (the standalone demonstration includes zero-scoring documents; the reusable engine returns only matches):

```text
Query: What should I do when a measuring device is giving incorrect readings?
Average document length: 9.40 tokens
1. Calibration Failure Procedure (3.5552)
   Isolate a measuring device that fails calibration and arrange adjustment.
2. Out-of-Tolerance Instrument Disposition (2.0319)
   Stop using a gauge with unreliable readings, tag it and notify quality.
3. Employee Training Requirements (0.0000)
   Employees complete role-specific training before working independently.
4. Equipment Preventive Maintenance (0.0000)
   Lubricate bearings and replace worn belts on scheduled machines.
5. Purchase Order Approval (0.0000)
   Purchasing reviews price and authorizes the supplier order.
```

## Reusable BM25 implementation

The complete [bm25.rs](../backend/src/bm25.rs) below is independent of `Embedder`. Its `Parameters` validates finite `k1 >= 0` and `0 <= b <= 1`. The tokenizer lowercases Unicode alphanumeric runs and keeps an ASCII hyphen only between alphanumerics: `SPEC-482`, `PX-482`, `T-118`, and `CAL-002` remain single lowercase tokens. Other punctuation separates terms; there is no stemming, synonym expansion, accent folding or stop-word removal. Unicode lowercase is not full Unicode normalization or locale-aware case folding.

`Index::build` counts terms in each passage, builds a sorted term-to-postings map, derives document frequencies from posting-list lengths, and computes average passage length. This corpus has one passage per document. It indexes **text only**, matching the Chapter 5 semantic vectors; titles and document IDs are returned as metadata but not searched. A future longer-document corpus needs a shared passage definition before comparisons can claim equivalent retrieval units.

`Index::search` deduplicates query terms, walks their postings, computes the positive IDF and saturation/length terms, then sorts by descending score and breaks ties by document ID and ordinal. Unknown terms produce no hits; an empty tokenized query is an error. Scores are computed only for matches. `Index::save` serializes the index, while `Index::load` reconstructs the expected index from the current corpus, fingerprint and parameters and compares the complete structure. This catches changed sources, bad parameters, corrupt postings and malformed JSON. The shared FNV-1a source fingerprint detects ordinary changes but is not a cryptographic integrity guarantee. The index file holds format version, dataset, tokenizer policy, parameters, passage metadata and lengths, term frequencies, document frequencies, postings and mean length.

```rust
//! Model-independent, exact BM25 keyword retrieval over document text.
use crate::{search::Corpus, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::Path,
};

fn invalid(s: &str) -> Box<dyn std::error::Error + Send + Sync> {
    io::Error::new(io::ErrorKind::InvalidData, s.to_owned()).into()
}
pub const TOKENIZER: &str = "unicode-alphanumeric-lowercase-internal-ascii-hyphen-v1";
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Parameters {
    pub k1: f64,
    pub b: f64,
}
impl Default for Parameters {
    fn default() -> Self {
        Self { k1: 1.2, b: 0.75 }
    }
}
impl Parameters {
    pub fn validate(self) -> Result<()> {
        if !self.k1.is_finite()
            || self.k1 < 0.0
            || !self.b.is_finite()
            || !(0.0..=1.0).contains(&self.b)
        {
            return Err(invalid("BM25 requires finite k1 >= 0 and 0 <= b <= 1"));
        }
        Ok(())
    }
}
/// Lowercase Unicode alphanumeric runs; preserve ASCII hyphens only between alphanumerics.
pub fn tokenize(text: &str) -> Vec<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut word = String::new();
    for (i, c) in chars.iter().copied().enumerate() {
        if c.is_alphanumeric() {
            word.extend(c.to_lowercase());
        } else if c == '-'
            && i > 0
            && i + 1 < chars.len()
            && chars[i - 1].is_alphanumeric()
            && chars[i + 1].is_alphanumeric()
        {
            word.push(c);
        } else if !word.is_empty() {
            out.push(std::mem::take(&mut word));
        }
    }
    if !word.is_empty() {
        out.push(word);
    }
    out
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Passage {
    pub document_id: String,
    pub title: String,
    pub passage_id: String,
    pub ordinal: usize,
    pub text: String,
    pub length: usize,
    pub frequencies: BTreeMap<String, usize>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Posting {
    pub passage: usize,
    pub frequency: usize,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Index {
    pub format_version: u32,
    pub dataset_id: String,
    pub fingerprint: String,
    pub tokenizer: String,
    pub parameters: Parameters,
    pub document_count: usize,
    pub passages: Vec<Passage>,
    pub document_frequencies: BTreeMap<String, usize>,
    pub inverted_index: BTreeMap<String, Vec<Posting>>,
    pub average_length: f64,
}
#[derive(Debug)]
pub struct Hit<'a> {
    pub passage: &'a Passage,
    pub score: f64,
}
impl Index {
    /// Current corpus has one semantic passage per document: index text only.
    pub fn build(corpus: &Corpus, fingerprint: String, parameters: Parameters) -> Result<Self> {
        parameters.validate()?;
        crate::search::validate_corpus(corpus)?;
        let mut passages = Vec::new();
        let mut postings: BTreeMap<String, Vec<Posting>> = BTreeMap::new();
        for (i, d) in corpus.documents.iter().enumerate() {
            let words = tokenize(&d.text);
            if words.is_empty() {
                return Err(invalid("document has no searchable terms"));
            }
            let mut frequencies = BTreeMap::new();
            for word in &words {
                *frequencies.entry(word.clone()).or_insert(0) += 1;
            }
            for (term, &frequency) in &frequencies {
                postings.entry(term.clone()).or_default().push(Posting {
                    passage: i,
                    frequency,
                });
            }
            passages.push(Passage {
                document_id: d.id.clone(),
                title: d.title.clone(),
                passage_id: format!("{}:0", d.id),
                ordinal: 0,
                text: d.text.clone(),
                length: words.len(),
                frequencies,
            });
        }
        let document_frequencies = postings
            .iter()
            .map(|(term, p)| (term.clone(), p.len()))
            .collect();
        let average_length =
            passages.iter().map(|p| p.length).sum::<usize>() as f64 / passages.len() as f64;
        Ok(Self {
            format_version: 1,
            dataset_id: corpus.dataset_id.clone(),
            fingerprint,
            tokenizer: TOKENIZER.into(),
            parameters,
            document_count: corpus.documents.len(),
            passages,
            document_frequencies,
            inverted_index: postings,
            average_length,
        })
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        if let Some(p) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(p)?;
        }
        fs::write(path, serde_json::to_vec(self)?)?;
        Ok(())
    }
    pub fn load(
        path: &Path,
        corpus: &Corpus,
        fingerprint: &str,
        parameters: Parameters,
    ) -> Result<Self> {
        let index: Self = serde_json::from_slice(&fs::read(path)?)?;
        let expected = Self::build(corpus, fingerprint.to_owned(), parameters)?;
        if index != expected {
            return Err(invalid(
                "stale, malformed, or incompatible BM25 index; rebuild it",
            ));
        }
        Ok(index)
    }
    pub fn search<'a>(&'a self, query: &str, k: usize) -> Result<Vec<Hit<'a>>> {
        self.parameters.validate()?;
        if self.passages.is_empty()
            || !self.average_length.is_finite()
            || self.average_length <= 0.0
        {
            return Err(invalid("empty or invalid BM25 index"));
        }
        let terms: BTreeSet<String> = tokenize(query).into_iter().collect();
        if terms.is_empty() {
            return Err(invalid("query has no searchable terms"));
        }
        let mut scores = vec![0.0; self.passages.len()];
        for term in terms {
            if let Some(postings) = self.inverted_index.get(&term) {
                let df = *self
                    .document_frequencies
                    .get(&term)
                    .ok_or_else(|| invalid("missing document frequency"))?;
                let idf =
                    (1.0 + (self.passages.len() as f64 - df as f64 + 0.5) / (df as f64 + 0.5)).ln();
                for posting in postings {
                    let p = self
                        .passages
                        .get(posting.passage)
                        .ok_or_else(|| invalid("invalid posting"))?;
                    let tf = posting.frequency as f64;
                    let denom = tf
                        + self.parameters.k1
                            * (1.0 - self.parameters.b
                                + self.parameters.b * p.length as f64 / self.average_length);
                    scores[posting.passage] += idf * tf * (self.parameters.k1 + 1.0) / denom;
                }
            }
        }
        let mut hits: Vec<_> = self
            .passages
            .iter()
            .zip(scores)
            .filter(|(_, s)| *s > 0.0)
            .map(|(passage, score)| Hit { passage, score })
            .collect();
        hits.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| a.passage.document_id.cmp(&b.passage.document_id))
                .then_with(|| a.passage.ordinal.cmp(&b.passage.ordinal))
        });
        hits.truncate(k);
        Ok(hits)
    }
}
```

## Complete command-line example

This complete [bm25_search.rs](../backend/examples/bm25_search.rs) uses the same corpus-loading code as semantic search but never calls the model loader:

```rust
use semanticbench::{
    bm25::{Index, Parameters},
    search::load_corpus,
    Result,
};
use std::{env, io, path::PathBuf, time::Instant};
fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let (corpus, fingerprint) =
        load_corpus(&root.join("../datasets/manufacturing/documents.json"))?;
    let path = root.join("indexes/manufacturing-bm25-v1.json");
    let params = Parameters::default();
    let cold = Instant::now();
    match args.first().map(String::as_str) {
        Some("build") | Some("rebuild") if args.len() == 1 => {
            if args[0] == "build" && path.exists() {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "index exists; use rebuild",
                )
                .into());
            }
            let index = Index::build(&corpus, fingerprint, params)?;
            let ms = cold.elapsed().as_secs_f64() * 1000.;
            index.save(&path)?;
            println!(
                "Indexed {} documents, {} passages; vocabulary: {}; k1={:.1}, b={:.2}",
                index.document_count,
                index.passages.len(),
                index.document_frequencies.len(),
                params.k1,
                params.b
            );
            println!(
                "Index creation: {ms:.2} ms; index size: {} bytes",
                std::fs::metadata(&path)?.len()
            );
        }
        Some("search") if args.len() == 2 || (args.len() == 4 && args[2] == "--top-k") => {
            let k = if args.len() == 4 { args[3].parse()? } else { 5 };
            let index = Index::load(&path, &corpus, &fingerprint, params)?;
            let load = cold.elapsed().as_secs_f64() * 1000.;
            let start = Instant::now();
            let hits = index.search(&args[1], k)?;
            let ms = start.elapsed().as_secs_f64() * 1000.;
            println!("Loaded {} documents, {} passages; vocabulary: {}; index size: {} bytes; k1={:.1}, b={:.2}",index.document_count,index.passages.len(),index.document_frequencies.len(),std::fs::metadata(&path)?.len(),params.k1,params.b);
            println!(
                "Index load and validation: {load:.2} ms; query: {}; search: {ms:.2} ms",
                args[1]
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
                "usage: bm25_search build|rebuild | search QUERY [--top-k N]",
            )
            .into())
        }
    }
    Ok(())
}
```

From the repository root:

```sh
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example bm25_search -- build
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example bm25_search -- search "SPEC-482" --top-k 5
cargo run --release --manifest-path backend/Cargo.toml --locked --offline --example bm25_search -- rebuild
```

`build` refuses to overwrite an existing index; use `rebuild` to replace it. The generated file under `backend/indexes/` is ignored by Git. A clean cache is sufficient for BM25 once Cargo dependencies are present: `HF_HOME=/tmp/semanticbench-no-model HF_HUB_OFFLINE=1` was used for an offline build, reload and search without model files.

Observed search output:

```text
Loaded 48 documents, 48 passages; vocabulary: 415; index size: 53040 bytes; k1=1.2, b=0.75
Index load and validation: 1.86 ms; query: SPEC-482; search: 0.02 ms
1. QIN-001 — Incoming Dimensional Inspection [QIN-001:0] 3.5602
   Measure the diameter of received shafts against drawing SPEC-482 and record results on the inspection sheet.
```

## Comparative experiments

The two saved indexes were checked for identical `(document_id, passage_id, text)` entries and source fingerprints before these runs. The original labels and Chapter 5 observations were preserved; separate [exploratory judgments](../datasets/manufacturing/chapter-06-exploratory-queries.json) were written from the source descriptions before running these nine queries. Rankings below show up to five document IDs, in order. BM25 may return fewer because it excludes zero-scoring passages. Full scores, per-query times and configuration are in [chapter-06-observations.json](../benchmarks/chapter-06-observations.json).

| Query | Semantic top five | BM25 top five |
|---|---|---|
| `equipment giving incorrect readings` | CAL-002, CAL-001, CAL-004, MNT-003, RCV-001 | CAL-002, MNT-004, SAF-002 |
| `how to handle defective incoming material` | SUP-004, NCR-004, CAPA-001, SUP-001, NCR-003 | SUP-004, QIN-003, RCV-003, NCR-004, INV-002 |
| `vendor sent us bad parts` | NCR-004, QIN-002, RCV-001, RCV-004, SUP-001 | MNT-004, QIN-002 |
| `calibration failure` | CAL-002, CAL-001, CAL-004, MNT-003, CAL-003 | CAL-004, CAL-002 |
| `SPEC-482` | RCV-002, CAL-003, QIN-001, RCV-003, WI-001 | QIN-001 |
| `PX-482` | RCV-002, QIN-001, CAL-003, WI-001, NCR-003 | RCV-002 |
| `T-118` | CAL-004, CAL-003, RCV-002, RCV-001, RCV-003 | CAL-004 |
| `CAL-002` | CAL-003, RCV-002, CAL-004, RCV-003, RCV-001 | No matches |
| `how to cook pasta` | RCV-003, WI-004, TRN-003, SAF-001, TRN-002 | RCV-003, SAF-004, CAPA-002, CAPA-003, CAPA-004 |

`SPEC-482` demonstrates lexical exact matching: QIN-001 was first for BM25 and third for semantic search. Both placed the `PX-482` and `T-118` documents first. Neither retrieved SUP-004 in the top five for `vendor sent us bad parts`, although both placed it first for `how to handle defective incoming material`. Thus BM25 did not resolve that phrasing sensitivity. For `CAL-002`, BM25 returned no hits because document IDs are metadata and `CAL-002` does not occur in the indexed text; neither system is configured to search metadata. Both returned misleading results for `how to cook pasta`, with BM25 matching common words. These observations compare rankings and preliminary judgments, never raw cosine scores with BM25 scores.

One release build indexed 48 passages with 415 terms into 53,040 bytes; index construction took 0.69 ms excluding source loading and saving. Separate process runs reported index load plus validation of 0.89–3.07 ms and search of 0.00–0.04 ms. These are single-run preliminary observations, not cold-start or controlled performance benchmarks; process startup and corpus loading are outside those timings. Semantic search additionally performs model loading and query embedding. Formal quality and latency evaluation belongs to Chapter 9.

## Troubleshooting

- **The BM25 index is missing or `-- build` says it exists.** Run the documented `bm25_search -- build` on a fresh checkout; use `-- rebuild` for an existing synthetic index. The BM25 example does not need the embedding model, but the integrated comparison does need the cached model.
- **An offline run fails.** Set `HF_HOME` to the cached model and use `HF_HUB_OFFLINE=1` only after the model is cached; see [RUN-AND-TEST](../docs/RUN-AND-TEST.md#b-first-time-setup).
- **A query returns no BM25 results.** Check the lexical terms, the active corpus and the index. BM25 uses exact token matching after its documented normalization; a semantic query can return passages that share no surface term.
- **Scores look small or incomparable.** BM25 scores are not cosine similarities, not probabilities and not directly comparable with semantic similarity. Compare ranks and read the score labels.
- **A relative path fails.** Run from the repository root with the documented manifest path; the complete commands and troubleshooting are in [RUN-AND-TEST](../docs/RUN-AND-TEST.md#j-troubleshooting).

## Tests, limitations and next chapter

```sh
HF_HOME=/tmp/semanticbench-no-model HF_HUB_OFFLINE=1 cargo test --release --manifest-path backend/Cargo.toml --locked --offline --test bm25
# The full suite additionally needs the pinned model cache:
HF_HOME="$PWD/reference-python/.cache/huggingface" HF_HUB_OFFLINE=1 cargo test --release --manifest-path backend/Cargo.toml --locked --offline
cargo fmt --manifest-path backend/Cargo.toml --check
cargo clippy --manifest-path backend/Cargo.toml --locked --offline --all-targets -- -D warnings
```

[BM25 tests](../backend/tests/bm25.rs) cover tokenization, hand-calculated scores, frequencies, saturation, length, ties, K, invalid inputs and index round trips. Altered postings, stale fingerprints, invalid parameters and malformed files are rejected. The simple tokenizer is intentionally smaller than the reusable tokenizer. Unicode combining marks, domain synonyms and stemming are not handled; no-match results and no-answer cases need explicit interpretation. The synthetic corpus and exploratory labels are too small to establish general retrieval quality. Chapter 7 will expose retrieval through a minimal API; no API or hybrid search is introduced here.

## Chapter navigation

**Previous:** [Chapter 5 — Semantic document search](05-semantic-document-search.md) · **Tutorial index:** [tutorial/README.md](README.md) · **Next:** [Chapter 7 — Axum REST API](07-axum-rest-api.md)
