//! A standalone, cross-process demonstration of persistent directory indexes.
//!
//! Run with:
//!   cargo run --release --manifest-path backend/Cargo.toml --example persistence_demo
//!
//! The demo copies the public fictional collection into a temporary workspace,
//! builds and persists an index, spawns a fresh process to prove a warm load and
//! result parity, modifies one copied source document, detects the stale cache,
//! refuses to rebuild in cache-only mode, and then rebuilds with auto mode.
use semanticbench::{
    chunking::{ChunkingStrategy, DirectoryChunkConfig},
    directory_index::{
        find_near_matches, initialize_directory, DirectoryIndexMode, DirectoryIndexSettings,
        DirectoryInitialization, IndexCompatibility, IndexInitializationMode,
    },
    hybrid,
    search::PassageMetadata,
    source::load_directory,
    Result,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    fs::OpenOptions,
    io::{self, Write},
    path::{Path, PathBuf},
    process::Command,
};

const DATASET_NAME: &str = "larkspur-works-persistence-demo";
const CHUNKING: DirectoryChunkConfig = DirectoryChunkConfig {
    strategy: ChunkingStrategy::Heading,
    max_tokens: 128,
    overlap: 0,
};
const QUERIES: [&str; 4] = [
    "How do I reverse a posted receipt?",
    "What happens when an inspection fails?",
    "CAPA-301",
    "ZX-404",
];
const TOP_K: usize = 5;

fn main() -> Result<()> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    match arguments.first().map(String::as_str) {
        Some("child-load") if arguments.len() == 2 => child_load(Path::new(&arguments[1])),
        Some("child-stale") if arguments.len() == 2 => child_stale(Path::new(&arguments[1])),
        None | Some("run") if arguments.len() <= 1 => parent(),
        _ => Err("usage: persistence_demo [run|child-load WORKSPACE|child-stale WORKSPACE]".into()),
    }
}

fn parent() -> Result<()> {
    let workspace = env::temp_dir().join(format!(
        "semanticbench-persistence-demo-{}",
        std::process::id()
    ));
    if workspace.exists() {
        fs::remove_dir_all(&workspace)?;
    }
    let docs = workspace.join("docs");
    let cache = workspace.join("cache");
    fs::create_dir_all(&cache)?;
    let public_docs = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../datasets/chunking/docs");
    copy_directory(&public_docs, &docs)?;

    println!("workspace: {}", workspace.display());
    println!("1. Loading a copied public fictional document collection.");
    let loaded = load_directory(&docs, Some(DATASET_NAME), &[])?;
    println!(
        "   {} documents, {} source bytes; fingerprint {}",
        loaded.corpus.documents.len(),
        loaded.source_bytes,
        loaded.fingerprint
    );
    println!("2. Building and persisting the directory index.");
    let settings = DirectoryIndexSettings {
        directory: cache.clone(),
        mode: DirectoryIndexMode::Auto,
    };
    let initialization = initialize_directory(&loaded, CHUNKING, &settings)?;
    print_diagnostics(&initialization);
    let index_id = initialization
        .lifecycle
        .index_id
        .clone()
        .expect("built index must have an identity");
    let baseline = DemoBaseline {
        dataset_id: loaded.corpus.dataset_id.clone(),
        source_fingerprint: loaded.fingerprint.clone(),
        index_id: index_id.clone(),
        document_count: initialization.semantic.document_count,
        passage_count: initialization.semantic.passages.len(),
        chunking: CHUNKING,
        queries: run_queries(&initialization)?,
    };
    let baseline_path = workspace.join("baseline.json");
    fs::write(&baseline_path, serde_json::to_vec_pretty(&baseline)?)?;
    println!(
        "3. Persisted index {index_id}; {} passages; baseline results written.",
        baseline.passage_count
    );

    println!("4. Terminating this process and starting a fresh cache-only process.");
    run_child("child-load", &workspace)?;
    println!("5. Modifying one copied test document (reporting/dashboard-metrics.md).");
    let modified_document = docs.join("reporting/dashboard-metrics.md");
    let mut file = OpenOptions::new().append(true).open(&modified_document)?;
    writeln!(
        file,
        "\n\nPersistence demonstration revision: the source content changed."
    )?;
    file.flush()?;
    drop(file);

    println!("6. Detecting the stale index and rebuilding in a fresh process.");
    run_child("child-stale", &workspace)?;
    println!(
        "Demonstration complete. The workspace remains for inspection at {}.",
        workspace.display()
    );
    Ok(())
}

