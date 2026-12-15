//! Simplified, executable introduction to document-level incremental planning.
//!
//! This example does not load the embedding model and does not write a
//! production index. It uses one simplified passage per document so the
//! document identity, content fingerprint and change-plan concepts are easy
//! to inspect. The real Phase 14 implementation uses the configured chunker,
//! validates persisted embeddings, reconstructs BM25 and publishes a complete
//! candidate generation atomically.

use semanticbench::{
    incremental::{
        catalog_from_simplified_corpus, plan_document_changes, DocumentChangeAction,
        DocumentChangePlan,
    },
    source::load_directory,
    Result,
};
use std::{collections::BTreeMap, fs, path::Path};

const DATASET_ID: &str = "incremental-indexing-v1";

fn copy_directory(source: &Path, target: &Path) -> Result<()> {
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let destination = target.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            fs::create_dir_all(&destination)?;
            copy_directory(&entry.path(), &destination)?;
        } else {
            fs::copy(entry.path(), destination)?;
        }
    }
    Ok(())
}

fn write(root: &Path, relative: &str, text: &str) -> Result<()> {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, text)?;
    Ok(())
}

fn apply_mixed_mutations(root: &Path) -> Result<()> {
    // Modify one document.
    let receiving = root.join("operations/receiving.md");
    let mut content = fs::read_to_string(&receiving)?;
    content.push_str(
        "\n\n## Incremental revision\n\nThis paragraph was appended for the simplified example.\n",
    );
    fs::write(receiving, content)?;

    // Add one document.
    write(
        root,
        "operations/simple-added.md",
        "# Simple Added Procedure\n\n## Added section\n\nThis document is added for the simplified example.\n",
    )?;

    // Delete one document.
    fs::remove_file(root.join("quality/calibration-copy.md"))?;

    // Rename one document. Its content is unchanged, but its path-derived
    // document identity changes. The planner may reuse semantic input if it
    // remains equivalent; production always checks the actual semantic input.
    fs::rename(
        root.join("maintenance/pump-inspection.md"),
        root.join("maintenance/pump-inspection-procedure.md"),
    )?;
    Ok(())
}

fn print_plan(plan: &DocumentChangePlan) {
    println!("Source-level change classification:");
    println!("  previous documents: {}", plan.counts.previous_documents);
    println!("  current documents:  {}", plan.counts.current_documents);
    println!("  unchanged:          {}", plan.counts.unchanged);
    println!("  added:              {}", plan.counts.added);
    println!("  modified:           {}", plan.counts.modified);
    println!("  deleted:            {}", plan.counts.deleted);
    println!("  renamed:            {}", plan.counts.renamed);
    println!(
        "  simplified passages reused: {} of {}; removed: {}",
        plan.reusable_passages, plan.previous_embeddings, plan.embeddings_to_remove
    );
    for action in &plan.actions {
        match action {
            DocumentChangeAction::Unchanged {
                document_id,
                previous_passages,
            } => println!("  unchanged {document_id} ({previous_passages} simplified passage)"),
            DocumentChangeAction::Added { document_id, .. } => {
                println!("  added     {document_id}")
            }
            DocumentChangeAction::Modified {
                document_id,
                reasons,
                ..
            } => println!("  modified  {document_id} ({})", reasons.join(", ")),
            DocumentChangeAction::Deleted { document_id, .. } => {
                println!("  deleted   {document_id}")
            }
            DocumentChangeAction::Renamed {
                old_document_id,
                new_document_id,
                ..
            } => println!("  renamed   {old_document_id} -> {new_document_id}"),
        }
    }
}

fn main() -> Result<()> {
    let dataset =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../datasets/incremental-indexing/source");
    let base_root = std::env::temp_dir().join(format!(
        "semanticbench-simple-incremental-base-{}",
        std::process::id()
    ));
    let current_root = std::env::temp_dir().join(format!(
        "semanticbench-simple-incremental-current-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&base_root);
    let _ = fs::remove_dir_all(&current_root);
    fs::create_dir_all(&base_root)?;
    fs::create_dir_all(&current_root)?;
    copy_directory(&dataset, &base_root)?;
    copy_directory(&base_root, &current_root)?;

    let base = load_directory(&base_root, Some(DATASET_ID), &[])?;
    let base_catalog = catalog_from_simplified_corpus(&base.corpus)?;
    println!("Simplified educational example: one passage per source document.");
    println!(
        "Base collection: {} documents; source fingerprint {}",
        base.corpus.documents.len(),
        base.fingerprint
    );
    println!("Base document identities and SHA-256 content fingerprints:");
    for document in &base_catalog.documents {
        println!(
            "  {}  {}  {} simplified passage",
            document.document_id, document.source_sha256, document.passage_count
        );
    }

    apply_mixed_mutations(&current_root)?;
    let current = load_directory(&current_root, Some(DATASET_ID), &[])?;
    let plan = plan_document_changes(&current.corpus, &base_catalog)?;
    println!();
    print_plan(&plan);
    println!();
    println!(
        "Expected source fingerprint after mutation: {}",
        current.fingerprint
    );

    println!("Constructing the updated simplified logical collection...");
    let old_logical: BTreeMap<String, String> = base
        .corpus
        .documents
        .iter()
        .map(|document| (document.id.clone(), format!("{}:0", document.id)))
        .collect();
    let mut updated = BTreeMap::new();
    for document in &current.corpus.documents {
        let action = plan.actions.iter().find(|action| match action {
            DocumentChangeAction::Unchanged { document_id, .. } => document_id == &document.id,
            DocumentChangeAction::Added { document_id, .. } => document_id == &document.id,
            DocumentChangeAction::Modified { document_id, .. } => document_id == &document.id,
            DocumentChangeAction::Renamed {
                new_document_id, ..
            } => new_document_id == &document.id,
            DocumentChangeAction::Deleted { .. } => false,
        });
        match action {
            Some(DocumentChangeAction::Unchanged { .. }) => {
                updated.insert(
                    document.id.clone(),
                    old_logical
                        .get(&document.id)
                        .cloned()
                        .unwrap_or_else(|| format!("{}:0", document.id)),
                );
            }
            Some(DocumentChangeAction::Added { .. })
            | Some(DocumentChangeAction::Modified { .. })
            | Some(DocumentChangeAction::Renamed { .. }) => {
                updated.insert(document.id.clone(), format!("{}:0", document.id));
            }
            Some(DocumentChangeAction::Deleted { .. }) => {}
            None => {
                updated.insert(document.id.clone(), format!("{}:0", document.id));
            }
        }
    }
    println!("Updated logical passages: {}", updated.len());
    let reused = plan.reusable_passages;
    println!(
        "Reused simplified passages: {reused}; generated/remapped: {}",
        updated.len().saturating_sub(reused)
    );
    println!();
    println!(
        "This example uses one passage per document and does not embed or persist anything. \
         The production path reuses actual passages/embeddings only after the compatibility, \
         document preparation and semantic-input checks, reconstructs complete BM25 statistics, \
         validates a candidate generation and publishes it atomically."
    );

    fs::remove_dir_all(&base_root)?;
    fs::remove_dir_all(&current_root)?;
    Ok(())
}
