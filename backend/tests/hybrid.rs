use semanticbench::{
    chunking::ChunkingStrategy,
    hybrid::{analyze_query, extract_identifiers, HybridIndex},
    search::{ChunkConfig, Index as SemanticIndex, Passage, PassageMetadata},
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

#[test]
fn identifier_extraction_boundaries_match_the_documented_policy() {
    assert_eq!(extract_identifiers("SPEC-482"), vec!["SPEC-482"]);
    assert_eq!(extract_identifiers("spec-482"), vec!["SPEC-482"]);
    assert_eq!(extract_identifiers("SPEC-4820"), vec!["SPEC-4820"]);
    assert_eq!(extract_identifiers("SPEC-48"), vec!["SPEC-48"]);

    // Directly adjacent Unicode alphanumerics join the candidate, which then
    // fails the ASCII-only identifier validation. This is the preserved policy.
    assert_eq!(extract_identifiers("éSPEC-482"), Vec::<String>::new());
    assert_eq!(extract_identifiers("SPEC-482é"), Vec::<String>::new());

    assert_eq!(
        extract_identifiers("(SPEC-482), [PX-777]; G-204."),
        vec!["SPEC-482", "PX-777", "G-204"]
    );
    assert_eq!(
        extract_identifiers("SPEC-482--PART-99"),
        vec!["SPEC-482", "PART-99"]
    );
    assert_eq!(
        extract_identifiers("SPEC-482, PX-777 and SPEC-482"),
        vec!["SPEC-482", "PX-777"]
    );
}

#[test]
fn missing_and_context_only_identifiers_keep_exact_source_evidence() {
    let mut with_context = passage(
        0,
        "doc-valve-a-isolation",
        "Valve isolation procedure",
        "Close the isolation valve before servicing the pump.",
    );
    with_context.metadata = Some(PassageMetadata {
        relative_path: "valve-isolation.md".into(),
        section_heading: Some("Valve A isolation — VLV-310".into()),
        heading_path: vec!["Valve A isolation — VLV-310".into()],
        line_start: 1,
        line_end: 3,
        token_count: 9,
        chunking_strategy: ChunkingStrategy::Heading,
        semantic_input: Some(
            "Valve isolation procedure > Valve A isolation — VLV-310\n\nClose the isolation valve before servicing the pump."
                .into(),
        ),
        bm25_input: Some(
            "Valve A isolation — VLV-310\n\nClose the isolation valve before servicing the pump."
                .into(),
        ),
        context: None,
        tail_balanced: false,
    });
    let semantic = semantic_index(vec![with_context]);
    let index = HybridIndex::build(&semantic);

    assert_eq!(
        extract_identifiers(&semantic.passages[0].text),
        Vec::<String>::new()
    );
    assert_eq!(
        extract_identifiers(
            semantic.passages[0]
                .metadata
                .as_ref()
                .and_then(|metadata| metadata.semantic_input.as_deref())
                .expect("semantic input")
        ),
        vec!["VLV-310"],
        "the context prefix can contain an identifier-shaped reference"
    );
    assert!(!index.contains_identifier("VLV-310"));
    assert_eq!(
        index.identifier_matches(&["VLV-310".into()]),
        Vec::<usize>::new(),
        "the exact map reads source document ID, title and passage text, not context"
    );

    assert!(!index.contains_identifier("SPEC-452"));
    assert!(index
        .identifier_matches(&["SPEC-452".into(), "VLV-310".into()])
        .is_empty());
}
