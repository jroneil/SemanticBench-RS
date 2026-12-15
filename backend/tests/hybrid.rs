use semanticbench::{
    hybrid::{analyze_query, extract_identifiers, HybridIndex},
    search::{ChunkConfig, Index as SemanticIndex, Passage},
    MODEL, REVISION,
};

fn vector(index: usize) -> Vec<f32> {
    let mut vector = vec![0.0; 384];
    vector[index] = 1.0;
    vector
}

fn passage(index: usize, document_id: &str, title: &str, text: &str) -> Passage {
    Passage {
        document_id: document_id.into(),
        title: title.into(),
        passage_id: format!("{document_id}:0"),
        ordinal: 0,
        text: text.into(),
        embedding: vector(index),
        metadata: None,
    }
}

fn semantic_index(passages: Vec<Passage>) -> SemanticIndex {
    SemanticIndex {
        format_version: 1,
        dataset_id: "test".into(),
        fingerprint: "test".into(),
        model: MODEL.into(),
        revision: REVISION.into(),
        dimensions: 384,
        chunking: ChunkConfig {
            max_tokens: 16,
            overlap: 2,
        },
        document_count: passages.len(),
        passages,
    }
}

#[test]
fn identifiers_are_case_insensitive_bounded_and_ignore_ordinary_hyphenated_words() {
    assert_eq!(
        extract_identifiers("SPEC-482, px-482, G-204, CAL-002, CAL-SPEC-17"),
        vec!["SPEC-482", "PX-482", "G-204", "CAL-002", "CAL-SPEC-17"]
    );
    assert_eq!(
        extract_identifiers("spec-482 and SPEC-482"),
        vec!["SPEC-482"]
    );
    assert_eq!(
        extract_identifiers("Out-of-Tolerance role-specific as-found"),
        Vec::<String>::new()
    );
    assert_eq!(
        extract_identifiers("SPEC-48 SPEC-482 SPEC-4820 XSPEC-482"),
        vec!["SPEC-48", "SPEC-482", "SPEC-4820", "XSPEC-482"]
    );
    assert_eq!(extract_identifiers("A--1 A-1"), vec!["A-1"]);
}

#[test]
fn query_analysis_separates_identifiers_from_natural_language() {
    let identifier_only = analyze_query("spec-482");
    assert_eq!(identifier_only.identifiers, vec!["SPEC-482"]);
    assert!(identifier_only.residual_tokens.is_empty());
    assert_eq!(identifier_only.mode(), "identifier_only");

    let mixed = analyze_query("inspection requirements for SPEC-482");
    assert_eq!(mixed.identifiers, vec!["SPEC-482"]);
    assert!(mixed.residual_tokens.contains(&"inspection".to_owned()));
    assert_eq!(mixed.mode(), "mixed");

    let none = analyze_query("calibration failure");
    assert!(none.identifiers.is_empty());
    assert_eq!(none.mode(), "none");
}

#[test]
fn identifier_index_searches_ids_text_and_requires_all_constraints() {
    let semantic = semantic_index(vec![
        passage(
            0,
            "CAL-002",
            "Calibration Failure Procedure",
            "Isolate the instrument and document the as-found readings.",
        ),
        passage(
            1,
            "QIN-001",
            "Incoming Dimensional Inspection",
            "Measure received shafts against drawing SPEC-482.",
        ),
        passage(
            2,
            "CAL-003",
            "Gauge G-204 Verification",
            "Record results under specification CAL-SPEC-17.",
        ),
    ]);
    let index = HybridIndex::build(&semantic);

    assert_eq!(
        index.identifier_matches(&["CAL-002".into()]),
        vec![0],
        "document IDs are identifier metadata"
    );
    assert_eq!(index.identifier_matches(&["SPEC-482".into()]), vec![1]);
    assert_eq!(index.identifier_matches(&["CAL-SPEC-17".into()]), vec![2]);
    assert_eq!(index.identifier_matches(&["G-204".into()]), vec![2]);
    assert!(index.identifier_matches(&["SPEC-452".into()]).is_empty());
    assert!(index
        .identifier_matches(&["SPEC-48".into(), "SPEC-482".into()])
        .is_empty());
    assert!(index
        .identifier_matches(&["CAL-002".into(), "SPEC-482".into()])
        .is_empty());
    assert_eq!(
        index.identifier_matches(&["CAL-002".into(), "CAL-003".into()]),
        Vec::<usize>::new()
    );
}