fn child_load(workspace: &Path) -> Result<()> {
    let docs = workspace.join("docs");
    let baseline: DemoBaseline =
        serde_json::from_slice(&fs::read(workspace.join("baseline.json"))?)?;
    let loaded = load_directory(&docs, Some(DATASET_NAME), &[])?;
    if loaded.fingerprint != baseline.source_fingerprint
        || loaded.corpus.documents.len() != baseline.document_count
    {
        return Err("live source does not match the baseline source identity".into());
    }
    let settings = DirectoryIndexSettings {
        directory: workspace.join("cache"),
        mode: DirectoryIndexMode::CacheOnly,
    };
    let initialization = initialize_directory(&loaded, CHUNKING, &settings)?;
    if initialization.lifecycle.initialization_mode != IndexInitializationMode::Loaded {
        return Err("cache-only startup unexpectedly built an index".into());
    }
    if initialization.lifecycle.index_id.as_deref() != Some(baseline.index_id.as_str()) {
        return Err("warm startup selected a different index identity".into());
    }
    let actual = DemoBaseline {
        dataset_id: loaded.corpus.dataset_id.clone(),
        source_fingerprint: loaded.fingerprint.clone(),
        index_id: initialization
            .lifecycle
            .index_id
            .clone()
            .expect("loaded index must have an identity"),
        document_count: initialization.semantic.document_count,
        passage_count: initialization.semantic.passages.len(),
        chunking: CHUNKING,
        queries: run_queries(&initialization)?,
    };
    compare_baselines(&baseline, &actual)?;
    println!(
        "   warm child loaded {} documents and {} passages from persisted index {}.",
        actual.document_count, actual.passage_count, actual.index_id
    );
    println!("   identical query results, rankings, provenance, scores, and identifier outcomes.");
    Ok(())
}

fn child_stale(workspace: &Path) -> Result<()> {
    let docs = workspace.join("docs");
    let loaded = load_directory(&docs, Some(DATASET_NAME), &[])?;
    let expected = IndexCompatibility::directory(&loaded, CHUNKING);
    let settings = DirectoryIndexSettings {
        directory: workspace.join("cache"),
        mode: DirectoryIndexMode::Auto,
    };
    let near_matches = find_near_matches(&settings, &expected);
    if near_matches.is_empty() {
        return Err("expected to detect a stale cached index after modifying the source".into());
    }
    println!(
        "   detected stale cached index {}: {}",
        near_matches[0].index_id,
        near_matches[0].differences.join(", ")
    );

    let mut cache_only = settings.clone();
    cache_only.mode = DirectoryIndexMode::CacheOnly;
    match initialize_directory(&loaded, CHUNKING, &cache_only) {
        Ok(_) => return Err("cache-only startup unexpectedly reused a stale index".into()),
        Err(error) => println!("   cache-only startup correctly refused to build: {error}"),
    }

    println!("   rebuilding with automatic mode.");
    let rebuilt = initialize_directory(&loaded, CHUNKING, &settings)?;
    print_diagnostics(&rebuilt);
    if rebuilt.lifecycle.initialization_mode != IndexInitializationMode::Built {
        return Err("the refresh did not build a replacement index".into());
    }
    if rebuilt.lifecycle.index_id.as_deref() == near_matches.first().map(|m| m.index_id.as_str()) {
        return Err("the rebuilt index did not receive a new source identity".into());
    }
    println!(
        "   rebuilt index {} with {} documents and {} passages.",
        rebuilt.lifecycle.index_id.as_deref().unwrap_or("unknown"),
        rebuilt.semantic.document_count,
        rebuilt.semantic.passages.len()
    );
    Ok(())
}

fn run_child(mode: &str, workspace: &Path) -> Result<()> {
    let executable = env::current_exe()?;
    let status = Command::new(executable).arg(mode).arg(workspace).status()?;
    if !status.success() {
        return Err(format!("child process {mode} failed").into());
    }
    Ok(())
}

