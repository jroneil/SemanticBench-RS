//! Document-level incremental indexing identity, change planning and
//! operation metadata.
//!
//! This module deliberately separates document identity from document
//! content identity. A document ID is derived from its normalized relative
//! path and therefore changes on rename; the content fingerprint is SHA-256
//! over the normalized source text and is independent of the path. This
//! allows the planner to report a rename separately from a modification while
//! retaining provenance for two documents that happen to contain identical
//! text.

use crate::{
    search::{Corpus, Document, Passage},
    Result,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};

pub const DOCUMENT_CATALOG_FORMAT_VERSION: u32 = 1;
pub const DOCUMENT_PREPARATION_VERSION: &str = "phase14-document-catalog-v1";

/// Cryptographic content identity for a source document.
///
/// The digest covers the same normalized `document.text` bytes used by the
/// collection-level Phase 12 source fingerprint. It is intentionally not the
/// historical FNV-1a `DocumentMetadata.content_hash`, which remains a stable
/// change detector and is preserved for historical compatibility.
pub fn document_content_sha256(document: &Document) -> String {
    format!("sha256:{:x}", Sha256::digest(document.text.as_bytes()))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentCatalogEntry {
    pub document_id: String,
    pub relative_path: String,
    pub title: String,
    pub filename: String,
    pub extension: String,
    pub size_bytes: usize,
    pub source_sha256: String,
    pub passage_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentCatalog {
    pub format_version: u32,
    pub document_preparation_version: String,
    pub documents: Vec<DocumentCatalogEntry>,
}

impl DocumentCatalog {
    /// Build the catalog from the current corpus and its already-constructed
    /// passages. The catalog stores no source or passage text.
    pub fn from_corpus_and_passages(corpus: &Corpus, passages: &[Passage]) -> Result<Self> {
        let mut passage_counts: BTreeMap<&str, usize> = BTreeMap::new();
        for passage in passages {
            *passage_counts
                .entry(passage.document_id.as_str())
                .or_insert(0) += 1;
        }
        let mut documents = Vec::with_capacity(corpus.documents.len());
        for document in &corpus.documents {
            let metadata = document
                .metadata
                .as_ref()
                .ok_or("directory document is missing source metadata")?;
            documents.push(DocumentCatalogEntry {
                document_id: document.id.clone(),
                relative_path: metadata.relative_path.clone(),
                title: document.title.clone(),
                filename: metadata.filename.clone(),
                extension: metadata.extension.clone(),
                size_bytes: metadata.size_bytes,
                source_sha256: document_content_sha256(document),
                passage_count: passage_counts
                    .get(document.id.as_str())
                    .copied()
                    .unwrap_or(0),
            });
        }
        Ok(Self {
            format_version: DOCUMENT_CATALOG_FORMAT_VERSION,
            document_preparation_version: DOCUMENT_PREPARATION_VERSION.to_owned(),
            documents,
        })
    }

    pub fn passage_counts(&self) -> BTreeMap<&str, usize> {
        self.documents
            .iter()
            .map(|document| (document.document_id.as_str(), document.passage_count))
            .collect()
    }

    pub fn total_passages(&self) -> usize {
        self.documents
            .iter()
            .map(|document| document.passage_count)
            .sum()
    }

    /// Validate the catalog against a corpus and semantic passage collection.
    pub fn validate(&self, corpus: &Corpus, passages: &[Passage]) -> Result<()> {
        if self.format_version != DOCUMENT_CATALOG_FORMAT_VERSION {
            return Err("document catalog format version is unsupported".into());
        }
        if self.document_preparation_version != DOCUMENT_PREPARATION_VERSION {
            return Err("document preparation version is unsupported".into());
        }
        if self.documents.len() != corpus.documents.len() {
            return Err("document catalog count does not match the source corpus".into());
        }
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for passage in passages {
            *counts.entry(passage.document_id.as_str()).or_insert(0) += 1;
        }
        let mut seen = BTreeSet::new();
        for (document, entry) in corpus.documents.iter().zip(&self.documents) {
            let metadata = document
                .metadata
                .as_ref()
                .ok_or("directory document is missing source metadata")?;
            if !seen.insert(entry.document_id.as_str()) {
                return Err("document catalog contains a duplicate document id".into());
            }
            if entry.document_id != document.id
                || entry.relative_path != metadata.relative_path
                || entry.title != document.title
                || entry.filename != metadata.filename
                || entry.extension != metadata.extension
                || entry.size_bytes != metadata.size_bytes
                || entry.source_sha256 != document_content_sha256(document)
            {
                return Err("document catalog entry does not match its source document".into());
            }
            if entry.passage_count != counts.get(entry.document_id.as_str()).copied().unwrap_or(0) {
                return Err(
                    "document catalog passage count does not match the passage collection".into(),
                );
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentChangeCounts {
    pub previous_documents: usize,
    pub current_documents: usize,
    pub unchanged: usize,
    pub added: usize,
    pub modified: usize,
    pub deleted: usize,
    pub renamed: usize,
    pub incompatible: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DocumentChangeAction {
    Unchanged {
        document_id: String,
        previous_passages: usize,
    },
    Added {
        document_id: String,
        source_sha256: String,
    },
    Modified {
        document_id: String,
        previous_source_sha256: String,
        current_source_sha256: String,
        previous_passages: usize,
        reasons: Vec<String>,
    },
    Deleted {
        document_id: String,
        source_sha256: String,
        previous_passages: usize,
    },
    Renamed {
        old_document_id: String,
        new_document_id: String,
        source_sha256: String,
        previous_passages: usize,
    },
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentChangePlan {
    pub counts: DocumentChangeCounts,
    pub actions: Vec<DocumentChangeAction>,
    pub previous_embeddings: usize,
    pub reusable_embeddings: usize,
    pub embeddings_to_remove: usize,
    pub reusable_passages: usize,
}

/// Classify the current corpus against a previous document catalog.
///
/// The action list is deterministic: current documents appear in corpus
/// order, followed by remaining deletions in previous catalog order. Rename
/// detection is deliberately conservative. A rename is recognized only when
/// the content SHA-256 occurs exactly once in both catalogs and the document
/// ID (which is path-derived) changed. If identical content appears under
/// more than one identity, the planner uses delete-and-add.
pub fn plan_document_changes(
    current: &Corpus,
    previous: &DocumentCatalog,
) -> Result<DocumentChangePlan> {
    let mut previous_by_id: BTreeMap<&str, &DocumentCatalogEntry> = BTreeMap::new();
    let mut previous_by_hash: BTreeMap<&str, Vec<&DocumentCatalogEntry>> = BTreeMap::new();
    for entry in &previous.documents {
        previous_by_id.insert(entry.document_id.as_str(), entry);
        previous_by_hash
            .entry(entry.source_sha256.as_str())
            .or_default()
            .push(entry);
    }
    let mut current_hashes: BTreeMap<String, usize> = BTreeMap::new();
    let mut current_entries: BTreeMap<&str, (&Document, String)> = BTreeMap::new();
    for document in &current.documents {
        let hash = document_content_sha256(document);
        *current_hashes.entry(hash.clone()).or_insert(0) += 1;
        current_entries.insert(document.id.as_str(), (document, hash));
    }
    let mut previous_hashes: BTreeMap<&str, usize> = BTreeMap::new();
    for entry in &previous.documents {
        *previous_hashes
            .entry(entry.source_sha256.as_str())
            .or_insert(0) += 1;
    }

    let mut actions = Vec::new();
    let mut consumed_previous: BTreeSet<&str> = BTreeSet::new();
    let mut counts = DocumentChangeCounts {
        previous_documents: previous.documents.len(),
        current_documents: current.documents.len(),
        ..DocumentChangeCounts::default()
    };
    for document in &current.documents {
        let metadata = document
            .metadata
            .as_ref()
            .ok_or("directory document is missing source metadata")?;
        let current_hash = current_entries
            .get(document.id.as_str())
            .map(|(_, hash)| hash.clone())
            .expect("current document was indexed");
        if let Some(entry) = previous_by_id.get(document.id.as_str()) {
            let mut reasons = Vec::new();
            if entry.source_sha256 != current_hash {
                reasons.push("source content".to_owned());
            }
            if entry.title != document.title {
                reasons.push("document title".to_owned());
            }
            if entry.relative_path != metadata.relative_path {
                reasons.push("relative path".to_owned());
            }
            if entry.size_bytes != metadata.size_bytes {
                reasons.push("source size".to_owned());
            }
            if reasons.is_empty() {
                counts.unchanged += 1;
                actions.push(DocumentChangeAction::Unchanged {
                    document_id: document.id.clone(),
                    previous_passages: entry.passage_count,
                });
            } else {
                counts.modified += 1;
                actions.push(DocumentChangeAction::Modified {
                    document_id: document.id.clone(),
                    previous_source_sha256: entry.source_sha256.clone(),
                    current_source_sha256: current_hash,
                    previous_passages: entry.passage_count,
                    reasons,
                });
            }
            continue;
        }

        // A rename is safe only when this content occurs once in each catalog.
        let unique_previous = previous_by_hash
            .get(current_hash.as_str())
            .filter(|entries| entries.len() == 1)
            .and_then(|entries| entries.first().copied())
            .filter(|entry| !current_entries.contains_key(entry.document_id.as_str()))
            .filter(|entry| previous_hashes.get(entry.source_sha256.as_str()) == Some(&1))
            .filter(|_| current_hashes.get(current_hash.as_str()) == Some(&1));
        if let Some(entry) = unique_previous {
            consumed_previous.insert(entry.document_id.as_str());
            counts.renamed += 1;
            actions.push(DocumentChangeAction::Renamed {
                old_document_id: entry.document_id.clone(),
                new_document_id: document.id.clone(),
                source_sha256: current_hash,
                previous_passages: entry.passage_count,
            });
        } else {
            counts.added += 1;
            actions.push(DocumentChangeAction::Added {
                document_id: document.id.clone(),
                source_sha256: current_hash,
            });
        }
    }

    for entry in &previous.documents {
        if current_entries.contains_key(entry.document_id.as_str())
            || consumed_previous.contains(entry.document_id.as_str())
        {
            continue;
        }
        counts.deleted += 1;
        actions.push(DocumentChangeAction::Deleted {
            document_id: entry.document_id.clone(),
            source_sha256: entry.source_sha256.clone(),
            previous_passages: entry.passage_count,
        });
    }

    let previous_embeddings = previous.total_passages();
    let reusable_embeddings: usize = actions
        .iter()
        .filter_map(|action| match action {
            DocumentChangeAction::Unchanged {
                previous_passages, ..
            } => Some(*previous_passages),
            _ => None,
        })
        .sum();
    Ok(DocumentChangePlan {
        counts,
        actions,
        previous_embeddings,
        reusable_embeddings,
        embeddings_to_remove: previous_embeddings.saturating_sub(reusable_embeddings),
        reusable_passages: reusable_embeddings,
    })
}

#[derive(Clone, Debug, Serialize)]
pub struct IncrementalPlan {
    pub previous_index_id: Option<String>,
    pub previous_source_fingerprint: Option<String>,
    pub current_source_fingerprint: String,
    pub fallback_reason: Option<String>,
    pub document_changes: DocumentChangeCounts,
    pub actions: Vec<DocumentChangeAction>,
    pub previous_embeddings: usize,
    pub reusable_embeddings: usize,
    pub embeddings_to_remove: usize,
    pub reusable_passages: usize,
    pub document_catalog_version: Option<String>,
    pub document_preparation_version: String,
    pub source_unchanged: bool,
    pub compatible: bool,
}

impl IncrementalPlan {
    pub fn from_document_plan(
        previous_index_id: Option<String>,
        previous_source_fingerprint: Option<String>,
        current_source_fingerprint: String,
        document_plan: DocumentChangePlan,
        document_catalog_version: Option<String>,
        source_unchanged: bool,
    ) -> Self {
        Self {
            previous_index_id,
            previous_source_fingerprint,
            current_source_fingerprint,
            fallback_reason: None,
            document_changes: document_plan.counts,
            actions: document_plan.actions,
            previous_embeddings: document_plan.previous_embeddings,
            reusable_embeddings: document_plan.reusable_embeddings,
            embeddings_to_remove: document_plan.embeddings_to_remove,
            reusable_passages: document_plan.reusable_passages,
            document_catalog_version,
            document_preparation_version: DOCUMENT_PREPARATION_VERSION.to_owned(),
            source_unchanged,
            compatible: true,
        }
    }

    pub fn fallback(
        previous_index_id: Option<String>,
        previous_source_fingerprint: Option<String>,
        current_source_fingerprint: String,
        reason: impl Into<String>,
        previous_documents: usize,
        current_documents: usize,
        previous_embeddings: usize,
    ) -> Self {
        Self {
            previous_index_id,
            previous_source_fingerprint,
            current_source_fingerprint,
            fallback_reason: Some(reason.into()),
            document_changes: DocumentChangeCounts {
                previous_documents,
                current_documents,
                unchanged: 0,
                added: current_documents,
                modified: 0,
                deleted: 0,
                renamed: 0,
                incompatible: previous_documents,
            },
            actions: Vec::new(),
            previous_embeddings,
            reusable_embeddings: 0,
            embeddings_to_remove: previous_embeddings,
            reusable_passages: 0,
            document_catalog_version: None,
            document_preparation_version: DOCUMENT_PREPARATION_VERSION.to_owned(),
            source_unchanged: false,
            compatible: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IndexOperationMode {
    Full,
    Incremental,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationPassageCounts {
    pub total: usize,
    pub reused: usize,
    pub generated: usize,
    pub removed: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OperationEmbeddingCounts {
    pub total: usize,
    pub reused: usize,
    pub generated: usize,
    pub removed: usize,
    pub reuse_percentage: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IndexOperation {
    pub mode: IndexOperationMode,
    pub previous_index_id: Option<String>,
    pub previous_source_fingerprint: Option<String>,
    pub fallback_reason: Option<String>,
    pub documents: usize,
    pub document_changes: Option<DocumentChangeCounts>,
    pub passages: OperationPassageCounts,
    pub embeddings: OperationEmbeddingCounts,
    pub duration_ms: f64,
    pub source_revalidated: bool,
}

impl IndexOperation {
    #[allow(clippy::too_many_arguments)]
    pub fn full(
        documents: usize,
        passages: usize,
        embeddings: usize,
        duration_ms: f64,
        previous_index_id: Option<String>,
        previous_source_fingerprint: Option<String>,
        fallback_reason: Option<String>,
        source_revalidated: bool,
    ) -> Self {
        Self {
            mode: IndexOperationMode::Full,
            previous_index_id,
            previous_source_fingerprint,
            fallback_reason,
            documents,
            document_changes: None,
            passages: OperationPassageCounts {
                total: passages,
                reused: 0,
                generated: passages,
                removed: 0,
            },
            embeddings: OperationEmbeddingCounts {
                total: embeddings,
                reused: 0,
                generated: embeddings,
                removed: 0,
                reuse_percentage: 0.0,
            },
            duration_ms,
            source_revalidated,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn incremental(
        documents: usize,
        document_changes: DocumentChangeCounts,
        passages: usize,
        passages_reused: usize,
        passages_generated: usize,
        passages_removed: usize,
        previous_embeddings: usize,
        embeddings_reused: usize,
        duration_ms: f64,
        previous_index_id: String,
        previous_source_fingerprint: String,
        source_revalidated: bool,
    ) -> Self {
        let embeddings_generated = passages.saturating_sub(embeddings_reused);
        let reuse_percentage = if passages == 0 {
            0.0
        } else {
            embeddings_reused as f64 / passages as f64 * 100.0
        };
        Self {
            mode: IndexOperationMode::Incremental,
            previous_index_id: Some(previous_index_id),
            previous_source_fingerprint: Some(previous_source_fingerprint),
            fallback_reason: None,
            documents,
            document_changes: Some(document_changes),
            passages: OperationPassageCounts {
                total: passages,
                reused: passages_reused,
                generated: passages_generated,
                removed: passages_removed,
            },
            embeddings: OperationEmbeddingCounts {
                total: passages,
                reused: embeddings_reused,
                generated: embeddings_generated,
                removed: previous_embeddings.saturating_sub(embeddings_reused),
                reuse_percentage,
            },
            duration_ms,
            source_revalidated,
        }
    }
}

/// A deterministic passage grouping used by the educational example and the
/// planner tests. The production builder uses the configured chunker.
pub fn simplified_passage_counts(corpus: &Corpus) -> BTreeMap<&str, usize> {
    corpus
        .documents
        .iter()
        .map(|document| (document.id.as_str(), 1))
        .collect()
}

pub fn catalog_from_simplified_corpus(corpus: &Corpus) -> Result<DocumentCatalog> {
    let mut passages = Vec::new();
    for document in &corpus.documents {
        passages.push(Passage {
            document_id: document.id.clone(),
            title: document.title.clone(),
            passage_id: format!("{}:0", document.id),
            ordinal: 0,
            text: document.text.clone(),
            embedding: Vec::new(),
            metadata: None,
        });
    }
    DocumentCatalog::from_corpus_and_passages(corpus, &passages)
}
