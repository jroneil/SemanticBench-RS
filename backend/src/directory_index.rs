//! Persistent directory indexes for SemanticBench-RS.
//!
//! The persisted index is a local, file-based bundle. It stores the source
//! document catalog, passages and provenance once, semantic embeddings in a
//! compact binary file, and BM25 postings in a compact JSON form. A manifest
//! records all compatibility inputs and file integrity checks. A `current.json`
//! pointer selects one immutable generation, which lets a failed replacement
//! leave the previous valid index untouched.
use crate::{
    bm25,
    chunking::{
        DirectoryChunkConfig, DirectoryPassageConfig, TailBalancingConfig,
        CHUNKING_ALGORITHM_VERSION, PASSAGE_TRANSFORM_VERSION,
    },
    context::{
        ChannelContextConfig, ContextEnrichmentConfig, ContextPolicy, CONTEXT_BUDGET_POLICY,
    },
    hybrid,
    incremental::{
        plan_document_changes, DocumentCatalog, DocumentChangeAction, IncrementalPlan,
        IndexOperation,
    },
    progress::StartupProgress,
    search::{self, ChunkConfig, Corpus, Passage, PassageMetadata},
    source::{self, DirectoryLoad, SourceInclusion},
    Embedder, Result, MODEL, REVISION,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env, fmt, fs, io,
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    str::FromStr,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

pub const DIRECTORY_INDEX_SCHEMA_VERSION: u32 = 3;
pub const LEGACY_DIRECTORY_INDEX_SCHEMA_VERSION: u32 = 2;
pub const DIRECTORY_SEMANTIC_FORMAT_VERSION: u32 = 2;
pub const EMBEDDING_FILE_FORMAT_VERSION: u32 = 1;
pub const INDEX_FILE_NAMES: [&str; 5] = [
    "documents.json",
    "passages.json",
    "bm25.json",
    "embeddings.bin",
    "document_catalog.json",
];
pub const CURRENT_FILE: &str = "current.json";
pub const MANIFEST_FILE: &str = "manifest.json";
pub const BUILD_LOCK_FILE: &str = ".build.lock";
pub const BUILD_TEMP_PREFIX: &str = ".build-";
pub const GENERATION_PREFIX: &str = "gen-";
const CURRENT_TEMP_PREFIX: &str = "current.tmp-";
const LOCK_STALE_SECONDS: u64 = 6 * 60 * 60;

const DOCUMENTS_FILE: &str = "documents.json";
const PASSAGES_FILE: &str = "passages.json";
const BM25_FILE: &str = "bm25.json";
const EMBEDDINGS_FILE: &str = "embeddings.bin";
const DOCUMENT_CATALOG_FILE: &str = "document_catalog.json";
const EMBEDDINGS_MAGIC: [u8; 8] = *b"SBRDEMB1";
const EMBEDDING_DIMENSIONS: usize = 384;
const EMBEDDING_POOLING: &str = "mean";
const EMBEDDING_NORMALIZATION: &str = "l2";
const SOURCE_MODE: &str = "directory";

fn invalid(message: impl Into<String>) -> Box<dyn std::error::Error + Send + Sync> {
    io::Error::new(io::ErrorKind::InvalidData, message.into()).into()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DirectoryIndexMode {
    #[default]
    Auto,
    Rebuild,
    Incremental,
    CacheOnly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IndexInitializationMode {
    Built,
    Loaded,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum IndexCompatibilityStatus {
    Compatible,
    Missing,
    Stale,
    Incompatible,
    ForcedRebuild,
    InvalidCache,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IndexValidationStatus {
    Valid,
    Invalid,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndexLifecycle {
    pub initialization_mode: IndexInitializationMode,
    pub compatibility: IndexCompatibilityStatus,
    pub validation: IndexValidationStatus,
    pub index_id: Option<String>,
    pub build_timestamp_unix_ms: Option<u64>,
    pub initialization_ms: f64,
    pub disk_footprint_bytes: Option<u64>,
    pub schema_version: Option<u32>,
}

impl fmt::Display for IndexInitializationMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Built => "built",
            Self::Loaded => "loaded",
        })
    }
}

impl fmt::Display for IndexCompatibilityStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Compatible => "compatible",
            Self::Missing => "missing",
            Self::Stale => "stale",
            Self::Incompatible => "incompatible",
            Self::ForcedRebuild => "forced-rebuild",
            Self::InvalidCache => "invalid-cache",
        })
    }
}

impl fmt::Display for IndexValidationStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Valid => "valid",
            Self::Invalid => "invalid",
        })
    }
}