fn run_queries(initialization: &DirectoryInitialization) -> Result<Vec<DemoQuery>> {
    let mut results = Vec::new();
    for query in QUERIES {
        let semantic = initialization
            .semantic
            .search(&initialization.model, query, TOP_K)?
            .into_iter()
            .enumerate()
            .map(|(index, hit)| {
                make_hit(
                    index + 1,
                    &hit.passage.document_id,
                    &hit.passage.passage_id,
                    &hit.passage.title,
                    &hit.passage.text,
                    f64::from(hit.score),
                    hit.passage.metadata.as_ref(),
                    false,
                    None,
                    None,
                    None,
                )
            })
            .collect::<Vec<_>>();
        let bm25 = initialization
            .bm25
            .search(query, TOP_K)?
            .into_iter()
            .enumerate()
            .map(|(index, hit)| {
                let metadata = metadata_for(initialization, &hit.passage.passage_id);
                make_hit(
                    index + 1,
                    &hit.passage.document_id,
                    &hit.passage.passage_id,
                    &hit.passage.title,
                    &hit.passage.text,
                    hit.score,
                    metadata,
                    false,
                    None,
                    None,
                    None,
                )
            })
            .collect::<Vec<_>>();
        let hybrid = hybrid::search(
            &initialization.semantic,
            &initialization.bm25,
            &initialization.hybrid,
            &initialization.model,
            query,
            TOP_K,
        )
        .map_err(|error| io::Error::other(error.to_string()))?;
        let identifier = serde_json::to_value(&hybrid.identifier)?;
        let hybrid_hits = hybrid
            .results
            .into_iter()
            .map(|hit| {
                make_hit(
                    hit.rank,
                    &hit.document_id,
                    &hit.passage_id,
                    &hit.title,
                    &hit.passage_text,
                    hit.score,
                    hit.passage_metadata.as_ref(),
                    hit.identifier_match,
                    hit.semantic_rank,
                    hit.bm25_rank,
                    hit.relative_path.as_deref(),
                )
            })
            .collect::<Vec<_>>();
        results.push(DemoQuery {
            query: query.to_owned(),
            semantic,
            bm25,
            hybrid: hybrid_hits,
            identifier,
        });
    }
    Ok(results)
}

fn metadata_for<'a>(
    initialization: &'a DirectoryInitialization,
    passage_id: &str,
) -> Option<&'a PassageMetadata> {
    let index = initialization.hybrid.passage_index(passage_id)?;
    initialization
        .semantic
        .passages
        .get(index)?
        .metadata
        .as_ref()
}

#[allow(clippy::too_many_arguments)]
fn make_hit(
    rank: usize,
    document_id: &str,
    passage_id: &str,
    title: &str,
    text: &str,
    score: f64,
    metadata: Option<&PassageMetadata>,
    identifier_match: bool,
    semantic_rank: Option<usize>,
    bm25_rank: Option<usize>,
    relative_path_fallback: Option<&str>,
) -> DemoHit {
    DemoHit {
        rank,
        document_id: document_id.to_owned(),
        passage_id: passage_id.to_owned(),
        title: title.to_owned(),
        score,
        relative_path: metadata
            .map(|metadata| metadata.relative_path.clone())
            .or_else(|| relative_path_fallback.map(str::to_owned)),
        section_heading: metadata.and_then(|metadata| metadata.section_heading.clone()),
        heading_path: metadata
            .map(|metadata| metadata.heading_path.clone())
            .unwrap_or_default(),
        line_start: metadata.map(|metadata| metadata.line_start),
        line_end: metadata.map(|metadata| metadata.line_end),
        token_count: metadata.map(|metadata| metadata.token_count),
        chunking_strategy: metadata.map(|metadata| metadata.chunking_strategy.to_string()),
        text_sha256: format!("{:x}", Sha256::digest(text.as_bytes())),
        identifier_match,
        semantic_rank,
        bm25_rank,
    }
}

