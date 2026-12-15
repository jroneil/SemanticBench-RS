//! Reproducible persistence and startup benchmark for the public collection.
//!
//! Build the server binary first, then run:
//!   cargo build --release --manifest-path backend/Cargo.toml --locked --offline --bin semanticbench
//!   cargo run --release --manifest-path backend/Cargo.toml --locked --offline \
//!     --example evaluate_persistence
//!
//! The harness measures end-to-end server readiness using fresh and persisted
//! indexes, repeated cold/warm runs, stale and corrupt cache handling, current
//! chunking performance, and isolated library stage timings.
use semanticbench::{
    chunking::{chunk_document_profiled, ChunkingProfile, ChunkingStrategy, DirectoryChunkConfig},
    directory_index::{initialize_directory, DirectoryIndexMode, DirectoryIndexSettings},
    source::load_directory,
    Embedder, Result,
};
use serde_json::{json, Value};
use std::{
    env, fs,
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const DATASET_NAME: &str = "larkspur-works-docs-v1";
const CHUNKING: DirectoryChunkConfig = DirectoryChunkConfig {
    strategy: ChunkingStrategy::Heading,
    max_tokens: 128,
    overlap: 0,
};
const SERVER_TIMEOUT: Duration = Duration::from_secs(180);

struct ReadyRun {
    elapsed_ms: f64,
    peak_rss_kb: Option<u64>,
    resident_rss_kb: Option<u64>,
    info: Value,
}

struct FailureRun {
    elapsed_ms: f64,
    exit_success: bool,
    exit_code: Option<i32>,
    stderr_tail: String,
}

fn main() -> Result<()> {
    let mut cold_repetitions = 3usize;
    let mut warm_repetitions = 5usize;
    let mut output: Option<PathBuf> = None;
    let mut args = env::args().skip(1);
    while let Some(argument) = args.next() {
        match argument.as_str() {
            "--repetitions" => {
                let value = args
                    .next()
                    .ok_or("--repetitions requires a number")?
                    .parse::<usize>()?;
                if value == 0 {
                    return Err("--repetitions must be positive".into());
                }
                cold_repetitions = value;
                warm_repetitions = value + 2;
            }
            "--cold-repetitions" => {
                cold_repetitions = args
                    .next()
                    .ok_or("--cold-repetitions requires a number")?
                    .parse::<usize>()?;
            }
            "--warm-repetitions" => {
                warm_repetitions = args
                    .next()
                    .ok_or("--warm-repetitions requires a number")?
                    .parse::<usize>()?;
            }
            "--output" => {
                output = Some(PathBuf::from(args.next().ok_or("--output needs a path")?));
            }
            other => return Err(format!("unknown argument: {other}").into()),
        }
    }
    if cold_repetitions == 0 || warm_repetitions == 0 {
        return Err("repetition counts must be positive".into());
    }

    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repository root")
        .to_owned();
    let public_docs = repo_root.join("datasets/chunking/docs");
    let server = server_binary()?;
    let root = env::temp_dir().join(format!(
        "semanticbench-phase12-benchmark-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root)?;
    let docs = root.join("docs");
    let logs = root.join("logs");
    copy_directory(&public_docs, &docs)?;
    fs::create_dir_all(&logs)?;
    let loaded = load_directory(&docs, Some(DATASET_NAME), &[])?;
    let (git_revision, git_dirty) = git_state(&repo_root);

    let cold = cold_scenario(&server, &docs, &root, &logs, cold_repetitions)?;
    let warm = warm_scenario(&server, &docs, &root, &logs, warm_repetitions)?;
    let stale = stale_scenario(&server, &root, &logs)?;
    let corrupt = corrupt_scenario(&server, &root, &logs)?;
    let library = library_breakdown(&docs, &root)?;
    let chunking = chunking_comparison(&loaded)?;

    let report = json!({
        "tool": "evaluate_persistence",
        "generated_at_unix_ms": unix_ms(),
        "tested_git_revision": git_revision,
        "git_worktree_dirty": git_dirty,
        "package_version": env!("CARGO_PKG_VERSION"),
        "environment": environment(&repo_root),
        "model": {
            "id": semanticbench::MODEL,
            "revision": semanticbench::REVISION,
            "dimensions": 384
        },
        "dataset": {
            "id": loaded.corpus.dataset_id,
            "documents": loaded.corpus.documents.len(),
            "source_bytes": loaded.source_bytes,
            "fingerprint": loaded.fingerprint,
            "source_load": loaded.timings
        },
        "chunking": {
            "strategy": CHUNKING.strategy,
            "max_tokens": CHUNKING.max_tokens,
            "overlap": CHUNKING.overlap
        },
        "repetitions": {
            "cold": cold_repetitions,
            "warm": warm_repetitions
        },
        "scenarios": {
            "cold": cold,
            "warm": warm,
            "stale": stale,
            "corrupt": corrupt,
            "chunking": chunking
        },
        "library_breakdown": library
    });
    let text = serde_json::to_string_pretty(&report)?;
    if let Some(path) = output {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, text)?;
    } else {
        println!("{text}");
    }
    let _ = fs::remove_dir_all(&root);
    Ok(())
}

fn server_binary() -> Result<PathBuf> {
    let current = env::current_exe()?;
    let directory = current
        .parent()
        .and_then(Path::parent)
        .ok_or("cannot resolve the target directory from the benchmark executable")?;
    let name = if cfg!(windows) {
        "semanticbench.exe"
    } else {
        "semanticbench"
    };
    let server = directory.join(name);
    if !server.is_file() {
        return Err(format!(
            "server binary not found at {}; build it with `cargo build --release --bin semanticbench`",
            server.display()
        )
        .into());
    }
    Ok(server)
}

fn cold_scenario(
    server: &Path,
    docs: &Path,
    root: &Path,
    logs: &Path,
    repetitions: usize,
) -> Result<Value> {
    let mut runs = Vec::new();
    let mut times = Vec::new();
    for index in 0..repetitions {
        let cache = root.join(format!("cold-cache-{index}"));
        let port = free_port()?;
        let run = run_ready(
            server,
            docs,
            &cache,
            DirectoryIndexMode::Auto,
            port,
            logs,
            &format!("cold-{index}"),
        )?;
        require_mode(&run.info, "built", "cold")?;
        let cache_bytes = directory_size(&cache)?;
        times.push(run.elapsed_ms);
        runs.push(json!({
            "elapsed_ms": run.elapsed_ms,
            "peak_rss_kb": run.peak_rss_kb,
            "resident_rss_kb": run.resident_rss_kb,
            "cache_bytes": cache_bytes,
            "index_lifecycle": run.info["index_lifecycle"],
            "document_count": run.info["document_count"],
            "passage_count": run.info["passage_count"]
        }));
    }
    Ok(json!({
        "runs": runs,
        "elapsed_ms": aggregate(&times)
    }))
}

fn warm_scenario(
    server: &Path,
    docs: &Path,
    root: &Path,
    logs: &Path,
    repetitions: usize,
) -> Result<Value> {
    let cache = root.join("warm-cache");
    let setup = run_ready(
        server,
        docs,
        &cache,
        DirectoryIndexMode::Auto,
        free_port()?,
        logs,
        "warm-setup",
    );
    // The setup run uses its own port.
    let setup = match setup {
        Ok(run) => run,
        Err(error) => return Err(format!("warm setup failed: {error}").into()),
    };
    let mut runs = Vec::new();
    let mut times = Vec::new();
    for index in 0..repetitions {
        let port = free_port()?;
        let run = run_ready(
            server,
            docs,
            &cache,
            DirectoryIndexMode::CacheOnly,
            port,
            logs,
            &format!("warm-{index}"),
        )?;
        require_mode(&run.info, "loaded", "warm")?;
        let cache_bytes = directory_size(&cache)?;
        times.push(run.elapsed_ms);
        runs.push(json!({
            "elapsed_ms": run.elapsed_ms,
            "peak_rss_kb": run.peak_rss_kb,
            "resident_rss_kb": run.resident_rss_kb,
            "cache_bytes": cache_bytes,
            "index_lifecycle": run.info["index_lifecycle"],
            "document_count": run.info["document_count"],
            "passage_count": run.info["passage_count"]
        }));
    }
    let _ = setup;
    Ok(json!({
        "setup_elapsed_ms": setup.elapsed_ms,
        "runs": runs,
        "elapsed_ms": aggregate(&times)
    }))
}

fn stale_scenario(server: &Path, root: &Path, logs: &Path) -> Result<Value> {
    let docs = root.join("stale-docs");
    let cache = root.join("stale-cache");
    copy_directory(&root.join("docs"), &docs)?;
    let setup = run_ready(
        server,
        &docs,
        &cache,
        DirectoryIndexMode::Auto,
        free_port()?,
        logs,
        "stale-setup",
    )?;
    let document = docs.join("reporting/dashboard-metrics.md");
    let mut file = fs::OpenOptions::new().append(true).open(&document)?;
    writeln!(
        file,
        "\n\nPersistence benchmark revision: source content changed."
    )?;
    file.flush()?;
    drop(file);

    let failure = run_failure(
        server,
        &docs,
        &cache,
        DirectoryIndexMode::CacheOnly,
        free_port()?,
        logs,
        "stale-cache-only-failure",
    )?;
    if !failure
        .stderr_tail
        .contains("cache-only startup refuses to build")
    {
        return Err("stale cache-only run did not report cache-only refusal".into());
    }
    let recovery = run_ready(
        server,
        &docs,
        &cache,
        DirectoryIndexMode::Auto,
        free_port()?,
        logs,
        "stale-auto-rebuild",
    )?;
    require_compatibility(&recovery.info, "stale", "stale rebuild")?;
    Ok(json!({
        "setup_elapsed_ms": setup.elapsed_ms,
        "cache_only_failure": {
            "elapsed_ms": failure.elapsed_ms,
            "exit_success": failure.exit_success,
            "exit_code": failure.exit_code,
            "stderr_tail": failure.stderr_tail
        },
        "auto_ready": {
            "elapsed_ms": recovery.elapsed_ms,
            "peak_rss_kb": recovery.peak_rss_kb,
            "resident_rss_kb": recovery.resident_rss_kb,
            "index_lifecycle": recovery.info["index_lifecycle"]
        }
    }))
}

fn corrupt_scenario(server: &Path, root: &Path, logs: &Path) -> Result<Value> {
    let docs = root.join("corrupt-docs");
    let cache = root.join("corrupt-cache");
    copy_directory(&root.join("docs"), &docs)?;
    let setup = run_ready(
        server,
        &docs,
        &cache,
        DirectoryIndexMode::Auto,
        free_port()?,
        logs,
        "corrupt-setup",
    )?;
    corrupt_embeddings(&cache)?;
    let failure = run_failure(
        server,
        &docs,
        &cache,
        DirectoryIndexMode::CacheOnly,
        free_port()?,
        logs,
        "corrupt-cache-only-failure",
    )?;
    if !failure
        .stderr_tail
        .contains("cache-only startup refuses to build")
    {
        return Err("corrupt cache-only run did not report cache-only refusal".into());
    }
    let recovery = run_ready(
        server,
        &docs,
        &cache,
        DirectoryIndexMode::Auto,
        free_port()?,
        logs,
        "corrupt-auto-rebuild",
    )?;
    require_compatibility(&recovery.info, "invalid-cache", "corrupt rebuild")?;
    Ok(json!({
        "setup_elapsed_ms": setup.elapsed_ms,
        "cache_only_failure": {
            "elapsed_ms": failure.elapsed_ms,
            "exit_success": failure.exit_success,
            "exit_code": failure.exit_code,
            "stderr_tail": failure.stderr_tail
        },
        "auto_ready": {
            "elapsed_ms": recovery.elapsed_ms,
            "peak_rss_kb": recovery.peak_rss_kb,
            "resident_rss_kb": recovery.resident_rss_kb,
            "index_lifecycle": recovery.info["index_lifecycle"]
        }
    }))
}

fn library_breakdown(docs: &Path, root: &Path) -> Result<Value> {
    let cache = root.join("library-cache");
    let settings = DirectoryIndexSettings {
        directory: cache.clone(),
        mode: DirectoryIndexMode::Auto,
    };
    let cold_source = load_directory(docs, Some(DATASET_NAME), &[])?;
    let cold = initialize_directory(&cold_source, CHUNKING, &settings)?;
    let cold_cache_bytes = directory_size(&cache)?;

    let warm_source = load_directory(docs, Some(DATASET_NAME), &[])?;
    let warm_settings = DirectoryIndexSettings {
        directory: cache,
        mode: DirectoryIndexMode::CacheOnly,
    };
    let warm = initialize_directory(&warm_source, CHUNKING, &warm_settings)?;
    Ok(json!({
        "cold": {
            "source_load": cold_source.timings,
            "index": cold.timings,
            "lifecycle": cold.lifecycle,
            "readiness_ms": cold_source.timings.total_ms + cold.timings.total_ms,
            "cache_bytes": cold_cache_bytes
        },
        "warm": {
            "source_load": warm_source.timings,
            "index": warm.timings,
            "lifecycle": warm.lifecycle,
            "cache_load": warm.timings.cache_load,
            "readiness_ms": warm_source.timings.total_ms + warm.timings.total_ms
        }
    }))
}

fn chunking_comparison(loaded: &semanticbench::source::DirectoryLoad) -> Result<Value> {
    let model = Embedder::load()?;
    let tokenizer = model.tokenizer();
    let mut configurations = Vec::new();
    for (id, config) in [
        ("heading-128-0-optimized", CHUNKING),
        (
            "fixed-128-0-reference",
            DirectoryChunkConfig {
                strategy: ChunkingStrategy::Fixed,
                max_tokens: 128,
                overlap: 0,
            },
        ),
    ] {
        let mut passages = 0usize;
        let mut profile = ChunkingProfile::default();
        let start = Instant::now();
        for document in &loaded.corpus.documents {
            let metadata = document
                .metadata
                .as_ref()
                .expect("directory document metadata");
            let is_markdown = metadata.extension.eq_ignore_ascii_case("md");
            let (chunks, part) =
                chunk_document_profiled(&document.text, &tokenizer, is_markdown, config)?;
            passages += chunks.len();
            add_profile(&mut profile, &part);
        }
        let wall_ms = start.elapsed().as_secs_f64() * 1000.0;
        configurations.push(json!({
            "id": id,
            "configuration": {
                "strategy": config.strategy,
                "max_tokens": config.max_tokens,
                "overlap": config.overlap
            },
            "passages": passages,
            "wall_ms": wall_ms,
            "profile": profile
        }));
    }
    Ok(json!({
        "dataset": loaded.corpus.dataset_id,
        "configurations": configurations
    }))
}

fn add_profile(total: &mut ChunkingProfile, part: &ChunkingProfile) {
    total.total_ms += part.total_ms;
    total.parse_ms += part.parse_ms;
    total.line_starts_ms += part.line_starts_ms;
    total.tokenization_ms += part.tokenization_ms;
    total.span_generation_ms += part.span_generation_ms;
    total.pack_ms += part.pack_ms;
    total.overlap_ms += part.overlap_ms;
    total.assembly_ms += part.assembly_ms;
    total.tokenizer_calls += part.tokenizer_calls;
    total.tokenized_bytes += part.tokenized_bytes;
    total.fits_checks += part.fits_checks;
    total.fits_bytes += part.fits_bytes;
    total.sections += part.sections;
    total.pieces += part.pieces;
    total.chunks += part.chunks;
    total.heading_path_clones += part.heading_path_clones;
}

fn run_ready(
    server: &Path,
    docs: &Path,
    cache: &Path,
    mode: DirectoryIndexMode,
    port: u16,
    logs: &Path,
    label: &str,
) -> Result<ReadyRun> {
    let stdout = logs.join(format!("{label}.stdout"));
    let stderr = logs.join(format!("{label}.stderr"));
    let mut command = server_command(server, docs, cache, mode, port)?;
    command
        .stdout(Stdio::from(fs::File::create(&stdout)?))
        .stderr(Stdio::from(fs::File::create(&stderr)?));
    let start = Instant::now();
    let mut child = command
        .spawn()
        .map_err(|error| io::Error::new(error.kind(), format!("cannot start server: {error}")))?;
    let deadline = start + SERVER_TIMEOUT;
    loop {
        if let Some(status) = child.try_wait()? {
            return Err(format_server_exit("before readiness", status, &stderr).into());
        }
        if health_ok(port) {
            break;
        }
        if Instant::now() >= deadline {
            stop_child(&mut child);
            return Err(format!(
                "timed out waiting for server readiness; stderr tail: {}",
                tail(&stderr, 2000)
            )
            .into());
        }
        thread::sleep(Duration::from_millis(25));
    }
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    let info = match http_get_json(port, "/api/info") {
        Ok(info) => info,
        Err(error) => {
            stop_child(&mut child);
            return Err(format!("cannot read server /api/info: {error}").into());
        }
    };
    let (peak_rss_kb, resident_rss_kb) = process_memory(child.id());
    stop_child(&mut child);
    Ok(ReadyRun {
        elapsed_ms,
        peak_rss_kb,
        resident_rss_kb,
        info,
    })
}

fn run_failure(
    server: &Path,
    docs: &Path,
    cache: &Path,
    mode: DirectoryIndexMode,
    port: u16,
    logs: &Path,
    label: &str,
) -> Result<FailureRun> {
    let stdout = logs.join(format!("{label}.stdout"));
    let stderr = logs.join(format!("{label}.stderr"));
    let mut command = server_command(server, docs, cache, mode, port)?;
    command
        .stdout(Stdio::from(fs::File::create(&stdout)?))
        .stderr(Stdio::from(fs::File::create(&stderr)?));
    let start = Instant::now();
    let mut child = command.spawn()?;
    let deadline = start + Duration::from_secs(30);
    loop {
        if health_ok(port) {
            stop_child(&mut child);
            return Err("server became ready but cache-only failure was expected".into());
        }
        if let Some(status) = child.try_wait()? {
            let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
            return Ok(FailureRun {
                elapsed_ms,
                exit_success: status.success(),
                exit_code: status.code(),
                stderr_tail: tail(&stderr, 2000),
            });
        }
        if Instant::now() >= deadline {
            stop_child(&mut child);
            return Err("timed out waiting for the expected cache-only failure".into());
        }
        thread::sleep(Duration::from_millis(25));
    }
}

fn stop_child(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

fn format_server_exit(label: &str, status: std::process::ExitStatus, stderr: &Path) -> String {
    format!(
        "server exited {label} with {status}; stderr tail: {}",
        tail(stderr, 2000)
    )
}

fn server_command(
    server: &Path,
    docs: &Path,
    cache: &Path,
    mode: DirectoryIndexMode,
    port: u16,
) -> Result<Command> {
    let mut command = Command::new(server);
    command
        .env("DOCUMENT_SOURCE", "directory")
        .env("DOCUMENT_ROOT", docs)
        .env("DATASET_NAME", DATASET_NAME)
        .env("DOCUMENT_CHUNK_STRATEGY", "heading")
        .env("DOCUMENT_CHUNK_TOKENS", CHUNKING.max_tokens.to_string())
        .env("DOCUMENT_CHUNK_OVERLAP", CHUNKING.overlap.to_string())
        .env("DIRECTORY_INDEX_DIR", cache)
        .env("DIRECTORY_INDEX_MODE", mode_name(mode))
        .env("LISTEN_ADDRESS", "127.0.0.1")
        .env("PORT", port.to_string())
        .env("SEMANTIC_CONCURRENCY", "1");
    Ok(command)
}

fn mode_name(mode: DirectoryIndexMode) -> &'static str {
    match mode {
        DirectoryIndexMode::Auto => "auto",
        DirectoryIndexMode::Rebuild => "rebuild",
        DirectoryIndexMode::Incremental => "incremental",
        DirectoryIndexMode::CacheOnly => "cache-only",
    }
}

fn require_mode(info: &Value, mode: &str, label: &str) -> Result<()> {
    if info["index_lifecycle"]["initialization_mode"] != mode {
        return Err(format!(
            "{label} lifecycle mode was {}, expected {mode}",
            info["index_lifecycle"]["initialization_mode"]
        )
        .into());
    }
    Ok(())
}

fn require_compatibility(info: &Value, status: &str, label: &str) -> Result<()> {
    if info["index_lifecycle"]["compatibility"] != status {
        return Err(format!(
            "{label} lifecycle compatibility was {}, expected {status}",
            info["index_lifecycle"]["compatibility"]
        )
        .into());
    }
    Ok(())
}

fn aggregate(values: &[f64]) -> Value {
    let mut sorted = values.to_vec();
    sorted.sort_by(|left, right| left.total_cmp(right));
    let median = if sorted.len() % 2 == 1 {
        sorted[sorted.len() / 2]
    } else {
        (sorted[sorted.len() / 2 - 1] + sorted[sorted.len() / 2]) / 2.0
    };
    json!({
        "samples": sorted,
        "median_ms": median,
        "min_ms": sorted.first().copied(),
        "max_ms": sorted.last().copied(),
        "count": sorted.len()
    })
}

fn health_ok(port: u16) -> bool {
    http_get(port, "/api/health")
        .is_ok_and(|response| response.contains("200 OK") && response.contains("\"status\":\"ok\""))
}

fn http_get(port: u16, path: &str) -> io::Result<String> {
    let address = SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = TcpStream::connect_timeout(&address, Duration::from_millis(300))?;
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    stream.set_write_timeout(Some(Duration::from_secs(2)))?;
    write!(
        stream,
        "GET {path} HTTP/1.0\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
    )?;
    let mut response = String::new();
    stream.read_to_string(&mut response)?;
    Ok(response)
}

fn http_get_json(port: u16, path: &str) -> Result<Value> {
    let response = http_get(port, path)?;
    let body = response
        .split_once("\r\n\r\n")
        .map(|(_, body)| body)
        .ok_or("server response has no HTTP body")?;
    Ok(serde_json::from_str(body)?)
}

fn free_port() -> Result<u16> {
    let listener = TcpListener::bind(("127.0.0.1", 0))?;
    Ok(listener.local_addr()?.port())
}

fn process_memory(pid: u32) -> (Option<u64>, Option<u64>) {
    let Ok(status) = fs::read_to_string(format!("/proc/{pid}/status")) else {
        return (None, None);
    };
    let field = |name: &str| {
        status
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|value| value.parse::<u64>().ok())
    };
    (field("VmHWM:"), field("VmRSS:"))
}

fn corrupt_embeddings(cache_root: &Path) -> Result<()> {
    for entry in fs::read_dir(cache_root)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let current = entry.path().join("current.json");
        if !current.is_file() {
            continue;
        }
        let pointer: Value = serde_json::from_slice(&fs::read(current)?)?;
        let generation = pointer["generation"]
            .as_str()
            .ok_or("cache pointer has no generation")?;
        fs::write(entry.path().join(generation).join("embeddings.bin"), b"")?;
        return Ok(());
    }
    Err("no cache entry found to corrupt".into())
}

