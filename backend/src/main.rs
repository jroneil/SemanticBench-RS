use semanticbench::{
    api::{router, AppState, StartupTimes},
    chunking::DirectoryPassageConfig,
    directory_index::{
        initialize_directory_configured_with_progress, inspect_cache, load_planning_previous,
        plan_incremental_update, remove_cache_entry, DirectoryIndexMode, DirectoryIndexSettings,
        IndexCompatibility, IndexInspection, IndexLifecycle,
    },
    progress::StartupProgress,
    source::{self, DirectoryLoad, SourceConfig},
    Result,
};
use std::{
    env,
    net::{IpAddr, SocketAddr},
};

const USAGE: &str = "\
Usage:
  semanticbench [serve]
  semanticbench index inspect [INDEX_ID]
  semanticbench index plan
  semanticbench index rebuild
  semanticbench index remove <INDEX_ID>
  semanticbench --help

Directory index settings:
  DIRECTORY_INDEX_DIR   cache directory (default: backend/indexes/directory)
  DIRECTORY_INDEX_MODE  auto (default), rebuild, incremental or cache-only
";

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || (args.len() == 1 && args[0] == "serve") {
        return serve().await;
    }
    if args[0] == "index" {
        return index_command(&args[1..]);
    }
    if args.len() == 1 && matches!(args[0].as_str(), "--help" | "-h") {
        print!("{USAGE}");
        return Ok(());
    }
    Err(format!("unknown command: {}\n\n{USAGE}", args.join(" ")).into())
}

