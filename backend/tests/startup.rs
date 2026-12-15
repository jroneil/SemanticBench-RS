use std::{
    env,
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

fn free_port() -> u16 {
    TcpListener::bind(("127.0.0.1", 0))
        .expect("bind ephemeral port")
        .local_addr()
        .expect("local address")
        .port()
}

fn repository_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repository root")
        .to_owned()
}

fn base_command() -> Command {
    let repository = repository_root();
    let mut command = Command::new(env!("CARGO_BIN_EXE_semanticbench"));
    command.current_dir(&repository);
    for key in [
        "DOCUMENT_SOURCE",
        "DOCUMENT_ROOT",
        "DATASET_NAME",
        "DATASET_PATH",
        "SEMANTIC_INDEX_PATH",
        "BM25_INDEX_PATH",
        "DOCUMENT_EXCLUDE",
        "DOCUMENT_CHUNK_STRATEGY",
        "DOCUMENT_CHUNK_TOKENS",
        "DOCUMENT_CHUNK_OVERLAP",
        "DIRECTORY_INDEX_DIR",
        "DIRECTORY_INDEX_MODE",
        "HF_HOME",
        "HF_HUB_OFFLINE",
        "PORT",
        "LISTEN_ADDRESS",
    ] {
        command.env_remove(key);
    }
    command.env("HF_HUB_OFFLINE", "1");
    let repository_cache = repository.join("reference-python/.cache/huggingface");
    if repository_cache.is_dir() {
        command.env("HF_HOME", repository_cache);
    } else if let Some(cache) = env::var_os("HF_HOME") {
        command.env("HF_HOME", cache);
    }
    command
}

fn http_get(port: u16, path: &str) -> std::io::Result<String> {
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

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn demonstration_mode_starts_without_document_configuration(
) -> Result<(), Box<dyn std::error::Error>> {
    let port = free_port();
    let mut command = base_command();
    command
        .env("PORT", port.to_string())
        .env("LISTEN_ADDRESS", "127.0.0.1")
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let mut server = Server(command.spawn()?);
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        if let Some(status) = server.0.try_wait()? {
            let mut stderr = String::new();
            if let Some(mut pipe) = server.0.stderr.take() {
                pipe.read_to_string(&mut stderr)?;
            }
            return Err(format!("server exited early with {status}: {stderr}").into());
        }
        if let Ok(response) = http_get(port, "/api/health") {
            if response.contains("200 OK") && response.contains("\"status\":\"ok\"") {
                break;
            }
        }
        if Instant::now() >= deadline {
            return Err("timed out waiting for demonstration server".into());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    let health = http_get(port, "/api/health")?;
    assert!(health.contains("200 OK"), "{health}");
    assert!(health.contains("\"model_ready\":true"), "{health}");
    let info = http_get(port, "/api/info")?;
    assert!(info.contains("\"source_type\":\"synthetic\""), "{info}");
    assert!(
        info.contains("\"collection_name\":\"synthetic-manufacturing-v1\""),
        "{info}"
    );
    assert!(info.contains("\"document_count\":48"), "{info}");
    Ok(())
}

#[test]
fn directory_mode_requires_document_root_and_does_not_fall_back(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut command = base_command();
    command.env("DOCUMENT_SOURCE", "directory");
    let output = command.output()?;
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("DOCUMENT_ROOT is required"), "{stderr}");
    Ok(())
}

#[test]
fn missing_directory_fails_explicitly() -> Result<(), Box<dyn std::error::Error>> {
    let missing =
        std::env::temp_dir().join(format!("semanticbench-missing-docs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&missing);
    let mut command = base_command();
    command
        .env("DOCUMENT_SOURCE", "directory")
        .env("DOCUMENT_ROOT", &missing)
        .env("DATASET_NAME", "missing-docs");
    let output = command.output()?;
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("DOCUMENT_ROOT is inaccessible"), "{stderr}");
    Ok(())
}