fn compare_baselines(expected: &DemoBaseline, actual: &DemoBaseline) -> Result<()> {
    if expected.dataset_id != actual.dataset_id
        || expected.source_fingerprint != actual.source_fingerprint
        || expected.index_id != actual.index_id
        || expected.document_count != actual.document_count
        || expected.passage_count != actual.passage_count
        || expected.chunking != actual.chunking
    {
        return Err("warm startup index identity or counts differ from the baseline".into());
    }
    if expected.queries.len() != actual.queries.len() {
        return Err("query result count differs from the baseline".into());
    }
    for (expected_query, actual_query) in expected.queries.iter().zip(&actual.queries) {
        if expected_query.query != actual_query.query {
            return Err("query order differs from the baseline".into());
        }
        compare_hits(
            "semantic",
            &expected_query.semantic,
            &actual_query.semantic,
            1e-6,
        )?;
        compare_hits("bm25", &expected_query.bm25, &actual_query.bm25, 1e-9)?;
        compare_hits("hybrid", &expected_query.hybrid, &actual_query.hybrid, 1e-9)?;
        if expected_query.identifier != actual_query.identifier {
            return Err(format!(
                "identifier outcome differs for query '{}'",
                expected_query.query
            )
            .into());
        }
    }
    Ok(())
}

fn compare_hits(
    method: &str,
    expected: &[DemoHit],
    actual: &[DemoHit],
    tolerance: f64,
) -> Result<()> {
    if expected.len() != actual.len() {
        return Err(format!("{method} result count differs from the baseline").into());
    }
    for (expected, actual) in expected.iter().zip(actual) {
        if expected.rank != actual.rank
            || expected.document_id != actual.document_id
            || expected.passage_id != actual.passage_id
            || expected.title != actual.title
            || expected.relative_path != actual.relative_path
            || expected.section_heading != actual.section_heading
            || expected.heading_path != actual.heading_path
            || expected.line_start != actual.line_start
            || expected.line_end != actual.line_end
            || expected.token_count != actual.token_count
            || expected.chunking_strategy != actual.chunking_strategy
            || expected.text_sha256 != actual.text_sha256
            || expected.identifier_match != actual.identifier_match
            || expected.semantic_rank != actual.semantic_rank
            || expected.bm25_rank != actual.bm25_rank
        {
            return Err(format!(
                "{method} ranking or passage provenance differs for passage '{}'",
                expected.passage_id
            )
            .into());
        }
        if (expected.score - actual.score).abs() > tolerance {
            return Err(format!(
                "{method} score differs for passage '{}': {} versus {}",
                expected.passage_id, expected.score, actual.score
            )
            .into());
        }
    }
    Ok(())
}

fn print_diagnostics(initialization: &DirectoryInitialization) {
    for diagnostic in &initialization.diagnostics {
        println!("   index: {diagnostic}");
    }
    println!(
        "   lifecycle: {} · {} · initialization {:.2} ms · footprint {} bytes",
        initialization.lifecycle.initialization_mode,
        initialization.lifecycle.compatibility,
        initialization.lifecycle.initialization_ms,
        initialization.lifecycle.disk_footprint_bytes.unwrap_or(0)
    );
}

fn copy_directory(source: &Path, destination: &Path) -> Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let target = destination.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_directory(&entry.path(), &target)?;
        } else if entry.file_type()?.is_file() {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

#[derive(Serialize, Deserialize)]
struct DemoBaseline {
    dataset_id: String,
    source_fingerprint: String,
    index_id: String,
    document_count: usize,
    passage_count: usize,
    chunking: DirectoryChunkConfig,
    queries: Vec<DemoQuery>,
}

#[derive(Serialize, Deserialize)]
struct DemoQuery {
    query: String,
    semantic: Vec<DemoHit>,
    bm25: Vec<DemoHit>,
    hybrid: Vec<DemoHit>,
    identifier: Value,
}

#[derive(Serialize, Deserialize)]
struct DemoHit {
    rank: usize,
    document_id: String,
    passage_id: String,
    title: String,
    score: f64,
    relative_path: Option<String>,
    section_heading: Option<String>,
    heading_path: Vec<String>,
    line_start: Option<usize>,
    line_end: Option<usize>,
    token_count: Option<usize>,
    chunking_strategy: Option<String>,
    text_sha256: String,
    identifier_match: bool,
    semantic_rank: Option<usize>,
    bm25_rank: Option<usize>,
}