fn tail(path: &Path, max_chars: usize) -> String {
    let bytes = fs::read(path).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let count = text.chars().count();
    if count <= max_chars {
        text
    } else {
        text.chars().skip(count - max_chars).collect()
    }
}

fn directory_size(root: &Path) -> Result<u64> {
    if !root.exists() {
        return Ok(0);
    }
    let mut total = 0u64;
    let mut stack = vec![root.to_owned()];
    while let Some(path) = stack.pop() {
        for entry in fs::read_dir(&path)? {
            let entry = entry?;
            let metadata = entry.metadata()?;
            if metadata.is_dir() {
                stack.push(entry.path());
            } else if metadata.is_file() {
                total += metadata.len();
            }
        }
    }
    Ok(total)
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

fn environment(repo_root: &Path) -> Value {
    json!({
        "os": env::consts::OS,
        "architecture": env::consts::ARCH,
        "available_parallelism": thread::available_parallelism().map(|value| value.get()).ok(),
        "cpu_model": cpu_model(),
        "memory_total_kb": memory_total_kb(),
        "rustc_version": command_output("rustc", &["--version"], repo_root),
        "cargo_version": command_output("cargo", &["--version"], repo_root)
    })
}

fn cpu_model() -> Option<String> {
    fs::read_to_string("/proc/cpuinfo")
        .ok()?
        .lines()
        .find_map(|line| {
            line.strip_prefix("model name")
                .and_then(|rest| rest.split_once(':'))
                .map(|(_, value)| value.trim().to_owned())
        })
}

fn memory_total_kb() -> Option<u64> {
    fs::read_to_string("/proc/meminfo")
        .ok()?
        .lines()
        .find_map(|line| {
            line.strip_prefix("MemTotal:")
                .and_then(|rest| rest.split_whitespace().next())
                .and_then(|value| value.parse::<u64>().ok())
        })
}

fn git_state(repo_root: &Path) -> (Option<String>, Option<bool>) {
    let revision = command_output("git", &["rev-parse", "HEAD"], repo_root);
    let dirty = command_output("git", &["status", "--porcelain"], repo_root)
        .map(|output| !output.trim().is_empty());
    (revision, dirty)
}

fn command_output(program: &str, arguments: &[&str], directory: &Path) -> Option<String> {
    Command::new(program)
        .args(arguments)
        .current_dir(directory)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}
