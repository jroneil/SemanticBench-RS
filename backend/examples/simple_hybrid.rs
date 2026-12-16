//! Minimal, hand-checkable illustrative example of hybrid rank fusion.
//!
//! This example supplies two short ranked lists and computes the same
//! reciprocal-rank-fusion formula used by the application (`RRF_K = 60`). It
//! also builds the real source-only `HybridIndex` over three tiny passages to
//! show that exact identifier enforcement is a separate hard filter. It does
//! not load the embedding model or execute BM25; the complete application
//! computes the input rankings and exact identifiers with the full pipeline.
use semanticbench::{
    hybrid::{analyze_query, extract_identifiers, HybridIndex, RRF_K},
    search::{ChunkConfig, Index as SemanticIndex, Passage},
    MODEL, REVISION,
};
use std::cmp::Ordering;

fn passage(document_id: &str, text: &str) -> Passage {
    Passage {
        document_id: document_id.into(),
        title: format!("Example {document_id}"),
        passage_id: format!("{document_id}:0"),
        ordinal: 0,
        text: text.into(),
        embedding: Vec::new(),
        metadata: None,
    }
}

fn score(semantic_rank: Option<usize>, lexical_rank: Option<usize>) -> f64 {
    semantic_rank
        .into_iter()
        .chain(lexical_rank)
        .map(|rank| 1.0 / (RRF_K as f64 + rank as f64))
        .sum()
}

fn main() -> semanticbench::Result<()> {
    let semantic_order = ["A", "B", "C"];
    let lexical_order = ["B", "A", "D"];

    println!("RRF k = {RRF_K}");
    println!("semantic order: {}", semantic_order.join(" > "));
    println!("lexical order:  {}", lexical_order.join(" > "));

    let mut rows: Vec<(&str, Option<usize>, Option<usize>, f64)> = Vec::new();
    for item in ["A", "B", "C", "D"] {
        let semantic_rank = semantic_order
            .iter()
            .position(|candidate| *candidate == item)
            .map(|position| position + 1);
        let lexical_rank = lexical_order
            .iter()
            .position(|candidate| *candidate == item)
            .map(|position| position + 1);
        rows.push((
            item,
            semantic_rank,
            lexical_rank,
            score(semantic_rank, lexical_rank),
        ));
    }
    // Match the application's deterministic tie-break order: score, semantic
    // rank, lexical rank, then a stable identifier.
    rows.sort_by(|left, right| {
        right
            .3
            .partial_cmp(&left.3)
            .unwrap_or(Ordering::Equal)
            .then_with(|| {
                left.1
                    .unwrap_or(usize::MAX)
                    .cmp(&right.1.unwrap_or(usize::MAX))
            })
            .then_with(|| {
                left.2
                    .unwrap_or(usize::MAX)
                    .cmp(&right.2.unwrap_or(usize::MAX))
            })
            .then_with(|| left.0.cmp(right.0))
    });

    println!();
    println!("item  semantic_rank  lexical_rank  RRF score");
    for (item, semantic_rank, lexical_rank, value) in &rows {
        println!(
            "{item:<5} {:>13}  {:>12}  {:.9}",
            semantic_rank.map_or_else(|| "none".to_owned(), |rank| rank.to_string()),
            lexical_rank.map_or_else(|| "none".to_owned(), |rank| rank.to_string()),
            value
        );
    }
    let order: Vec<&str> = rows.iter().map(|row| row.0).collect();
    println!();
    println!("fusion order: {}", order.join(" > "));
    println!("A and B appear in both lists, so each receives two rank contributions.");
    println!(
        "C and D each receive one contribution; the semantic-rank tie-break places C before D."
    );

    let semantic = SemanticIndex {
        format_version: 1,
        dataset_id: "simple-hybrid".into(),
        fingerprint: "example".into(),
        model: MODEL.into(),
        revision: REVISION.into(),
        dimensions: 384,
        chunking: ChunkConfig {
            max_tokens: 128,
            overlap: 0,
        },
        document_count: 3,
        passages: vec![
            passage("A", "Inspection note for SPEC-482."),
            passage("B", "SPEC-482 drawing revision."),
            passage("C", "Calibration procedure."),
        ],
    };
    let hybrid = HybridIndex::build(&semantic);
    let query = "SPEC-482";
    let analysis = analyze_query(query);
    let matched = hybrid.identifier_matches(&analysis.identifiers);
    let eligible: Vec<&str> = matched
        .iter()
        .map(|index| semantic.passages[*index].document_id.as_str())
        .collect();

    println!();
    println!("query: {query}");
    println!(
        "recognized identifiers: {}",
        analysis.identifiers.join(", ")
    );
    println!("query mode: {}", analysis.mode());
    println!("exact identifier matches: {}", eligible.join(", "));
    println!(
        "missing identifier query SPEC-452 found: {}",
        hybrid.contains_identifier("SPEC-452")
    );
    println!(
        "source-text identifier evidence: {}",
        if extract_identifiers(&semantic.passages[0].text).is_empty() {
            "none"
        } else {
            "present"
        }
    );
    println!();
    println!(
        "RRF is a rank-fusion calculation. The exact-identifier constraint is a separate hard"
    );
    println!(
        "eligibility filter over source document ID, title and passage text. Fusion never creates"
    );
    println!("an identifier match, and context-only identifier text is not source evidence.");
    println!(
        "The full application's `hybrid::search` computes the input rankings with the model and"
    );
    println!(
        "BM25, then applies the same source-only identifier map; this example supplies the lists."
    );

    Ok(())
}
