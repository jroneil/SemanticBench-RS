use semanticbench::{
    chunking::markdown_heading_paths, hybrid::extract_identifiers, source::load_directory, Result,
};
use serde_json::Value;
use std::{
    collections::{BTreeSet, HashMap},
    env, fs,
    path::PathBuf,
};

const CATEGORIES: [&str; 7] = [
    "conceptual",
    "procedure",
    "section_context",
    "exact_identifier",
    "mixed_identifier",
    "nonexistent_identifier",
    "unrelated",
];

#[test]
fn labeled_chunking_dataset_is_consistent() -> Result<()> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../datasets/chunking");
    let query_set: Value = serde_json::from_slice(&fs::read(root.join("queries.json"))?)?;
    let dataset_id = query_set["dataset_id"].as_str().expect("dataset id");
    let loaded = load_directory(&root.join("docs"), Some(dataset_id), &[])?;
    let documents = loaded
        .corpus
        .documents
        .iter()
        .map(|document| (document.id.as_str(), document))
        .collect::<HashMap<_, _>>();
    let headings = loaded
        .corpus
        .documents
        .iter()
        .map(|document| {
            (
                document.id.as_str(),
                markdown_heading_paths(&document.text)
                    .into_iter()
                    .collect::<BTreeSet<_>>(),
            )
        })
        .collect::<HashMap<_, _>>();
    let queries = query_set["queries"].as_array().expect("queries array");
    assert!((20..=30).contains(&queries.len()));
    assert_eq!(loaded.corpus.documents.len(), 10);

    let mut query_ids = BTreeSet::new();
    let mut categories = BTreeSet::new();
    for query in queries {
        let id = query["id"].as_str().expect("query id");
        assert!(query_ids.insert(id), "duplicate query id {id}");
        let category = query["category"].as_str().expect("query category");
        categories.insert(category);
        let relevant_documents = query["relevant_document_ids"]
            .as_array()
            .expect("relevant documents")
            .iter()
            .map(|value| value.as_str().expect("document id"))
            .collect::<BTreeSet<_>>();
        for document_id in &relevant_documents {
            assert!(documents.contains_key(document_id), "{id}: {document_id}");
        }
        let mut section_documents = BTreeSet::new();
        for section in query["relevant_sections"]
            .as_array()
            .expect("relevant sections")
        {
            let document_id = section["document_id"].as_str().expect("section document");
            let heading_path = section["heading_path"]
                .as_array()
                .expect("heading path")
                .iter()
                .map(|part| part.as_str().expect("heading").to_owned())
                .collect::<Vec<_>>();
            assert!(documents.contains_key(document_id), "{id}: {document_id}");
            assert!(
                headings
                    .get(document_id)
                    .is_some_and(|paths| paths.contains(&heading_path)),
                "{id}: unknown heading path {heading_path:?} in {document_id}"
            );
            section_documents.insert(document_id);
        }
        assert_eq!(relevant_documents, section_documents, "{id}");

        let expectation = query["identifier_expectation"]
            .as_str()
            .expect("identifier expectation");
        let expected_identifiers = query["identifiers"]
            .as_array()
            .expect("identifiers")
            .iter()
            .map(|value| value.as_str().expect("identifier").to_ascii_uppercase())
            .collect::<BTreeSet<_>>();
        let extracted_identifiers =
            extract_identifiers(query["text"].as_str().expect("query text"))
                .into_iter()
                .collect::<BTreeSet<_>>();
        assert_eq!(extracted_identifiers, expected_identifiers, "{id}");
        match category {
            "exact_identifier" | "mixed_identifier" => {
                assert_eq!(expectation, "present", "{id}");
                assert!(!relevant_documents.is_empty(), "{id}");
            }
            "nonexistent_identifier" => {
                assert_eq!(expectation, "absent", "{id}");
                assert!(relevant_documents.is_empty(), "{id}");
            }
            "conceptual" | "procedure" | "section_context" => {
                assert_eq!(expectation, "none", "{id}");
                assert!(!relevant_documents.is_empty(), "{id}");
            }
            "unrelated" => {
                assert_eq!(expectation, "none", "{id}");
                assert!(relevant_documents.is_empty(), "{id}");
            }
            _ => panic!("unknown category {category}"),
        }
    }
    for category in CATEGORIES {
        assert!(categories.contains(category), "missing category {category}");
    }
    Ok(())
}