impl IndexLifecycle {
    pub fn synthetic(initialization_ms: f64, disk_footprint_bytes: Option<u64>) -> Self {
        Self {
            initialization_mode: IndexInitializationMode::Loaded,
            compatibility: IndexCompatibilityStatus::Compatible,
            validation: IndexValidationStatus::Valid,
            index_id: None,
            build_timestamp_unix_ms: None,
            initialization_ms,
            disk_footprint_bytes,
            schema_version: Some(1),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DirectoryInitializationTimings {
    pub cache_lookup_ms: f64,
    pub previous_index_load_ms: f64,
    pub change_planning_ms: f64,
    pub cache_load: Option<CacheLoadTimings>,
    pub model_load_ms: f64,
    pub passage_generation_ms: f64,
    pub embedding_generation_ms: f64,
    pub embedding_reuse_ms: f64,
    pub semantic_index_assembly_ms: f64,
    pub bm25_index_construction_ms: f64,
    pub hybrid_construction_ms: f64,
    pub serialization_ms: f64,
    pub candidate_validation_ms: f64,
    pub publication_ms: f64,
    pub persistence_ms: f64,
    pub total_ms: f64,
}

pub struct DirectoryInitialization {
    pub model: Embedder,
    pub semantic: search::Index,
    pub bm25: bm25::Index,
    pub hybrid: hybrid::HybridIndex,
    pub chunking: DirectoryChunkConfig,
    pub tail_balancing: TailBalancingConfig,
    pub context_enrichment: ContextEnrichmentConfig,
    pub context_budget_policy: String,
    pub lifecycle: IndexLifecycle,
    pub last_operation: Option<IndexOperation>,
    pub timings: DirectoryInitializationTimings,
    pub diagnostics: Vec<String>,
}

impl FromStr for DirectoryIndexMode {
    type Err = String;

    fn from_str(value: &str) -> std::result::Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "rebuild" => Ok(Self::Rebuild),
            "incremental" => Ok(Self::Incremental),
            "cache-only" => Ok(Self::CacheOnly),
            _ => Err(
                "DIRECTORY_INDEX_MODE must be 'auto', 'rebuild', 'incremental' or 'cache-only'"
                    .to_owned(),
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectoryIndexSettings {
    pub directory: PathBuf,
    pub mode: DirectoryIndexMode,
}

impl DirectoryIndexSettings {
    pub fn default_directory() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("indexes/directory")
    }

    pub fn from_env() -> Result<Self> {
        let current_dir = env::current_dir().map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("cannot resolve current directory: {error}"),
            )
        })?;
        Self::from_lookup(|key| env::var(key).ok(), &current_dir)
    }

    pub fn from_lookup<F>(lookup: F, current_dir: &Path) -> Result<Self>
    where
        F: Fn(&str) -> Option<String>,
    {
        let directory = match lookup("DIRECTORY_INDEX_DIR") {
            None => Self::default_directory(),
            Some(value) => {
                let value = value.trim();
                if value.is_empty() {
                    return Err(invalid("DIRECTORY_INDEX_DIR must not be empty"));
                }
                let path = PathBuf::from(value);
                if path.is_absolute() {
                    path
                } else {
                    current_dir.join(path)
                }
            }
        };
        let mode = match lookup("DIRECTORY_INDEX_MODE") {
            None => DirectoryIndexMode::Auto,
            Some(value) => value.parse().map_err(invalid)?,
        };
        Ok(Self { directory, mode })
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceIdentity {
    pub mode: String,
    pub dataset_id: String,
    pub fingerprint: String,
    pub document_count: usize,
    pub source_bytes: usize,
    pub inclusion: SourceInclusion,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelIdentity {
    pub id: String,
    pub revision: String,
    pub tokenizer: String,
    pub dimensions: usize,
    pub pooling: String,
    pub normalization: String,
    pub max_sequence_tokens: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bm25Identity {
    pub format_version: u32,
    pub tokenizer: String,
    pub parameters: bm25::Parameters,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndexCompatibility {
    pub schema_version: u32,
    pub semantic_format_version: u32,
    pub source: SourceIdentity,
    pub model: ModelIdentity,
    pub chunking: DirectoryChunkConfig,
    pub chunking_algorithm: String,
    pub tail_balancing: TailBalancingConfig,
    pub context_enrichment: ContextEnrichmentConfig,
    pub passage_transform_version: String,
    pub bm25: Bm25Identity,
}

impl IndexCompatibility {
    pub fn directory(loaded: &DirectoryLoad, chunking: DirectoryChunkConfig) -> Self {
        Self::directory_configured(
            loaded,
            &DirectoryPassageConfig {
                chunking,
                ..DirectoryPassageConfig::default()
            },
        )
    }

    pub fn directory_configured(loaded: &DirectoryLoad, config: &DirectoryPassageConfig) -> Self {
        Self {
            schema_version: DIRECTORY_INDEX_SCHEMA_VERSION,
            semantic_format_version: DIRECTORY_SEMANTIC_FORMAT_VERSION,
            source: SourceIdentity {
                mode: SOURCE_MODE.to_owned(),
                dataset_id: loaded.corpus.dataset_id.clone(),
                fingerprint: loaded.fingerprint.clone(),
                document_count: loaded.corpus.documents.len(),
                source_bytes: loaded.source_bytes,
                inclusion: loaded.inclusion.clone(),
            },
            model: ModelIdentity {
                id: MODEL.to_owned(),
                revision: REVISION.to_owned(),
                tokenizer: format!("{MODEL}@{REVISION}/tokenizer.json"),
                dimensions: EMBEDDING_DIMENSIONS,
                pooling: EMBEDDING_POOLING.to_owned(),
                normalization: EMBEDDING_NORMALIZATION.to_owned(),
                max_sequence_tokens: crate::chunking::MODEL_MAX_TOKENS,
            },
            chunking: config.chunking,
            chunking_algorithm: CHUNKING_ALGORITHM_VERSION.to_owned(),
            tail_balancing: config.tail_balancing,
            context_enrichment: config.context_enrichment,
            passage_transform_version: PASSAGE_TRANSFORM_VERSION.to_owned(),
            bm25: Bm25Identity {
                format_version: 1,
                tokenizer: bm25::TOKENIZER.to_owned(),
                parameters: bm25::Parameters::default(),
            },
        }
    }

    pub fn index_id(&self) -> String {
        index_id(self)
    }
}

pub fn index_id(compatibility: &IndexCompatibility) -> String {
    let bytes = serde_json::to_vec(compatibility).expect("index compatibility is serializable");
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndexCounts {
    pub documents: usize,
    pub passages: usize,
    pub source_bytes: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileRecord {
    pub file: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BundleFiles {
    pub documents: FileRecord,
    pub passages: FileRecord,
    pub bm25: FileRecord,
    pub embeddings: FileRecord,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document_catalog: Option<FileRecord>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectoryIndexManifest {
    pub schema_version: u32,
    pub index_id: String,
    pub build_timestamp_unix_ms: u64,
    pub compatibility: IndexCompatibility,
    pub counts: IndexCounts,
    pub files: BundleFiles,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_operation: Option<IndexOperation>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CurrentPointer {
    index_id: String,
    generation: String,
    manifest_sha256: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct CacheLoadTimings {
    pub pointer_ms: f64,
    pub manifest_ms: f64,
    pub file_integrity_ms: f64,
    pub decode_ms: f64,
    pub total_ms: f64,
}

#[derive(Debug)]
pub struct LoadedDirectoryIndex {
    pub semantic: search::Index,
    pub bm25: bm25::Index,
    pub manifest: DirectoryIndexManifest,
    pub document_catalog: Option<DocumentCatalog>,
    pub generation: String,
    pub disk_footprint_bytes: u64,
    pub timings: CacheLoadTimings,
}

#[derive(Debug)]
#[allow(clippy::large_enum_variant)]
pub enum CacheLookup {
    Loaded(LoadedDirectoryIndex),
    Missing,
    Invalid(String),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StoredPassage {
    document_id: String,
    title: String,
    passage_id: String,
    ordinal: usize,
    text: String,
    metadata: Option<PassageMetadata>,
}

impl From<&Passage> for StoredPassage {
    fn from(passage: &Passage) -> Self {
        Self {
            document_id: passage.document_id.clone(),
            title: passage.title.clone(),
            passage_id: passage.passage_id.clone(),
            ordinal: passage.ordinal,
            text: passage.text.clone(),
            metadata: passage.metadata.clone(),
        }
    }
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or(0)
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

struct BuildLock {
    path: PathBuf,
}

impl BuildLock {
    fn acquire(entry_root: &Path) -> Result<Self> {
        fs::create_dir_all(entry_root)?;
        let path = entry_root.join(BUILD_LOCK_FILE);
        for attempt in 0..2 {
            match fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(mut file) => {
                    write!(file, "{}\n{}\n", std::process::id(), unix_ms())?;
                    file.flush()?;
                    return Ok(Self { path });
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists && attempt == 0 => {
                    if lock_is_stale(&path) {
                        let _ = fs::remove_file(&path);
                        continue;
                    }
                    let owner = fs::read_to_string(&path).unwrap_or_default();
                    let owner = owner.lines().take(2).collect::<Vec<_>>().join(" ");
                    return Err(invalid(format!(
                        "another directory index build is in progress{}",
                        if owner.is_empty() {
                            String::new()
                        } else {
                            format!(" ({owner})")
                        }
                    )));
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    return Err(invalid("another directory index build is in progress"));
                }
                Err(error) => return Err(error.into()),
            }
        }
        Err(invalid("could not acquire the directory index build lock"))
    }
}

impl Drop for BuildLock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn lock_is_stale(path: &Path) -> bool {
    if let Ok(text) = fs::read_to_string(path) {
        if let Some(pid) = text
            .lines()
            .next()
            .and_then(|value| value.trim().parse::<u32>().ok())
        {
            if let Some(alive) = pid_is_alive(pid) {
                return !alive;
            }
        }
    }
    fs::metadata(path)
        .ok()
        .and_then(|metadata| metadata.modified().ok())
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_some_and(|age| age.as_secs() > LOCK_STALE_SECONDS)
}

#[cfg(target_os = "linux")]
fn pid_is_alive(pid: u32) -> Option<bool> {
    Some(Path::new("/proc").join(pid.to_string()).exists())
}

#[cfg(not(target_os = "linux"))]
fn pid_is_alive(_pid: u32) -> Option<bool> {
    None
}

fn cleanup_abandoned_artifacts(entry_root: &Path) -> Result<()> {
    for entry in fs::read_dir(entry_root)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.starts_with(BUILD_TEMP_PREFIX) && !name.starts_with(CURRENT_TEMP_PREFIX) {
            continue;
        }
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

fn replace_file_atomically(source: &Path, target: &Path) -> io::Result<()> {
    #[cfg(windows)]
    if target.exists() {
        fs::remove_file(target)?;
    }
    fs::rename(source, target)
}

fn write_current_pointer(entry_root: &Path, pointer: &CurrentPointer) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(pointer)?;
    let temp = entry_root.join(format!(
        "{CURRENT_TEMP_PREFIX}{}-{}",
        std::process::id(),
        unix_ms()
    ));
    fs::write(&temp, &bytes)?;
    replace_file_atomically(&temp, &entry_root.join(CURRENT_FILE))?;
    Ok(())
}

fn cleanup_old_generations(entry_root: &Path, keep: &str) -> Result<()> {
    for entry in fs::read_dir(entry_root)? {
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name == keep || !name.starts_with(GENERATION_PREFIX) || !entry.file_type()?.is_dir() {
            continue;
        }
        if let Err(error) = fs::remove_dir_all(entry.path()) {
            eprintln!("warning: could not remove old directory index generation '{name}': {error}");
        }
    }
    Ok(())
}

fn safe_component(value: &str) -> bool {
    !value.is_empty() && value != "." && value != ".." && !value.contains(['/', '\\'])
}

fn file_record(path: &Path, name: &str) -> Result<FileRecord> {
    let bytes = fs::read(path)?;
    Ok(FileRecord {
        file: name.to_owned(),
        bytes: bytes.len() as u64,
        sha256: sha256_hex(&bytes),
    })
}

fn write_embeddings(path: &Path, passages: &[Passage], dimensions: usize) -> Result<()> {
    let mut writer = BufWriter::new(fs::File::create(path)?);
    writer.write_all(&EMBEDDINGS_MAGIC)?;
    writer.write_all(&EMBEDDING_FILE_FORMAT_VERSION.to_le_bytes())?;
    writer.write_all(&(dimensions as u32).to_le_bytes())?;
    writer.write_all(&(passages.len() as u64).to_le_bytes())?;
    for passage in passages {
        if passage.embedding.len() != dimensions
            || passage.embedding.iter().any(|value| !value.is_finite())
        {
            return Err(invalid(
                "passage embedding has invalid dimensions or values",
            ));
        }
        for value in &passage.embedding {
            writer.write_all(&value.to_le_bytes())?;
        }
    }
    writer.flush()?;
    Ok(())
}

fn read_embeddings(
    bytes: &[u8],
    expected_count: usize,
    dimensions: usize,
) -> Result<Vec<Vec<f32>>> {
    const HEADER: usize = 8 + 4 + 4 + 8;
    if bytes.len() < HEADER
        || bytes[..8] != EMBEDDINGS_MAGIC
        || u32::from_le_bytes(bytes[8..12].try_into().expect("version bytes"))
            != EMBEDDING_FILE_FORMAT_VERSION
    {
        return Err(invalid("malformed embeddings file header"));
    }
    let file_dimensions = u32::from_le_bytes(bytes[12..16].try_into().expect("dimension bytes"));
    let file_count = u64::from_le_bytes(bytes[16..24].try_into().expect("count bytes"));
    if file_dimensions as usize != dimensions
        || file_count != expected_count as u64
        || expected_count == 0
    {
        return Err(invalid(
            "embeddings file dimensions or passage count mismatch",
        ));
    }
    let values = expected_count
        .checked_mul(dimensions)
        .filter(|count| *count > 0)
        .ok_or_else(|| invalid("invalid embeddings dimensions"))?;
    let expected_bytes = HEADER
        .checked_add(
            values
                .checked_mul(4)
                .ok_or_else(|| invalid("embeddings file too large"))?,
        )
        .ok_or_else(|| invalid("embeddings file too large"))?;
    if bytes.len() != expected_bytes {
        return Err(invalid("embeddings file is truncated or has extra bytes"));
    }
    let data = &bytes[HEADER..];
    let mut embeddings = Vec::with_capacity(expected_count);
    let mut offset = 0usize;
    for _ in 0..expected_count {
        let mut embedding = Vec::with_capacity(dimensions);
        let mut norm = 0.0f64;
        for _ in 0..dimensions {
            let value = f32::from_le_bytes(data[offset..offset + 4].try_into().expect("f32 bytes"));
            offset += 4;
            if !value.is_finite() {
                return Err(invalid("embeddings file contains a non-finite value"));
            }
            norm += f64::from(value) * f64::from(value);
            embedding.push(value);
        }
        if (norm.sqrt() - 1.0).abs() > 1e-5 {
            return Err(invalid("embeddings file contains a non-normalized vector"));
        }
        embeddings.push(embedding);
    }
    Ok(embeddings)
}

fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (index, byte) in text.bytes().enumerate() {
        if byte == b'\n' {
            starts.push(index + 1);
        }
    }
    starts
}

fn corpus_source_bytes(corpus: &Corpus) -> usize {
    corpus
        .documents
        .iter()
        .map(|document| {
            document
                .metadata
                .as_ref()
                .map_or(document.text.len(), |metadata| metadata.size_bytes)
        })
        .sum()
}

fn validate_stored_passages(
    corpus: &Corpus,
    stored: &[StoredPassage],
    embeddings: Vec<Vec<f32>>,
    compatibility: &IndexCompatibility,
) -> Result<Vec<Passage>> {
    if stored.len() != embeddings.len() {
        return Err(invalid("passage and embedding counts do not match"));
    }
    let mut documents = BTreeMap::new();
    let mut starts = BTreeMap::new();
    for document in &corpus.documents {
        if document.metadata.is_none() {
            return Err(invalid("directory document is missing source metadata"));
        }
        documents.insert(document.id.as_str(), document);
        starts.insert(document.id.as_str(), line_starts(&document.text));
    }
    let mut next_ordinal: BTreeMap<String, usize> = BTreeMap::new();
    let mut passages = Vec::with_capacity(stored.len());
    for (stored, embedding) in stored.iter().zip(embeddings) {
        if stored.document_id.is_empty()
            || stored.title.is_empty()
            || stored.passage_id.is_empty()
            || stored.text.is_empty()
        {
            return Err(invalid("stored passage has empty required fields"));
        }
        let document = documents
            .get(stored.document_id.as_str())
            .ok_or_else(|| invalid("stored passage references an unknown document"))?;
        let document_metadata = document
            .metadata
            .as_ref()
            .ok_or_else(|| invalid("directory document is missing source metadata"))?;
        if stored.title != document.title {
            return Err(invalid("stored passage title does not match its document"));
        }
        let metadata = stored
            .metadata
            .as_ref()
            .ok_or_else(|| invalid("directory passage is missing provenance metadata"))?;
        if metadata.relative_path != document_metadata.relative_path {
            return Err(invalid("passage relative path does not match its document"));
        }
        if metadata.chunking_strategy != compatibility.chunking.strategy {
            return Err(invalid(
                "passage chunking strategy does not match the index",
            ));
        }
        if metadata.token_count == 0 || metadata.token_count > compatibility.chunking.max_tokens {
            return Err(invalid(
                "passage token count is outside the configured budget",
            ));
        }
        if metadata.tail_balanced && !compatibility.tail_balancing.enabled {
            return Err(invalid(
                "persisted passage is tail-balanced but tail balancing is disabled",
            ));
        }
        let context_enabled = compatibility.context_enrichment.is_enabled();
        if context_enabled != metadata.context.is_some() {
            return Err(invalid(
                "persisted context metadata does not match the compatibility configuration",
            ));
        }
        if let Some(context) = &metadata.context {
            validate_channel_context(
                "semantic",
                compatibility.context_enrichment.semantic,
                &context.semantic_prefix,
                &metadata.semantic_input,
                context.semantic_prefix_tokens,
                context.semantic_content_tokens,
                context.semantic_input_tokens,
                context.semantic_truncated,
                context.semantic_omitted,
                &stored.text,
                metadata.token_count,
                crate::chunking::MAX_PASSAGE_TOKENS,
                crate::chunking::MODEL_MAX_TOKENS,
            )?;
            validate_channel_context(
                "BM25",
                compatibility.context_enrichment.bm25,
                &context.bm25_prefix,
                &metadata.bm25_input,
                context.bm25_prefix_tokens,
                context.bm25_content_tokens,
                0,
                context.bm25_truncated,
                context.bm25_omitted,
                &stored.text,
                metadata.token_count,
                usize::MAX,
                usize::MAX,
            )?;
            let bm25_input = metadata.bm25_input.as_deref().unwrap_or(&stored.text);
            if context.bm25_terms != bm25::tokenize(bm25_input).len() {
                return Err(invalid(
                    "persisted BM25 term count does not match its retrieval input",
                ));
            }
        } else if metadata.semantic_input.is_some() || metadata.bm25_input.is_some() {
            return Err(invalid(
                "persisted retrieval input exists without context metadata",
            ));
        }
        match (&metadata.section_heading, metadata.heading_path.is_empty()) {
            (Some(heading), false) if metadata.heading_path.last() == Some(heading) => {}
            (None, true) => {}
            _ => return Err(invalid("passage heading and heading path disagree")),
        }
        let expected_ordinal = next_ordinal.entry(stored.document_id.clone()).or_insert(0);
        if stored.ordinal != *expected_ordinal
            || stored.passage_id != format!("{}:{}", stored.document_id, stored.ordinal)
        {
            return Err(invalid("passage identifier or ordering is inconsistent"));
        }
        *expected_ordinal += 1;
        let starts = starts
            .get(stored.document_id.as_str())
            .ok_or_else(|| invalid("passage references an unknown document"))?;
        let max_line = starts
            .len()
            .saturating_sub(usize::from(document.text.ends_with('\n')));
        if metadata.line_start == 0
            || metadata.line_end < metadata.line_start
            || metadata.line_end > max_line
        {
            return Err(invalid("passage line range is outside its source document"));
        }
        let start_byte = starts[metadata.line_start - 1];
        let end_byte = starts
            .get(metadata.line_end)
            .copied()
            .unwrap_or(document.text.len());
        if !document.text[start_byte..end_byte].contains(&stored.text) {
            return Err(invalid(
                "passage text is not contained in its source line range",
            ));
        }
        if embedding.len() != compatibility.model.dimensions {
            return Err(invalid("passage embedding has the wrong dimension"));
        }
        passages.push(Passage {
            document_id: stored.document_id.clone(),
            title: stored.title.clone(),
            passage_id: stored.passage_id.clone(),
            ordinal: stored.ordinal,
            text: stored.text.clone(),
            embedding,
            metadata: stored.metadata.clone(),
        });
    }
    Ok(passages)
}

#[allow(clippy::too_many_arguments)]
fn validate_channel_context(
    label: &str,
    config: ChannelContextConfig,
    prefix: &Option<String>,
    input: &Option<String>,
    prefix_tokens: usize,
    content_tokens: usize,
    input_tokens: usize,
    truncated: bool,
    omitted: bool,
    source: &str,
    source_tokens: usize,
    maximum_content_tokens: usize,
    maximum_input_tokens: usize,
) -> Result<()> {
    if config.policy == ContextPolicy::None {
        if prefix.is_some()
            || input.is_some()
            || prefix_tokens != 0
            || truncated
            || omitted
            || content_tokens != source_tokens
        {
            return Err(invalid(format!(
                "persisted {label} context metadata is inconsistent with a disabled channel"
            )));
        }
        return Ok(());
    }
    if prefix.is_some() == omitted || input.is_some() != prefix.is_some() {
        return Err(invalid(format!(
            "persisted {label} context prefix and omission flags disagree"
        )));
    }
    if prefix_tokens > config.max_tokens {
        return Err(invalid(format!(
            "persisted {label} context exceeds its token budget"
        )));
    }
    if let Some(prefix) = prefix {
        let input = input
            .as_deref()
            .ok_or_else(|| invalid(format!("persisted {label} input is missing")))?;
        if !input.starts_with(prefix) || &input[prefix.len()..] != source {
            return Err(invalid(format!(
                "persisted {label} input does not preserve the source passage"
            )));
        }
        if prefix_tokens == 0 || content_tokens > maximum_content_tokens {
            return Err(invalid(format!(
                "persisted {label} content token budget is invalid"
            )));
        }
        if input_tokens > maximum_input_tokens {
            return Err(invalid(format!(
                "persisted {label} input token budget is invalid"
            )));
        }
    } else if prefix_tokens != 0 || content_tokens != source_tokens {
        return Err(invalid(format!(
            "persisted omitted {label} context has an invalid token count"
        )));
    }
    Ok(())
}

fn read_file_record(
    generation_dir: &Path,
    record: &FileRecord,
    expected_name: &str,
) -> Result<Vec<u8>> {
    if record.file != expected_name || !safe_component(&record.file) {
        return Err(invalid("index manifest names an invalid bundle file"));
    }
    let path = generation_dir.join(expected_name);
    let bytes = fs::read(&path)?;
    if bytes.len() as u64 != record.bytes {
        return Err(invalid(format!(
            "persisted index file '{expected_name}' has an unexpected size"
        )));
    }
    if sha256_hex(&bytes) != record.sha256 {
        return Err(invalid(format!(
            "persisted index file '{expected_name}' failed its SHA-256 check"
        )));
    }
    Ok(bytes)
}

fn read_current_pointer(entry_root: &Path) -> Result<(CurrentPointer, usize)> {
    let path = entry_root.join(CURRENT_FILE);
    let bytes = fs::read(&path)?;
    let pointer: CurrentPointer = serde_json::from_slice(&bytes)?;
    if !safe_component(&pointer.generation) || !pointer.generation.starts_with(GENERATION_PREFIX) {
        return Err(invalid("current index pointer names an invalid generation"));
    }
    if pointer.manifest_sha256.len() != 64
        || !pointer
            .manifest_sha256
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        return Err(invalid(
            "current index pointer has an invalid manifest digest",
        ));
    }
    if pointer.index_id.is_empty()
        || !pointer
            .index_id
            .chars()
            .all(|character| character.is_ascii_hexdigit())
    {
        return Err(invalid(
            "current index pointer has an invalid index identifier",
        ));
    }
    Ok((pointer, bytes.len()))
}

fn load_generation(
    generation_dir: &Path,
    generation: &str,
    expected: Option<&IndexCompatibility>,
    source_override: Option<&Corpus>,
    expected_manifest_sha256: Option<&str>,
) -> Result<LoadedDirectoryIndex> {
    let total_start = Instant::now();
    let manifest_start = Instant::now();
    let manifest_bytes = fs::read(generation_dir.join(MANIFEST_FILE))?;
    let manifest_sha256 = sha256_hex(&manifest_bytes);
    if let Some(expected_manifest_sha256) = expected_manifest_sha256 {
        if manifest_sha256 != expected_manifest_sha256 {
            return Err(invalid(
                "index manifest digest does not match the current pointer",
            ));
        }
    }
    let manifest: DirectoryIndexManifest = serde_json::from_slice(&manifest_bytes)?;
    if !matches!(
        manifest.schema_version,
        LEGACY_DIRECTORY_INDEX_SCHEMA_VERSION | DIRECTORY_INDEX_SCHEMA_VERSION
    ) || manifest.compatibility.schema_version != manifest.schema_version
        || manifest.compatibility.semantic_format_version != DIRECTORY_SEMANTIC_FORMAT_VERSION
        || manifest.compatibility.source.mode != SOURCE_MODE
        || manifest.index_id != index_id(&manifest.compatibility)
    {
        return Err(invalid(
            "index manifest identity or format version is invalid",
        ));
    }
    if manifest.schema_version == LEGACY_DIRECTORY_INDEX_SCHEMA_VERSION
        && (manifest.files.document_catalog.is_some() || manifest.build_operation.is_some())
    {
        return Err(invalid(
            "legacy schema-2 manifest contains schema-3 metadata",
        ));
    }
    if manifest.schema_version == DIRECTORY_INDEX_SCHEMA_VERSION
        && (manifest.files.document_catalog.is_none() || manifest.build_operation.is_none())
    {
        return Err(invalid(
            "schema-3 manifest is missing its document catalog or build operation",
        ));
    }
    if let Some(expected) = expected {
        let differences = compatibility_differences(expected, &manifest.compatibility);
        if !differences.is_empty() {
            return Err(invalid(format!(
                "cached directory index is incompatible: {}",
                differences.join(", ")
            )));
        }
    }
    if manifest.counts.documents != manifest.compatibility.source.document_count
        || manifest.counts.source_bytes != manifest.compatibility.source.source_bytes
    {
        return Err(invalid(
            "index manifest counts disagree with its source identity",
        ));
    }
    let manifest_ms = manifest_start.elapsed().as_secs_f64() * 1000.0;

    let integrity_start = Instant::now();
    let documents_bytes =
        read_file_record(generation_dir, &manifest.files.documents, DOCUMENTS_FILE)?;
    let passages_bytes = read_file_record(generation_dir, &manifest.files.passages, PASSAGES_FILE)?;
    let bm25_bytes = read_file_record(generation_dir, &manifest.files.bm25, BM25_FILE)?;
    let embeddings_bytes =
        read_file_record(generation_dir, &manifest.files.embeddings, EMBEDDINGS_FILE)?;
    let document_catalog_bytes = match &manifest.files.document_catalog {
        Some(record) => Some(read_file_record(
            generation_dir,
            record,
            DOCUMENT_CATALOG_FILE,
        )?),
        None => None,
    };
    let file_integrity_ms = integrity_start.elapsed().as_secs_f64() * 1000.0;

    let decode_start = Instant::now();
    let parsed_corpus = if source_override.is_none() || expected.is_none() {
        let corpus: Corpus = serde_json::from_slice(&documents_bytes)?;
        search::validate_corpus(&corpus)?;
        let fingerprint =
            source::source_fingerprint(&corpus, &manifest.compatibility.source.inclusion);
        if fingerprint != manifest.compatibility.source.fingerprint
            || corpus.documents.len() != manifest.compatibility.source.document_count
            || corpus_source_bytes(&corpus) != manifest.compatibility.source.source_bytes
        {
            return Err(invalid(
                "persisted source documents do not match the manifest source fingerprint",
            ));
        }
        Some(corpus)
    } else {
        None
    };
    let validation_corpus = parsed_corpus
        .as_ref()
        .or(source_override)
        .ok_or_else(|| invalid("no source corpus available for index validation"))?;
    if validation_corpus.documents.len() != manifest.counts.documents
        || validation_corpus.dataset_id != manifest.compatibility.source.dataset_id
        || corpus_source_bytes(validation_corpus) != manifest.counts.source_bytes
    {
        return Err(invalid(
            "persisted index source counts do not match the current source",
        ));
    }

    let stored_passages: Vec<StoredPassage> = serde_json::from_slice(&passages_bytes)?;
    if stored_passages.len() != manifest.counts.passages {
        return Err(invalid(
            "persisted passage count does not match the manifest",
        ));
    }
    let bm25_persisted: bm25::PersistedIndex = serde_json::from_slice(&bm25_bytes)?;
    if bm25_persisted.format_version != manifest.compatibility.bm25.format_version
        || bm25_persisted.tokenizer != manifest.compatibility.bm25.tokenizer
        || bm25_persisted.parameters != manifest.compatibility.bm25.parameters
        || bm25_persisted.document_count != manifest.counts.documents
        || bm25_persisted.lengths.len() != manifest.counts.passages
    {
        return Err(invalid(
            "persisted BM25 index is incompatible with the manifest",
        ));
    }
    let embeddings = read_embeddings(
        &embeddings_bytes,
        stored_passages.len(),
        manifest.compatibility.model.dimensions,
    )?;
    let passages = validate_stored_passages(
        validation_corpus,
        &stored_passages,
        embeddings,
        &manifest.compatibility,
    )?;
    let document_catalog = match &document_catalog_bytes {
        Some(bytes) => {
            let catalog: DocumentCatalog = serde_json::from_slice(bytes)?;
            catalog.validate(validation_corpus, &passages)?;
            Some(catalog)
        }
        None => None,
    };
    let semantic = search::Index {
        format_version: manifest.compatibility.semantic_format_version,
        dataset_id: manifest.compatibility.source.dataset_id.clone(),
        fingerprint: manifest.compatibility.source.fingerprint.clone(),
        model: manifest.compatibility.model.id.clone(),
        revision: manifest.compatibility.model.revision.clone(),
        dimensions: manifest.compatibility.model.dimensions,
        chunking: ChunkConfig {
            max_tokens: manifest.compatibility.chunking.max_tokens,
            overlap: manifest.compatibility.chunking.overlap,
        },
        document_count: validation_corpus.documents.len(),
        passages,
    };
    let bm25 = bm25::Index::from_persisted(
        bm25_persisted,
        manifest.compatibility.source.dataset_id.clone(),
        manifest.compatibility.source.fingerprint.clone(),
        validation_corpus.documents.len(),
        &semantic.passages,
    )?;
    if semantic.passages.len() != bm25.passages.len()
        || semantic
            .passages
            .iter()
            .zip(&bm25.passages)
            .any(|(semantic, bm25)| {
                semantic.document_id != bm25.document_id
                    || semantic.passage_id != bm25.passage_id
                    || semantic.text != bm25.text
            })
    {
        return Err(invalid(
            "persisted semantic and BM25 passage catalogs disagree",
        ));
    }
    let decode_ms = decode_start.elapsed().as_secs_f64() * 1000.0;
    let disk_footprint_bytes = manifest_bytes.len() as u64
        + documents_bytes.len() as u64
        + passages_bytes.len() as u64
        + bm25_bytes.len() as u64
        + embeddings_bytes.len() as u64
        + document_catalog_bytes
            .as_ref()
            .map(|bytes| bytes.len() as u64)
            .unwrap_or(0);
    Ok(LoadedDirectoryIndex {
        semantic,
        bm25,
        manifest,
        document_catalog,
        generation: generation.to_owned(),
        disk_footprint_bytes,
        timings: CacheLoadTimings {
            pointer_ms: 0.0,
            manifest_ms,
            file_integrity_ms,
            decode_ms,
            total_ms: total_start.elapsed().as_secs_f64() * 1000.0,
        },
    })
}

pub fn load_cache_entry(
    entry_root: &Path,
    expected: Option<&IndexCompatibility>,
    source_override: Option<&Corpus>,
) -> Result<LoadedDirectoryIndex> {
    let pointer_start = Instant::now();
    let (pointer, pointer_bytes) = read_current_pointer(entry_root)?;
    let pointer_ms = pointer_start.elapsed().as_secs_f64() * 1000.0;
    if let Some(expected) = expected {
        if pointer.index_id != expected.index_id() {
            return Err(invalid(
                "cache entry index identifier does not match the current source",
            ));
        }
    }
    let generation_dir = entry_root.join(&pointer.generation);
    if !generation_dir.is_dir() {
        return Err(invalid("current index generation directory is missing"));
    }
    let mut loaded = load_generation(
        &generation_dir,
        &pointer.generation,
        expected,
        source_override,
        Some(&pointer.manifest_sha256),
    )?;
    if loaded.manifest.index_id != pointer.index_id {
        return Err(invalid("index manifest does not match the current pointer"));
    }
    loaded.timings.pointer_ms = pointer_ms;
    loaded.timings.total_ms += pointer_ms;
    loaded.disk_footprint_bytes += pointer_bytes as u64;
    Ok(loaded)
}

pub fn cache_lookup(
    entry_root: &Path,
    expected: &IndexCompatibility,
    source_override: &Corpus,
) -> CacheLookup {
    if !entry_root.exists() {
        return CacheLookup::Missing;
    }
    if !entry_root.is_dir() {
        return CacheLookup::Invalid("cache entry path is not a directory".to_owned());
    }
    if !entry_root.join(CURRENT_FILE).is_file() {
        let has_artifacts = match fs::read_dir(entry_root) {
            Ok(entries) => entries
                .filter_map(|entry| entry.ok())
                .any(|entry| entry.file_name().to_string_lossy() != BUILD_LOCK_FILE),
            Err(error) => {
                return CacheLookup::Invalid(format!("cannot inspect cache entry: {error}"))
            }
        };
        if has_artifacts {
            return CacheLookup::Invalid("cached index has no current pointer".to_owned());
        }
        return CacheLookup::Missing;
    }
    match load_cache_entry(entry_root, Some(expected), Some(source_override)) {
        Ok(loaded) => CacheLookup::Loaded(loaded),
        Err(error) => CacheLookup::Invalid(error.to_string()),
    }
}

struct PublishedGeneration {
    generation: String,
    build_timestamp_unix_ms: u64,
    disk_footprint_bytes: u64,
    serialization_ms: f64,
    candidate_validation_ms: f64,
    publication_ms: f64,
}

fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let mut writer = BufWriter::new(fs::File::create(path)?);
    serde_json::to_writer(&mut writer, value)?;
    writer.flush()?;
    Ok(())
}

fn write_generation_files(
    temp_dir: &Path,
    loaded: &DirectoryLoad,
    compatibility: &IndexCompatibility,
    semantic: &search::Index,
    bm25: &bm25::Index,
    operation: &IndexOperation,
) -> Result<(DirectoryIndexManifest, Vec<u8>)> {
    write_json(&temp_dir.join(DOCUMENTS_FILE), &loaded.corpus)?;
    let stored_passages: Vec<StoredPassage> =
        semantic.passages.iter().map(StoredPassage::from).collect();
    write_json(&temp_dir.join(PASSAGES_FILE), &stored_passages)?;
    write_json(&temp_dir.join(BM25_FILE), &bm25.persisted())?;
    write_embeddings(
        &temp_dir.join(EMBEDDINGS_FILE),
        &semantic.passages,
        compatibility.model.dimensions,
    )?;
    let catalog = DocumentCatalog::from_corpus_and_passages(&loaded.corpus, &semantic.passages)?;
    write_json(&temp_dir.join(DOCUMENT_CATALOG_FILE), &catalog)?;
    let files = BundleFiles {
        documents: file_record(&temp_dir.join(DOCUMENTS_FILE), DOCUMENTS_FILE)?,
        passages: file_record(&temp_dir.join(PASSAGES_FILE), PASSAGES_FILE)?,
        bm25: file_record(&temp_dir.join(BM25_FILE), BM25_FILE)?,
        embeddings: file_record(&temp_dir.join(EMBEDDINGS_FILE), EMBEDDINGS_FILE)?,
        document_catalog: Some(file_record(
            &temp_dir.join(DOCUMENT_CATALOG_FILE),
            DOCUMENT_CATALOG_FILE,
        )?),
    };
    let manifest = DirectoryIndexManifest {
        schema_version: DIRECTORY_INDEX_SCHEMA_VERSION,
        index_id: compatibility.index_id(),
        build_timestamp_unix_ms: unix_ms(),
        compatibility: compatibility.clone(),
        counts: IndexCounts {
            documents: loaded.corpus.documents.len(),
            passages: semantic.passages.len(),
            source_bytes: loaded.source_bytes,
        },
        files,
        build_operation: Some(operation.clone()),
    };
    let manifest_bytes = serde_json::to_vec_pretty(&manifest)?;
    fs::write(temp_dir.join(MANIFEST_FILE), &manifest_bytes)?;
    Ok((manifest, manifest_bytes))
}

fn publish_generation(
    entry_root: &Path,
    loaded: &DirectoryLoad,
    compatibility: &IndexCompatibility,
    semantic: &search::Index,
    bm25: &bm25::Index,
    operation: &IndexOperation,
) -> Result<PublishedGeneration> {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id();
    let generation = format!("{GENERATION_PREFIX}{nonce}-{pid}");
    let temp_name = format!("{BUILD_TEMP_PREFIX}{nonce}-{pid}");
    let temp_dir = entry_root.join(&temp_name);
    fs::create_dir_all(&temp_dir)?;
    let serialization_start = Instant::now();
    let (manifest, manifest_bytes) =
        match write_generation_files(&temp_dir, loaded, compatibility, semantic, bm25, operation) {
            Ok(value) => value,
            Err(error) => {
                let _ = fs::remove_dir_all(&temp_dir);
                return Err(error);
            }
        };
    let serialization_ms = serialization_start.elapsed().as_secs_f64() * 1000.0;
    let validation_start = Instant::now();
    if let Err(error) = load_generation(&temp_dir, &generation, Some(compatibility), None, None) {
        let _ = fs::remove_dir_all(&temp_dir);
        return Err(error);
    }
    let candidate_validation_ms = validation_start.elapsed().as_secs_f64() * 1000.0;
    let publication_start = Instant::now();
    // Re-read the live source immediately before publication. The candidate
    // was built from the earlier validated snapshot; a changed source makes
    // the candidate unpublishable and leaves the previous current pointer
    // untouched.
    if let Err(error) = source::validate_source_snapshot(loaded) {
        let _ = fs::remove_dir_all(&temp_dir);
        return Err(error);
    }
    let generation_path = entry_root.join(&generation);
    if let Err(error) = fs::rename(&temp_dir, &generation_path) {
        let _ = fs::remove_dir_all(&temp_dir);
        return Err(error.into());
    }
    let pointer = CurrentPointer {
        index_id: manifest.index_id.clone(),
        generation: generation.clone(),
        manifest_sha256: sha256_hex(&manifest_bytes),
    };
    if let Err(error) = write_current_pointer(entry_root, &pointer) {
        let _ = fs::remove_dir_all(&generation_path);
        return Err(error);
    }
    let pointer_bytes = fs::metadata(entry_root.join(CURRENT_FILE))?.len();
    let disk_footprint_bytes = manifest_bytes.len() as u64
        + manifest.files.documents.bytes
        + manifest.files.passages.bytes
        + manifest.files.bm25.bytes
        + manifest.files.embeddings.bytes
        + manifest
            .files
            .document_catalog
            .as_ref()
            .map(|record| record.bytes)
            .unwrap_or(0)
        + pointer_bytes;
    if let Err(error) = cleanup_old_generations(entry_root, &generation) {
        eprintln!("warning: could not clean old directory index generations: {error}");
    }
    let publication_ms = publication_start.elapsed().as_secs_f64() * 1000.0;
    Ok(PublishedGeneration {
        generation,
        build_timestamp_unix_ms: manifest.build_timestamp_unix_ms,
        disk_footprint_bytes,
        serialization_ms,
        candidate_validation_ms,
        publication_ms,
    })
}

fn finish_loaded(
    loaded_index: LoadedDirectoryIndex,
    index_id: &str,
    config: DirectoryPassageConfig,
    mut timings: DirectoryInitializationTimings,
    diagnostics: Vec<String>,
    total_start: Instant,
    progress: &StartupProgress,
) -> Result<DirectoryInitialization> {
    progress.stage("loading embedding model");
    let model_start = Instant::now();
    let model = Embedder::load()?;
    timings.model_load_ms = model_start.elapsed().as_secs_f64() * 1000.0;
    progress.update("loading embedding model", 1, 1, None);
    let LoadedDirectoryIndex {
        semantic,
        bm25,
        manifest,
        disk_footprint_bytes,
        timings: cache_timings,
        ..
    } = loaded_index;
    let hybrid_start = Instant::now();
    let hybrid = hybrid::HybridIndex::build(&semantic);
    let hybrid_construction_ms = hybrid_start.elapsed().as_secs_f64() * 1000.0;
    timings.hybrid_construction_ms = hybrid_construction_ms;
    let lifecycle = IndexLifecycle {
        initialization_mode: IndexInitializationMode::Loaded,
        compatibility: IndexCompatibilityStatus::Compatible,
        validation: IndexValidationStatus::Valid,
        index_id: Some(index_id.to_owned()),
        build_timestamp_unix_ms: Some(manifest.build_timestamp_unix_ms),
        initialization_ms: cache_timings.total_ms + hybrid_construction_ms,
        disk_footprint_bytes: Some(disk_footprint_bytes),
        schema_version: Some(manifest.schema_version),
    };
    let last_operation = manifest.build_operation.clone();
    timings.cache_load = Some(cache_timings);
    timings.total_ms = total_start.elapsed().as_secs_f64() * 1000.0;
    Ok(DirectoryInitialization {
        model,
        semantic,
        bm25,
        hybrid,
        chunking: config.chunking,
        tail_balancing: config.tail_balancing,
        context_enrichment: config.context_enrichment,
        context_budget_policy: CONTEXT_BUDGET_POLICY.to_owned(),
        lifecycle,
        last_operation,
        timings,
        diagnostics,
    })
}

/// Load one legacy schema-2 index that is identical to the current source and
/// configuration except for the schema version. The returned lifecycle
/// reports schema 2 explicitly; it is never treated as an incremental
/// candidate because it has no document catalog.
fn legacy_cache_lookup(
    settings: &DirectoryIndexSettings,
    expected: &IndexCompatibility,
) -> Option<LoadedDirectoryIndex> {
    let Ok(entries) = fs::read_dir(&settings.directory) else {
        return None;
    };
    let mut candidates = Vec::new();
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if validate_cache_id(&name).is_err() {
            continue;
        }
        let Ok((pointer, manifest)) = read_current_manifest(&entry.path()) else {
            continue;
        };
        if pointer.index_id != name
            || manifest.schema_version != LEGACY_DIRECTORY_INDEX_SCHEMA_VERSION
            || manifest.compatibility.source.dataset_id != expected.source.dataset_id
        {
            continue;
        }
        let differences = compatibility_differences(expected, &manifest.compatibility);
        if differences.iter().map(String::as_str).collect::<Vec<_>>()
            == vec!["index schema version"]
        {
            candidates.push((manifest.build_timestamp_unix_ms, name));
        }
    }
    candidates.sort_by_key(|item| std::cmp::Reverse(item.1.clone()));
    candidates.sort_by_key(|item| std::cmp::Reverse(item.0));
    for (_, name) in candidates {
        if let Ok(loaded) = load_cache_entry(&settings.directory.join(&name), None, None) {
            if loaded.manifest.schema_version == LEGACY_DIRECTORY_INDEX_SCHEMA_VERSION {
                return Some(loaded);
            }
        }
    }
    None
}

/// Find the most recent schema-3 index whose model, tokenizer, chunking,
/// tail-balancing, context, BM25 and format identities match the current
/// expected configuration, allowing only source identity differences.
#[derive(Debug)]
pub enum IncrementalCandidateOutcome {
    Found(Box<LoadedDirectoryIndex>),
    Missing,
    Invalid { index_id: String, reason: String },
}

/// Find the most recent schema-3 index whose non-source compatibility
/// matches, returning a distinct invalid outcome when a candidate exists but
/// cannot pass integrity validation. This lets the lifecycle report a corrupt
/// previous index instead of disguising it as a missing configuration.
pub fn find_incremental_candidate_outcome(
    settings: &DirectoryIndexSettings,
    expected: &IndexCompatibility,
) -> IncrementalCandidateOutcome {
    let Ok(entries) = fs::read_dir(&settings.directory) else {
        return IncrementalCandidateOutcome::Missing;
    };
    let mut candidates = Vec::new();
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if validate_cache_id(&name).is_err() {
            continue;
        }
        let Ok((pointer, manifest)) = read_current_manifest(&entry.path()) else {
            continue;
        };
        if pointer.index_id != name
            || manifest.schema_version != DIRECTORY_INDEX_SCHEMA_VERSION
            || manifest.compatibility.source.dataset_id != expected.source.dataset_id
        {
            continue;
        }
        let differences = compatibility_differences(expected, &manifest.compatibility);
        let only_source_differences = differences.iter().all(|difference| {
            matches!(
                difference.as_str(),
                "source fingerprint" | "document count" | "source byte count"
            )
        });
        if only_source_differences && manifest.files.document_catalog.is_some() {
            candidates.push((manifest.build_timestamp_unix_ms, name));
        }
    }
    candidates.sort_by_key(|item| std::cmp::Reverse(item.1.clone()));
    candidates.sort_by_key(|item| std::cmp::Reverse(item.0));
    let mut last_invalid: Option<(String, String)> = None;
    for (_, name) in candidates {
        match load_cache_entry(&settings.directory.join(&name), None, None) {
            Ok(loaded)
                if loaded.manifest.schema_version == DIRECTORY_INDEX_SCHEMA_VERSION
                    && loaded.document_catalog.is_some() =>
            {
                return IncrementalCandidateOutcome::Found(Box::new(loaded));
            }
            Ok(_) => {
                last_invalid = Some((
                    name,
                    "candidate did not contain schema-3 document metadata".to_owned(),
                ));
            }
            Err(error) => {
                last_invalid = Some((name, error.to_string()));
            }
        }
    }
    if let Some((index_id, reason)) = last_invalid {
        IncrementalCandidateOutcome::Invalid { index_id, reason }
    } else {
        IncrementalCandidateOutcome::Missing
    }
}

pub fn find_incremental_candidate(
    settings: &DirectoryIndexSettings,
    expected: &IndexCompatibility,
) -> Option<LoadedDirectoryIndex> {
    match find_incremental_candidate_outcome(settings, expected) {
        IncrementalCandidateOutcome::Found(loaded) => Some(*loaded),
        IncrementalCandidateOutcome::Missing | IncrementalCandidateOutcome::Invalid { .. } => None,
    }
}

/// Load the best previous index for a read-only plan: the exact current
/// schema-3 index if present, otherwise a same-source legacy schema-2 index,
/// otherwise the most recent reusable schema-3 candidate. This never loads the
/// embedding model and never publishes an index.
pub fn load_planning_previous(
    settings: &DirectoryIndexSettings,
    expected: &IndexCompatibility,
    current_source: &Corpus,
) -> Option<LoadedDirectoryIndex> {
    let entry_root = settings.directory.join(expected.index_id());
    if let CacheLookup::Loaded(index) = cache_lookup(&entry_root, expected, current_source) {
        return Some(index);
    }
    if let Some(legacy) = legacy_cache_lookup(settings, expected) {
        return Some(legacy);
    }
    find_incremental_candidate(settings, expected)
}

/// Build the deterministic document-level plan for a previous schema-3 index.
/// This does not load the embedding model.
pub fn plan_incremental_update(
    current: &Corpus,
    previous: &LoadedDirectoryIndex,
    expected: &IndexCompatibility,
) -> Result<IncrementalPlan> {
    let previous_compatibility = &previous.manifest.compatibility;
    let differences = compatibility_differences(expected, previous_compatibility);
    let non_source: Vec<&str> = differences
        .iter()
        .filter(|difference| {
            !matches!(
                difference.as_str(),
                "source fingerprint" | "document count" | "source byte count"
            )
        })
        .map(String::as_str)
        .collect();
    let previous_index_id = Some(previous.manifest.index_id.clone());
    let previous_source = Some(previous_compatibility.source.fingerprint.clone());
    if previous.manifest.schema_version != DIRECTORY_INDEX_SCHEMA_VERSION {
        return Ok(IncrementalPlan::fallback(
            previous_index_id,
            previous_source,
            expected.source.fingerprint.clone(),
            "previous index schema does not support incremental metadata",
            previous.manifest.counts.documents,
            current.documents.len(),
            previous.semantic.passages.len(),
        ));
    }
    if previous.document_catalog.is_none() {
        return Ok(IncrementalPlan::fallback(
            previous_index_id,
            previous_source,
            expected.source.fingerprint.clone(),
            "previous index has no document catalog",
            previous.manifest.counts.documents,
            current.documents.len(),
            previous.semantic.passages.len(),
        ));
    }
    if !non_source.is_empty() {
        return Ok(IncrementalPlan::fallback(
            previous_index_id,
            previous_source,
            expected.source.fingerprint.clone(),
            format!(
                "previous processing configuration is incompatible: {}",
                non_source.join(", ")
            ),
            previous.manifest.counts.documents,
            current.documents.len(),
            previous.semantic.passages.len(),
        ));
    }
    let catalog = previous
        .document_catalog
        .as_ref()
        .expect("catalog presence was checked");
    let document_plan = plan_document_changes(current, catalog)?;
    Ok(IncrementalPlan::from_document_plan(
        previous_index_id,
        previous_source,
        expected.source.fingerprint.clone(),
        document_plan,
        Some(catalog.document_preparation_version.clone()),
        previous_compatibility.source.fingerprint == expected.source.fingerprint,
    ))
}

struct IncrementalContext {
    previous: LoadedDirectoryIndex,
    plan: IncrementalPlan,
    previous_index_id: String,
    previous_source_fingerprint: String,
}

struct IncrementalBuildStats {
    passages_reused: usize,
    passages_generated: usize,
    embeddings_reused: usize,
    previous_passages: usize,
    passage_generation_ms: f64,
    embedding_reuse_ms: f64,
}

fn semantic_embedding_input(passage: &Passage) -> &str {
    passage
        .metadata
        .as_ref()
        .and_then(|metadata| metadata.semantic_input.as_deref())
        .unwrap_or(passage.text.as_str())
}

fn reusable_embedding(old: &Passage) -> bool {
    if old.embedding.len() != EMBEDDING_DIMENSIONS
        || old.embedding.iter().any(|value| !value.is_finite())
    {
        return false;
    }
    let norm = old
        .embedding
        .iter()
        .map(|value| value * value)
        .sum::<f32>()
        .sqrt();
    (norm - 1.0).abs() <= 1e-5
}

fn build_incremental_passages(
    current: &Corpus,
    previous: &LoadedDirectoryIndex,
    plan: &IncrementalPlan,
    config: &DirectoryPassageConfig,
    tokenizer: &tokenizers::Tokenizer,
) -> Result<(Vec<Passage>, IncrementalBuildStats)> {
    search::validate_corpus(current)?;
    config.validate()?;
    let context_tokenizer = crate::chunking::prepared_tokenizer(tokenizer)?;
    let previous_by_document: BTreeMap<&str, Vec<&Passage>> = {
        let mut map: BTreeMap<&str, Vec<&Passage>> = BTreeMap::new();
        for passage in &previous.semantic.passages {
            map.entry(passage.document_id.as_str())
                .or_default()
                .push(passage);
        }
        map
    };
    let actions: BTreeMap<&str, &DocumentChangeAction> = plan
        .actions
        .iter()
        .filter_map(|action| match action {
            DocumentChangeAction::Unchanged { document_id, .. } => {
                Some((document_id.as_str(), action))
            }
            DocumentChangeAction::Added { document_id, .. } => Some((document_id.as_str(), action)),
            DocumentChangeAction::Modified { document_id, .. } => {
                Some((document_id.as_str(), action))
            }
            DocumentChangeAction::Renamed {
                new_document_id, ..
            } => Some((new_document_id.as_str(), action)),
            DocumentChangeAction::Deleted { .. } => None,
        })
        .collect();
    let mut passages = Vec::new();
    let mut passages_reused = 0usize;
    let mut passages_generated = 0usize;
    let mut embeddings_reused = 0usize;
    let mut passage_generation_ms = 0.0;
    let mut embedding_reuse_ms = 0.0;
    for document in &current.documents {
        let action = actions
            .get(document.id.as_str())
            .ok_or("incremental plan has no action for a current document")?;
        match action {
            DocumentChangeAction::Unchanged { .. } => {
                let reuse_start = Instant::now();
                let old = previous_by_document
                    .get(document.id.as_str())
                    .ok_or("unchanged document has no previous passages")?;
                passages.extend(old.iter().map(|passage| (*passage).clone()));
                passages_reused += old.len();
                embeddings_reused += old.len();
                embedding_reuse_ms += reuse_start.elapsed().as_secs_f64() * 1000.0;
            }
            DocumentChangeAction::Modified { .. } | DocumentChangeAction::Added { .. } => {
                let start = Instant::now();
                let generated = search::directory_passages_for_document(
                    document,
                    config,
                    tokenizer,
                    &context_tokenizer,
                )?;
                passage_generation_ms += start.elapsed().as_secs_f64() * 1000.0;
                passages_generated += generated.len();
                passages.extend(generated);
            }
            DocumentChangeAction::Renamed {
                old_document_id, ..
            } => {
                let start = Instant::now();
                let mut generated = search::directory_passages_for_document(
                    document,
                    config,
                    tokenizer,
                    &context_tokenizer,
                )?;
                passage_generation_ms += start.elapsed().as_secs_f64() * 1000.0;
                let reuse_start = Instant::now();
                if let Some(old) = previous_by_document.get(old_document_id.as_str()) {
                    for (new_passage, old_passage) in generated.iter_mut().zip(old.iter()) {
                        if semantic_embedding_input(new_passage)
                            == semantic_embedding_input(old_passage)
                            && reusable_embedding(old_passage)
                        {
                            new_passage.embedding = old_passage.embedding.clone();
                            embeddings_reused += 1;
                        }
                    }
                }
                embedding_reuse_ms += reuse_start.elapsed().as_secs_f64() * 1000.0;
                passages_generated += generated.len();
                passages.extend(generated);
            }
            DocumentChangeAction::Deleted { .. } => {
                return Err("deleted document was not filtered out of the current corpus".into());
            }
        }
    }
    if passages.is_empty() {
        return Err(invalid(
            "incremental passage construction produced no passages",
        ));
    }
    Ok((
        passages,
        IncrementalBuildStats {
            passages_reused,
            passages_generated,
            embeddings_reused,
            previous_passages: previous.semantic.passages.len(),
            passage_generation_ms,
            embedding_reuse_ms,
        },
    ))
}

pub fn initialize_directory(
    loaded: &DirectoryLoad,
    chunking: DirectoryChunkConfig,
    settings: &DirectoryIndexSettings,
) -> Result<DirectoryInitialization> {
    initialize_directory_configured(
        loaded,
        DirectoryPassageConfig {
            chunking,
            ..DirectoryPassageConfig::default()
        },
        settings,
    )
}

pub fn initialize_directory_with_progress(
    loaded: &DirectoryLoad,
    chunking: DirectoryChunkConfig,
    settings: &DirectoryIndexSettings,
    progress: &StartupProgress,
) -> Result<DirectoryInitialization> {
    initialize_directory_configured_with_progress(
        loaded,
        DirectoryPassageConfig {
            chunking,
            ..DirectoryPassageConfig::default()
        },
        settings,
        progress,
    )
}

pub fn initialize_directory_configured(
    loaded: &DirectoryLoad,
    config: DirectoryPassageConfig,
    settings: &DirectoryIndexSettings,
) -> Result<DirectoryInitialization> {
    initialize_directory_configured_with_progress(
        loaded,
        config,
        settings,
        &StartupProgress::silent(),
    )
}

pub fn initialize_directory_configured_with_progress(
    loaded: &DirectoryLoad,
    config: DirectoryPassageConfig,
    settings: &DirectoryIndexSettings,
    progress: &StartupProgress,
) -> Result<DirectoryInitialization> {
    let total_start = Instant::now();
    config.validate()?;
    let compatibility = IndexCompatibility::directory_configured(loaded, &config);
    let index_id = compatibility.index_id();
    let entry_root = settings.directory.join(&index_id);
    if settings.mode == DirectoryIndexMode::Rebuild {
        progress.stage("rebuilding directory index");
    } else if entry_root.join(CURRENT_FILE).is_file() {
        progress.stage("loading persisted directory index");
    } else {
        progress.stage("checking for a compatible persisted directory index");
    }
    let mut timings = DirectoryInitializationTimings::default();
    let mut incremental_context: Option<IncrementalContext> = None;
    let mut full_previous_index_id: Option<String> = None;
    let mut full_previous_source_fingerprint: Option<String> = None;
    let mut full_fallback_reason: Option<String> = None;
    let mut current_index_invalid = false;
    let mut near_matches = Vec::new();

    let probe_start = Instant::now();
    let initial_lookup = if settings.mode == DirectoryIndexMode::Rebuild {
        None
    } else {
        Some(cache_lookup(&entry_root, &compatibility, &loaded.corpus))
    };
    timings.cache_lookup_ms = probe_start.elapsed().as_secs_f64() * 1000.0;

    let (mut build_status, mut diagnostics) = match initial_lookup {
        Some(CacheLookup::Loaded(index)) => {
            let load_ms = index.timings.total_ms;
            return finish_loaded(
                index,
                &index_id,
                config,
                timings,
                vec![format!(
                    "loaded compatible persisted directory index {index_id} in {load_ms:.1} ms"
                )],
                total_start,
                progress,
            );
        }
        Some(CacheLookup::Missing) => {
            // Schema-2 indexes remain readable. They are never used as
            // incremental reuse sources, but a same-source legacy index is a
            // valid persisted cache for normal startup and cache-only load.
            if let Some(legacy) = legacy_cache_lookup(settings, &compatibility) {
                let legacy_id = legacy.manifest.index_id.clone();
                let load_ms = legacy.timings.total_ms;
                return finish_loaded(
                    legacy,
                    &legacy_id,
                    config,
                    timings,
                    vec![format!(
                        "loaded legible legacy schema-2 persisted directory index {legacy_id} in {load_ms:.1} ms; a schema-3 rebuild or incremental update is required to enable document reuse"
                    )],
                    total_start,
                    progress,
                );
            }
            if settings.mode == DirectoryIndexMode::CacheOnly {
                let matches = find_near_matches(settings, &compatibility);
                let hint = if matches.is_empty() {
                    String::new()
                } else {
                    format!(
                        "; incompatible cached indexes: {}",
                        matches
                            .iter()
                            .take(3)
                            .map(|candidate| format!(
                                "{} ({})",
                                candidate.index_id,
                                candidate.differences.join(", ")
                            ))
                            .collect::<Vec<_>>()
                            .join("; ")
                    )
                };
                return Err(invalid(format!(
                    "no compatible persisted directory index was found for {index_id}{hint}; cache-only startup refuses to build"
                )));
            }
            (
                IndexCompatibilityStatus::Missing,
                vec![format!(
                    "no compatible persisted directory index was found; building {index_id}"
                )],
            )
        }
        Some(CacheLookup::Invalid(reason)) => {
            if settings.mode == DirectoryIndexMode::CacheOnly {
                return Err(invalid(format!(
                    "cached directory index is not usable ({reason}); cache-only startup refuses to build"
                )));
            }
            current_index_invalid = true;
            (
                IndexCompatibilityStatus::InvalidCache,
                vec![format!(
                    "rejected cached directory index ({reason}); building replacement {index_id}"
                )],
            )
        }
        None => (
            IndexCompatibilityStatus::ForcedRebuild,
            vec![format!("explicit rebuild requested; building {index_id}")],
        ),
    };

    let _build_lock = BuildLock::acquire(&entry_root)?;
    cleanup_abandoned_artifacts(&entry_root)?;

    if matches!(
        settings.mode,
        DirectoryIndexMode::Auto | DirectoryIndexMode::Incremental
    ) {
        let retry_start = Instant::now();
        let retry = cache_lookup(&entry_root, &compatibility, &loaded.corpus);
        timings.cache_lookup_ms += retry_start.elapsed().as_secs_f64() * 1000.0;
        match retry {
            CacheLookup::Loaded(index) => {
                let load_ms = index.timings.total_ms;
                return finish_loaded(
                    index,
                    &index_id,
                    config,
                    timings,
                    vec![format!(
                        "loaded compatible persisted directory index {index_id} in {load_ms:.1} ms after acquiring the build lock"
                    )],
                    total_start,
                    progress,
                );
            }
            CacheLookup::Invalid(reason) => {
                current_index_invalid = true;
                build_status = IndexCompatibilityStatus::InvalidCache;
                diagnostics.push(format!(
                    "cached directory index remained unusable ({reason}); building replacement"
                ));
            }
            CacheLookup::Missing => {}
        }
    }

    if build_status == IndexCompatibilityStatus::Missing {
        near_matches = find_near_matches(settings, &compatibility);
        if !near_matches.is_empty() {
            build_status = near_match_status(&near_matches);
            append_near_matches(&mut diagnostics, &near_matches);
        }
    }

    if settings.mode == DirectoryIndexMode::Incremental
        && build_status != IndexCompatibilityStatus::InvalidCache
    {
        let candidate_start = Instant::now();
        let candidate = find_incremental_candidate_outcome(settings, &compatibility);
        timings.previous_index_load_ms = candidate_start.elapsed().as_secs_f64() * 1000.0;
        match candidate {
            IncrementalCandidateOutcome::Found(previous) => {
                let previous = *previous;
                let previous_id = previous.manifest.index_id.clone();
                let previous_source = previous.manifest.compatibility.source.fingerprint.clone();
                let plan_start = Instant::now();
                let plan = plan_incremental_update(&loaded.corpus, &previous, &compatibility)?;
                timings.change_planning_ms = plan_start.elapsed().as_secs_f64() * 1000.0;
                if plan.compatible {
                    diagnostics.push(format!(
                        "incremental plan from {previous_id}: unchanged {}, added {}, modified {}, deleted {}, renamed {}; reusable embeddings {}",
                        plan.document_changes.unchanged,
                        plan.document_changes.added,
                        plan.document_changes.modified,
                        plan.document_changes.deleted,
                        plan.document_changes.renamed,
                        plan.reusable_embeddings
                    ));
                    incremental_context = Some(IncrementalContext {
                        previous,
                        plan,
                        previous_index_id: previous_id,
                        previous_source_fingerprint: previous_source,
                    });
                } else {
                    let reason = plan
                        .fallback_reason
                        .clone()
                        .unwrap_or_else(|| "incremental reuse was declined".to_owned());
                    diagnostics.push(format!("incremental reuse declined: {reason}"));
                    full_previous_index_id = Some(previous_id);
                    full_previous_source_fingerprint = Some(previous_source);
                    full_fallback_reason = Some(reason);
                }
            }
            IncrementalCandidateOutcome::Invalid { index_id, reason } => {
                diagnostics.push(format!(
                    "previous schema-3 index {index_id} is invalid ({reason}); rebuilding from the live source"
                ));
                build_status = IndexCompatibilityStatus::InvalidCache;
                full_previous_index_id = Some(index_id);
                full_fallback_reason = Some(format!(
                    "previous schema-3 index could not be used: {reason}"
                ));
            }
            IncrementalCandidateOutcome::Missing => {
                full_previous_index_id = near_matches
                    .first()
                    .map(|candidate| candidate.index_id.clone());
                full_fallback_reason = Some(
                    "no reusable schema-3 previous index with the current processing configuration was found"
                        .to_owned(),
                );
                diagnostics.push(
                    "incremental mode found no reusable schema-3 previous index; building a complete schema-3 index"
                        .to_owned(),
                );
            }
        }
    }

    if settings.mode == DirectoryIndexMode::Rebuild {
        full_fallback_reason = Some("explicit rebuild requested".to_owned());
    } else if settings.mode == DirectoryIndexMode::Incremental && current_index_invalid {
        full_fallback_reason =
            Some("current index was invalid; rebuilding from the live source".to_owned());
    } else if settings.mode == DirectoryIndexMode::Auto && full_previous_index_id.is_none() {
        full_previous_index_id = near_matches
            .first()
            .map(|candidate| candidate.index_id.clone());
    }

    progress.stage("loading embedding model");
    let model_start = Instant::now();
    let model = Embedder::load()?;
    timings.model_load_ms = model_start.elapsed().as_secs_f64() * 1000.0;
    progress.update("loading embedding model", 1, 1, None);
    let tokenizer = model.tokenizer();

    let mut passages;
    let mut incremental_stats: Option<IncrementalBuildStats> = None;
    if let Some(context) = &incremental_context {
        progress.stage("reusing and generating passages");
        let (built, stats) = build_incremental_passages(
            &loaded.corpus,
            &context.previous,
            &context.plan,
            &config,
            &tokenizer,
        )?;
        timings.passage_generation_ms = stats.passage_generation_ms;
        timings.embedding_reuse_ms = stats.embedding_reuse_ms;
        passages = built;
        incremental_stats = Some(stats);
        progress.stage("embedding generated passages");
        let embedding_start = Instant::now();
        search::embed_passages_missing_with_progress(&model, &mut passages, |completed, total| {
            progress.update("embedding generated passages", completed, total, None);
        })?;
        timings.embedding_generation_ms = embedding_start.elapsed().as_secs_f64() * 1000.0;
    } else {
        progress.stage("generating passages");
        let passage_start = Instant::now();
        passages = search::directory_passages_with_progress_configured(
            &loaded.corpus,
            &config,
            &tokenizer,
            |documents, total, passages| {
                progress.update(
                    "generating passages",
                    documents,
                    total,
                    Some(("passages", passages)),
                );
            },
        )?;
        timings.passage_generation_ms = passage_start.elapsed().as_secs_f64() * 1000.0;

        progress.stage("embedding passages");
        let embedding_start = Instant::now();
        search::embed_passages_with_progress(&model, &mut passages, |completed, total| {
            progress.update("embedding passages", completed, total, None);
        })?;
        timings.embedding_generation_ms = embedding_start.elapsed().as_secs_f64() * 1000.0;
    }

    let operation = if let Some(context) = &incremental_context {
        let stats = incremental_stats
            .as_ref()
            .expect("incremental passage statistics are present");
        diagnostics.push(format!(
            "incremental update from {}: reused {} passages and {} embeddings; generated {} passages and {} embeddings",
            context.previous_index_id,
            stats.passages_reused,
            stats.embeddings_reused,
            stats.passages_generated,
            passages.len().saturating_sub(stats.embeddings_reused)
        ));
        IndexOperation::incremental(
            loaded.corpus.documents.len(),
            context.plan.document_changes.clone(),
            passages.len(),
            stats.passages_reused,
            stats.passages_generated,
            stats
                .previous_passages
                .saturating_sub(stats.passages_reused),
            stats.previous_passages,
            stats.embeddings_reused,
            total_start.elapsed().as_secs_f64() * 1000.0,
            context.previous_index_id.clone(),
            context.previous_source_fingerprint.clone(),
            true,
        )
    } else {
        IndexOperation::full(
            loaded.corpus.documents.len(),
            passages.len(),
            passages.len(),
            total_start.elapsed().as_secs_f64() * 1000.0,
            full_previous_index_id.clone(),
            full_previous_source_fingerprint.clone(),
            full_fallback_reason.clone(),
            true,
        )
    };

    progress.stage("constructing semantic index");
    let assembly_start = Instant::now();
    let semantic = search::directory_index_from_passages_with_format(
        &loaded.corpus,
        loaded.fingerprint.clone(),
        config.chunking,
        passages,
        DIRECTORY_SEMANTIC_FORMAT_VERSION,
    )?;
    timings.semantic_index_assembly_ms = assembly_start.elapsed().as_secs_f64() * 1000.0;
    progress.update("constructing semantic index", 1, 1, None);

    progress.stage("constructing BM25 index");
    let bm25_start = Instant::now();
    let bm25 = bm25::Index::build_from_passages(
        &loaded.corpus.dataset_id,
        &loaded.fingerprint,
        loaded.corpus.documents.len(),
        &semantic.passages,
        bm25::Parameters::default(),
    )?;
    timings.bm25_index_construction_ms = bm25_start.elapsed().as_secs_f64() * 1000.0;
    progress.update("constructing BM25 index", 1, 1, None);

    let hybrid_start = Instant::now();
    let hybrid = hybrid::HybridIndex::build(&semantic);
    timings.hybrid_construction_ms = hybrid_start.elapsed().as_secs_f64() * 1000.0;

    progress.stage("validating and persisting directory index");
    let persistence_start = Instant::now();
    let published = publish_generation(
        &entry_root,
        loaded,
        &compatibility,
        &semantic,
        &bm25,
        &operation,
    )?;
    timings.serialization_ms = published.serialization_ms;
    timings.candidate_validation_ms = published.candidate_validation_ms;
    timings.publication_ms = published.publication_ms;
    timings.persistence_ms = persistence_start.elapsed().as_secs_f64() * 1000.0;
    progress.update(
        "validating and persisting directory index",
        1,
        1,
        Some(("bytes", published.disk_footprint_bytes as usize)),
    );

    let index_initialization_ms = timings.previous_index_load_ms
        + timings.change_planning_ms
        + timings.passage_generation_ms
        + timings.embedding_generation_ms
        + timings.semantic_index_assembly_ms
        + timings.bm25_index_construction_ms
        + timings.hybrid_construction_ms
        + timings.persistence_ms;
    let lifecycle = IndexLifecycle {
        initialization_mode: IndexInitializationMode::Built,
        compatibility: build_status,
        validation: IndexValidationStatus::Valid,
        index_id: Some(index_id.clone()),
        build_timestamp_unix_ms: Some(published.build_timestamp_unix_ms),
        initialization_ms: index_initialization_ms,
        disk_footprint_bytes: Some(published.disk_footprint_bytes),
        schema_version: Some(DIRECTORY_INDEX_SCHEMA_VERSION),
    };
    diagnostics.push(format!(
        "built directory index {index_id} generation {}",
        published.generation
    ));
    timings.total_ms = total_start.elapsed().as_secs_f64() * 1000.0;
    Ok(DirectoryInitialization {
        model,
        semantic,
        bm25,
        hybrid,
        chunking: config.chunking,
        tail_balancing: config.tail_balancing,
        context_enrichment: config.context_enrichment,
        context_budget_policy: CONTEXT_BUDGET_POLICY.to_owned(),
        lifecycle,
        last_operation: Some(operation),
        timings,
        diagnostics,
    })
}

fn compatibility_differences(
    expected: &IndexCompatibility,
    actual: &IndexCompatibility,
) -> Vec<String> {
    let mut differences = Vec::new();
    if expected.schema_version != actual.schema_version {
        differences.push("index schema version".to_owned());
    }
    if expected.semantic_format_version != actual.semantic_format_version {
        differences.push("semantic index format version".to_owned());
    }
    if expected.source.mode != actual.source.mode {
        differences.push("document source mode".to_owned());
    }
    if expected.source.dataset_id != actual.source.dataset_id {
        differences.push("dataset identity".to_owned());
    }
    if expected.source.fingerprint != actual.source.fingerprint {
        differences.push("source fingerprint".to_owned());
    }
    if expected.source.document_count != actual.source.document_count {
        differences.push("document count".to_owned());
    }
    if expected.source.source_bytes != actual.source.source_bytes {
        differences.push("source byte count".to_owned());
    }
    if expected.source.inclusion != actual.source.inclusion {
        differences.push("source inclusion rules".to_owned());
    }
    if expected.model.id != actual.model.id {
        differences.push("model identifier".to_owned());
    }
    if expected.model.revision != actual.model.revision {
        differences.push("model revision".to_owned());
    }
    if expected.model.tokenizer != actual.model.tokenizer {
        differences.push("tokenizer identity".to_owned());
    }
    if expected.model.dimensions != actual.model.dimensions {
        differences.push("embedding dimensions".to_owned());
    }
    if expected.model.pooling != actual.model.pooling {
        differences.push("embedding pooling".to_owned());
    }
    if expected.model.normalization != actual.model.normalization {
        differences.push("embedding normalization".to_owned());
    }
    if expected.model.max_sequence_tokens != actual.model.max_sequence_tokens {
        differences.push("model token window".to_owned());
    }
    if expected.chunking.strategy != actual.chunking.strategy {
        differences.push("chunking strategy".to_owned());
    }
    if expected.chunking.max_tokens != actual.chunking.max_tokens {
        differences.push("chunk token limit".to_owned());
    }
    if expected.chunking.overlap != actual.chunking.overlap {
        differences.push("chunk overlap".to_owned());
    }
    if expected.chunking_algorithm != actual.chunking_algorithm {
        differences.push("chunking algorithm version".to_owned());
    }
    if expected.tail_balancing != actual.tail_balancing {
        differences.push("tail balancing configuration".to_owned());
    }
    if expected.context_enrichment != actual.context_enrichment {
        differences.push("context enrichment configuration".to_owned());
    }
    if expected.passage_transform_version != actual.passage_transform_version {
        differences.push("passage transform version".to_owned());
    }
    if expected.bm25 != actual.bm25 {
        differences.push("BM25 configuration".to_owned());
    }
    differences
}

#[derive(Clone, Debug, Serialize)]
pub struct NearMatch {
    pub index_id: String,
    pub differences: Vec<String>,
}

fn read_current_manifest(entry_root: &Path) -> Result<(CurrentPointer, DirectoryIndexManifest)> {
    let (pointer, _) = read_current_pointer(entry_root)?;
    let generation_dir = entry_root.join(&pointer.generation);
    let manifest_bytes = fs::read(generation_dir.join(MANIFEST_FILE))?;
    if sha256_hex(&manifest_bytes) != pointer.manifest_sha256 {
        return Err(invalid(
            "index manifest digest does not match the current pointer",
        ));
    }
    let manifest: DirectoryIndexManifest = serde_json::from_slice(&manifest_bytes)?;
    if manifest.index_id != pointer.index_id
        || manifest.index_id != index_id(&manifest.compatibility)
        || !matches!(
            manifest.schema_version,
            LEGACY_DIRECTORY_INDEX_SCHEMA_VERSION | DIRECTORY_INDEX_SCHEMA_VERSION
        )
        || manifest.compatibility.schema_version != manifest.schema_version
    {
        return Err(invalid(
            "index manifest identity or format version is invalid",
        ));
    }
    Ok((pointer, manifest))
}

pub fn find_near_matches(
    settings: &DirectoryIndexSettings,
    expected: &IndexCompatibility,
) -> Vec<NearMatch> {
    let Ok(entries) = fs::read_dir(&settings.directory) else {
        return Vec::new();
    };
    let mut matches = Vec::new();
    for entry in entries.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if !file_type.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if name.len() != 64 || !name.chars().all(|character| character.is_ascii_hexdigit()) {
            continue;
        }
        let Ok((pointer, manifest)) = read_current_manifest(&entry.path()) else {
            continue;
        };
        if pointer.index_id != name
            || manifest.compatibility.source.dataset_id != expected.source.dataset_id
        {
            continue;
        }
        let differences = compatibility_differences(expected, &manifest.compatibility);
        if !differences.is_empty() {
            matches.push(NearMatch {
                index_id: name,
                differences,
            });
        }
    }
    matches.sort_by(|left, right| left.index_id.cmp(&right.index_id));
    matches
}

fn near_match_status(matches: &[NearMatch]) -> IndexCompatibilityStatus {
    let source_difference = |difference: &str| {
        matches!(
            difference,
            "source fingerprint"
                | "source inclusion rules"
                | "document count"
                | "source byte count"
        )
    };
    let has_source_difference = matches.iter().any(|candidate| {
        candidate
            .differences
            .iter()
            .any(|difference| source_difference(difference))
    });
    let has_processing_difference = matches.iter().any(|candidate| {
        candidate
            .differences
            .iter()
            .any(|difference| !source_difference(difference))
    });
    if has_processing_difference {
        IndexCompatibilityStatus::Incompatible
    } else if has_source_difference {
        IndexCompatibilityStatus::Stale
    } else {
        IndexCompatibilityStatus::Incompatible
    }
}

fn append_near_matches(diagnostics: &mut Vec<String>, matches: &[NearMatch]) {
    for candidate in matches.iter().take(5) {
        diagnostics.push(format!(
            "cached index {} is incompatible: {}",
            candidate.index_id,
            candidate.differences.join(", ")
        ));
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct IndexInspection {
    pub index_id: String,
    pub validation: String,
    pub compatibility: String,
    pub differences: Vec<String>,
    pub source_fingerprint: Option<String>,
    pub dataset_id: Option<String>,
    pub model: Option<String>,
    pub revision: Option<String>,
    pub chunking: Option<DirectoryChunkConfig>,
    pub tail_balancing: Option<TailBalancingConfig>,
    pub context_enrichment: Option<ContextEnrichmentConfig>,
    pub passage_transform_version: Option<String>,
    pub document_count: Option<usize>,
    pub passage_count: Option<usize>,
    pub build_timestamp_unix_ms: Option<u64>,
    pub schema_version: Option<u32>,
    pub has_document_catalog: bool,
    pub document_preparation_version: Option<String>,
    pub build_operation: Option<IndexOperation>,
    pub disk_footprint_bytes: Option<u64>,
    pub generation: Option<String>,
}

fn validate_cache_id(value: &str) -> Result<()> {
    if value.len() != 64 || !value.chars().all(|character| character.is_ascii_hexdigit()) {
        return Err(invalid(
            "index identifier must be a 64-character hexadecimal hash",
        ));
    }
    Ok(())
}

fn inspect_cache_entry(
    entry_root: &Path,
    index_id: &str,
    expected: Option<&IndexCompatibility>,
) -> IndexInspection {
    let (pointer, manifest_before) = match read_current_manifest(entry_root) {
        Ok((pointer, manifest)) => (Some(pointer), Some(manifest)),
        Err(_) => (None, None),
    };
    let full = load_cache_entry(entry_root, None, None);
    let validation = match &full {
        Ok(_) => "valid".to_owned(),
        Err(error) => format!("invalid: {error}"),
    };
    let manifest = full
        .as_ref()
        .ok()
        .map(|loaded| &loaded.manifest)
        .or(manifest_before.as_ref());
    let differences = match (expected, manifest) {
        (Some(expected), Some(manifest)) => {
            compatibility_differences(expected, &manifest.compatibility)
        }
        _ => Vec::new(),
    };
    let compatibility = if expected.is_none() {
        "not evaluated".to_owned()
    } else if manifest.is_none() {
        "unknown".to_owned()
    } else if differences.is_empty() {
        "compatible".to_owned()
    } else {
        "incompatible".to_owned()
    };
    let mut disk_footprint_bytes = full.as_ref().ok().map(|loaded| loaded.disk_footprint_bytes);
    if disk_footprint_bytes.is_none() {
        if let (Some(manifest), Some(pointer)) = (manifest, pointer.as_ref()) {
            let manifest_bytes =
                fs::metadata(entry_root.join(&pointer.generation).join(MANIFEST_FILE))
                    .ok()
                    .map(|metadata| metadata.len());
            let current_bytes = fs::metadata(entry_root.join(CURRENT_FILE))
                .ok()
                .map(|metadata| metadata.len());
            disk_footprint_bytes = manifest_bytes.map(|manifest_bytes| {
                manifest_bytes
                    + current_bytes.unwrap_or(0)
                    + manifest.files.documents.bytes
                    + manifest.files.passages.bytes
                    + manifest.files.bm25.bytes
                    + manifest.files.embeddings.bytes
            });
        }
    }
    IndexInspection {
        index_id: index_id.to_owned(),
        validation,
        compatibility,
        differences,
        source_fingerprint: manifest
            .map(|manifest| manifest.compatibility.source.fingerprint.clone()),
        dataset_id: manifest.map(|manifest| manifest.compatibility.source.dataset_id.clone()),
        model: manifest.map(|manifest| manifest.compatibility.model.id.clone()),
        revision: manifest.map(|manifest| manifest.compatibility.model.revision.clone()),
        chunking: manifest.map(|manifest| manifest.compatibility.chunking),
        tail_balancing: manifest.map(|manifest| manifest.compatibility.tail_balancing),
        context_enrichment: manifest.map(|manifest| manifest.compatibility.context_enrichment),
        passage_transform_version: manifest
            .map(|manifest| manifest.compatibility.passage_transform_version.clone()),
        document_count: manifest.map(|manifest| manifest.counts.documents),
        passage_count: manifest.map(|manifest| manifest.counts.passages),
        build_timestamp_unix_ms: manifest.map(|manifest| manifest.build_timestamp_unix_ms),
        schema_version: manifest.map(|manifest| manifest.schema_version),
        has_document_catalog: manifest
            .map(|manifest| manifest.files.document_catalog.is_some())
            .unwrap_or(false),
        document_preparation_version: full
            .as_ref()
            .ok()
            .and_then(|loaded| loaded.document_catalog.as_ref())
            .map(|catalog| catalog.document_preparation_version.clone()),
        build_operation: manifest.and_then(|manifest| manifest.build_operation.clone()),
        disk_footprint_bytes,
        generation: full
            .as_ref()
            .ok()
            .map(|loaded| loaded.generation.clone())
            .or_else(|| pointer.map(|pointer| pointer.generation)),
    }
}

pub fn inspect_cache(
    settings: &DirectoryIndexSettings,
    expected: Option<&IndexCompatibility>,
    filter: Option<&str>,
) -> Result<Vec<IndexInspection>> {
    if !settings.directory.exists() {
        return Ok(Vec::new());
    }
    let mut entries = Vec::new();
    for entry in fs::read_dir(&settings.directory)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        if validate_cache_id(&name).is_err() {
            continue;
        }
        if filter.is_some_and(|filter| filter != name) {
            continue;
        }
        entries.push(inspect_cache_entry(&entry.path(), &name, expected));
    }
    entries.sort_by(|left, right| left.index_id.cmp(&right.index_id));
    Ok(entries)
}

pub fn remove_cache_entry(settings: &DirectoryIndexSettings, index_id: &str) -> Result<()> {
    validate_cache_id(index_id)?;
    let entry = settings.directory.join(index_id);
    let metadata = fs::symlink_metadata(&entry).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("cached directory index {index_id} is not present: {error}"),
        )
    })?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(invalid("selected cache entry is not a directory index"));
    }
    let lock = entry.join(BUILD_LOCK_FILE);
    if lock.exists() && !lock_is_stale(&lock) {
        return Err(invalid(format!(
            "cached directory index {index_id} is currently being built"
        )));
    }
    let mut has_artifacts = false;
    for child in fs::read_dir(&entry)? {
        let child = child?;
        let name = child.file_name().to_string_lossy().to_string();
        if name == CURRENT_FILE
            || name == MANIFEST_FILE
            || name.starts_with(GENERATION_PREFIX)
            || name.starts_with(BUILD_TEMP_PREFIX)
            || name == BUILD_LOCK_FILE
        {
            has_artifacts = true;
            break;
        }
    }
    if !has_artifacts {
        return Err(invalid(
            "selected cache directory does not contain a directory index",
        ));
    }
    if let Ok((pointer, _)) = read_current_manifest(&entry) {
        if pointer.index_id != index_id {
            return Err(invalid(
                "selected cache entry identity does not match its directory",
            ));
        }
    }
    fs::remove_dir_all(entry)?;
    Ok(())
}