async fn serve() -> Result<()> {
    let source = SourceConfig::from_env()?;
    let limit = env::var("SEMANTIC_CONCURRENCY")
        .unwrap_or_else(|_| "1".into())
        .parse::<usize>()?;
    let host = env::var("LISTEN_ADDRESS")
        .unwrap_or_else(|_| "127.0.0.1".into())
        .parse::<IpAddr>()?;
    let port = env::var("PORT")
        .unwrap_or_else(|_| "8080".into())
        .parse::<u16>()?;
    let show_progress = matches!(&source, SourceConfig::Directory { .. });
    let progress = if show_progress {
        StartupProgress::console()
    } else {
        StartupProgress::silent()
    };
    let (state, times) = match source {
        SourceConfig::Synthetic {
            dataset_path,
            semantic_index_path,
            bm25_index_path,
        } => AppState::load(&dataset_path, &semantic_index_path, &bm25_index_path, limit)?,
        SourceConfig::Directory {
            document_root,
            dataset_name,
            exclude,
            chunking,
            tail_balancing,
            context_enrichment,
        } => {
            let settings = DirectoryIndexSettings::from_env()?;
            let loaded = source::load_directory_with_progress(
                &document_root,
                dataset_name.as_deref(),
                &exclude,
                Some(&progress),
            )?;
            print_source_summary(&loaded);
            let initialization = initialize_directory_configured_with_progress(
                &loaded,
                DirectoryPassageConfig {
                    chunking,
                    tail_balancing,
                    context_enrichment,
                },
                &settings,
                &progress,
            )?;
            for diagnostic in &initialization.diagnostics {
                println!("index: {diagnostic}");
            }
            let times = StartupTimes {
                source_ms: loaded.timings.total_ms,
                model_ms: initialization.timings.model_load_ms,
                indexes_ms: initialization.lifecycle.initialization_ms,
                total_ms: loaded.timings.total_ms + initialization.timings.total_ms,
            };
            let state = AppState::load_persistent_directory(loaded.corpus, initialization, limit)?;
            (state, times)
        }
    };
    progress.stage("final readiness verification");
    let listener = tokio::net::TcpListener::bind(SocketAddr::new(host, port)).await?;
    progress.stage("application ready");
    println!(
        "source: {}; collection: {}; documents: {}; passages: {}",
        state.source_type(),
        state.collection_name(),
        state.document_count(),
        state.passage_count()
    );
    let (strategy, max_tokens, overlap) = state.chunking();
    println!("chunking: {strategy}; max tokens: {max_tokens}; overlap: {overlap}");
    let tail = state.tail_balancing();
    println!(
        "tail balancing: {}; minimum tail tokens: {}",
        tail.enabled, tail.minimum_tail_tokens
    );
    let context = state.context_enrichment();
    println!(
        "context enrichment: semantic {} (budget {}); BM25 {} (budget {})",
        context.semantic.policy,
        context.semantic.max_tokens,
        context.bm25.policy,
        context.bm25.max_tokens
    );
    print_lifecycle(state.index_lifecycle());
    println!(
        "startup: source {:.2} ms; model {:.2} ms; indexes {:.2} ms; total {:.2} ms; listening {}",
        times.source_ms,
        times.model_ms,
        times.indexes_ms,
        times.total_ms,
        listener.local_addr()?
    );
    axum::serve(listener, router(state))
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

fn index_command(args: &[String]) -> Result<()> {
    match args.first().map(String::as_str) {
        Some("inspect") => {
            if args.len() > 2 {
                return Err("usage: semanticbench index inspect [INDEX_ID]".into());
            }
            inspect_command(args.get(1).map(String::as_str))
        }
        Some("plan") => {
            if args.len() != 1 {
                return Err("usage: semanticbench index plan".into());
            }
            plan_command()
        }
        Some("rebuild") => {
            if args.len() != 1 {
                return Err("usage: semanticbench index rebuild".into());
            }
            rebuild_command()
        }
        Some("remove") => {
            let Some(id) = args.get(1) else {
                return Err("usage: semanticbench index remove <INDEX_ID>".into());
            };
            if args.len() != 2 {
                return Err("usage: semanticbench index remove <INDEX_ID>".into());
            }
            remove_command(id)
        }
        Some("--help") | Some("-h") => {
            print!("{USAGE}");
            Ok(())
        }
        _ => {
            Err(format!("usage: semanticbench index inspect|plan|rebuild|remove\n\n{USAGE}").into())
        }
    }
}

fn plan_command() -> Result<()> {
    let source = SourceConfig::from_env()?;
    let SourceConfig::Directory {
        document_root,
        dataset_name,
        exclude,
        chunking,
        tail_balancing,
        context_enrichment,
    } = source
    else {
        return Err("index plan requires DOCUMENT_SOURCE=directory".into());
    };
    let settings = DirectoryIndexSettings::from_env()?;
    let loaded = source::load_directory(&document_root, dataset_name.as_deref(), &exclude)?;
    let expected = IndexCompatibility::directory_configured(
        &loaded,
        &DirectoryPassageConfig {
            chunking,
            tail_balancing,
            context_enrichment,
        },
    );
    let Some(previous) = load_planning_previous(&settings, &expected, &loaded.corpus) else {
        let plan = semanticbench::incremental::IncrementalPlan::fallback(
            None,
            None,
            loaded.fingerprint.clone(),
            "no reusable previous index was found",
            0,
            loaded.corpus.documents.len(),
            0,
        );
        println!("{}", serde_json::to_string_pretty(&plan)?);
        return Ok(());
    };
    let plan = plan_incremental_update(&loaded.corpus, &previous, &expected)?;
    println!("{}", serde_json::to_string_pretty(&plan)?);
    Ok(())
}

fn inspect_command(filter: Option<&str>) -> Result<()> {
    let settings = DirectoryIndexSettings::from_env()?;
    let expected = match SourceConfig::from_env()? {
        SourceConfig::Synthetic { .. } => None,
        SourceConfig::Directory {
            document_root,
            dataset_name,
            exclude,
            chunking,
            tail_balancing,
            context_enrichment,
        } => {
            let loaded = source::load_directory(&document_root, dataset_name.as_deref(), &exclude)?;
            Some(IndexCompatibility::directory_configured(
                &loaded,
                &DirectoryPassageConfig {
                    chunking,
                    tail_balancing,
                    context_enrichment,
                },
            ))
        }
    };
    let reports = inspect_cache(&settings, expected.as_ref(), filter)?;
    if reports.is_empty() {
        if let Some(filter) = filter {
            return Err(format!("cached directory index {filter} was not found").into());
        }
        println!("No cached directory indexes found.");
        return Ok(());
    }
    for (index, report) in reports.iter().enumerate() {
        if index > 0 {
            println!();
        }
        print_inspection(report);
    }
    Ok(())
}

fn rebuild_command() -> Result<()> {
    let source = SourceConfig::from_env()?;
    let SourceConfig::Directory {
        document_root,
        dataset_name,
        exclude,
        chunking,
        tail_balancing,
        context_enrichment,
    } = source
    else {
        return Err("index rebuild requires DOCUMENT_SOURCE=directory".into());
    };
    let mut settings = DirectoryIndexSettings::from_env()?;
    settings.mode = DirectoryIndexMode::Rebuild;
    let progress = StartupProgress::console();
    let loaded = source::load_directory_with_progress(
        &document_root,
        dataset_name.as_deref(),
        &exclude,
        Some(&progress),
    )?;
    print_source_summary(&loaded);
    let initialization = initialize_directory_configured_with_progress(
        &loaded,
        DirectoryPassageConfig {
            chunking,
            tail_balancing,
            context_enrichment,
        },
        &settings,
        &progress,
    )?;
    for diagnostic in &initialization.diagnostics {
        println!("index: {diagnostic}");
    }
    print_lifecycle(&initialization.lifecycle);
    Ok(())
}

fn remove_command(id: &str) -> Result<()> {
    let settings = DirectoryIndexSettings::from_env()?;
    remove_cache_entry(&settings, id)?;
    println!("removed cached directory index {id}");
    Ok(())
}

fn print_source_summary(loaded: &DirectoryLoad) {
    for warning in &loaded.warnings {
        eprintln!("warning: {warning}");
    }
    println!(
        "documents: discovered {} documents from {} candidate files in {:.2} ms; read {:.2} ms; normalize {:.2} ms; hash {:.2} ms; fingerprint {:.2} ms; source bytes {}; skipped empty {}, unsupported {}, hidden {}, excluded {}, symlinks {}",
        loaded.stats.documents,
        loaded.stats.candidate_files,
        loaded.timings.discovery_ms,
        loaded.timings.read_ms,
        loaded.timings.normalize_ms,
        loaded.timings.content_hash_ms,
        loaded.timings.fingerprint_ms,
        loaded.source_bytes,
        loaded.stats.skipped_empty,
        loaded.stats.skipped_unsupported,
        loaded.stats.skipped_hidden,
        loaded.stats.skipped_excluded,
        loaded.stats.skipped_symlinks
    );
}

fn print_lifecycle(lifecycle: &IndexLifecycle) {
    println!(
        "index lifecycle: initialization {}; compatibility {}; validation {}; id {}; created {}; initialization {:.2} ms; footprint {}",
        lifecycle.initialization_mode,
        lifecycle.compatibility,
        lifecycle.validation,
        lifecycle.index_id.as_deref().unwrap_or("none"),
        lifecycle
            .build_timestamp_unix_ms
            .map(format_unix_ms)
            .unwrap_or_else(|| "not recorded".to_owned()),
        lifecycle.initialization_ms,
        lifecycle
            .disk_footprint_bytes
            .map(format_bytes)
            .unwrap_or_else(|| "unknown".to_owned())
    );
    println!(
        "index schema: {}",
        lifecycle
            .schema_version
            .map(|version| format!("v{version}"))
            .unwrap_or_else(|| "synthetic".to_owned())
    );
}

fn print_inspection(report: &IndexInspection) {
    println!("Index ID: {}", report.index_id);
    println!("  Validation: {}", report.validation);
    if report.differences.is_empty() {
        println!("  Compatibility: {}", report.compatibility);
    } else {
        println!(
            "  Compatibility: {} ({})",
            report.compatibility,
            report.differences.join(", ")
        );
    }
    println!(
        "  Source fingerprint: {}",
        report
            .source_fingerprint
            .as_deref()
            .unwrap_or("unavailable")
    );
    println!(
        "  Dataset: {}",
        report.dataset_id.as_deref().unwrap_or("unavailable")
    );
    println!(
        "  Model: {}",
        match (&report.model, &report.revision) {
            (Some(model), Some(revision)) => format!("{model} @ {revision}"),
            _ => "unavailable".to_owned(),
        }
    );
    println!(
        "  Chunking: {}",
        report
            .chunking
            .map(|chunking| format!(
                "{} · {} tokens · overlap {}",
                chunking.strategy, chunking.max_tokens, chunking.overlap
            ))
            .unwrap_or_else(|| "unavailable".to_owned())
    );
    println!(
        "  Tail balancing: {}",
        report
            .tail_balancing
            .map(|config| if config.enabled {
                format!(
                    "enabled · minimum tail {} tokens",
                    config.minimum_tail_tokens
                )
            } else {
                "disabled".to_owned()
            })
            .unwrap_or_else(|| "unavailable".to_owned())
    );
    println!(
        "  Context enrichment: {}",
        report
            .context_enrichment
            .map(|config| format!(
                "semantic {} (budget {}) · BM25 {} (budget {})",
                config.semantic.policy,
                config.semantic.max_tokens,
                config.bm25.policy,
                config.bm25.max_tokens
            ))
            .unwrap_or_else(|| "unavailable".to_owned())
    );
    println!(
        "  Schema version: {}",
        report
            .schema_version
            .map(|version| version.to_string())
            .unwrap_or_else(|| "unavailable".to_owned())
    );
    println!(
        "  Document catalog: {}",
        if report.has_document_catalog {
            "present"
        } else {
            "absent (legacy schema)"
        }
    );
    if let Some(version) = &report.document_preparation_version {
        println!("  Document preparation: {version}");
    }
    if let Some(operation) = &report.build_operation {
        println!(
            "  Last operation: {} · documents {} · {} passages reused / {} generated · {} embeddings reused ({:.1}%)",
            match operation.mode {
                semanticbench::incremental::IndexOperationMode::Full => "full",
                semanticbench::incremental::IndexOperationMode::Incremental => "incremental",
            },
            operation.documents,
            operation.passages.reused,
            operation.passages.generated,
            operation.embeddings.reused,
            operation.embeddings.reuse_percentage
        );
        if let Some(reason) = &operation.fallback_reason {
            println!("  Last fallback reason: {reason}");
        }
    }
    println!(
        "  Passage transform version: {}",
        report
            .passage_transform_version
            .as_deref()
            .unwrap_or("unavailable")
    );
    println!(
        "  Documents: {}",
        report
            .document_count
            .map(|value| value.to_string())
            .unwrap_or_else(|| "unavailable".to_owned())
    );
    println!(
        "  Passages: {}",
        report
            .passage_count
            .map(|value| value.to_string())
            .unwrap_or_else(|| "unavailable".to_owned())
    );
    println!(
        "  Created: {}",
        report
            .build_timestamp_unix_ms
            .map(format_unix_ms)
            .unwrap_or_else(|| "unavailable".to_owned())
    );
    println!(
        "  Format version: {}",
        report
            .schema_version
            .map(|value| value.to_string())
            .unwrap_or_else(|| "unavailable".to_owned())
    );
    println!(
        "  Disk footprint: {}",
        report
            .disk_footprint_bytes
            .map(format_bytes)
            .unwrap_or_else(|| "unavailable".to_owned())
    );
    println!(
        "  Current generation: {}",
        report.generation.as_deref().unwrap_or("unavailable")
    );
}

fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KiB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.2} MiB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GiB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

fn format_unix_ms(value: u64) -> String {
    let seconds = value / 1000;
    let days = (seconds / 86_400) as i64;
    let seconds_of_day = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    let hour = seconds_of_day / 3600;
    let minute = (seconds_of_day % 3600) / 60;
    let second = seconds_of_day % 60;
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} UTC")
}

fn civil_from_days(days_since_epoch: i64) -> (i64, u32, u32) {
    let z = days_since_epoch + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let month_prime = (5 * doy + 2) / 153;
    let day = doy - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 {
        month_prime + 3
    } else {
        month_prime - 9
    };
    let year = if month <= 2 { year + 1 } else { year };
    (year, month as u32, day as u32)
}
