use semanticbench::{
    bm25::{tokenize, Index, Parameters},
    search::{Corpus, Document, Passage},
    Result,
};
use std::fs;
fn corpus() -> Corpus {
    Corpus {
        dataset_id: "tiny".into(),
        documents: vec![
            Document {
                id: "a".into(),
                title: "one".into(),
                text: "gauge gauge red".into(),
                metadata: None,
            },
            Document {
                id: "b".into(),
                title: "two".into(),
                text: "gauge blue".into(),
                metadata: None,
            },
            Document {
                id: "c".into(),
                title: "three".into(),
                text: "green blue".into(),
                metadata: None,
            },
        ],
    }
}
#[test]
fn tokenizer_identifiers_unicode_and_case() {
    assert_eq!(
        tokenize("SPEC-482, px-482 T-118 CAL-002 CAFÉ café A--B"),
        vec!["spec-482", "px-482", "t-118", "cal-002", "café", "café", "a", "b"]
    );
}
#[test]
fn frequencies_idf_and_hand_calculation() -> Result<()> {
    let index = Index::build(&corpus(), "hash".into(), Parameters::default())?;
    assert_eq!(index.passages[0].frequencies["gauge"], 2);
    assert_eq!(index.document_frequencies["gauge"], 2);
    assert_eq!(index.inverted_index["gauge"].len(), 2);
    assert!((index.average_length - 7.0 / 3.0).abs() < 1e-12);
    let idf = (1.0_f64 + (3.0 - 2.0 + 0.5) / (2.0 + 0.5)).ln();
    let expected = idf * 2.0 * 2.2 / (2.0 + 1.2 * (0.25 + 0.75 * 3.0 / (7.0 / 3.0)));
    let hits = index.search("GAUGE", 3)?;
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].passage.document_id, "a");
    assert!((hits[0].score - expected).abs() < 1e-12);
    assert!((hits[0].score - (expected + 0.01)).abs() > 1e-3);
    assert!(index.search("nothing", 3)?.is_empty());
    assert!(index.search("", 3).is_err());
    assert!(index.search("gauge", 0)?.is_empty());
    Ok(())
}
#[test]
fn build_from_passages_allows_unsearchable_segments() -> Result<()> {
    let passages = vec![
        Passage {
            document_id: "d".into(),
            title: "title".into(),
            passage_id: "d:0".into(),
            ordinal: 0,
            text: "---".into(),
            embedding: Vec::new(),
            metadata: None,
        },
        Passage {
            document_id: "d".into(),
            title: "title".into(),
            passage_id: "d:1".into(),
            ordinal: 1,
            text: "gauge".into(),
            embedding: Vec::new(),
            metadata: None,
        },
    ];
    let index = Index::build_from_passages("tiny", "hash", 1, &passages, Parameters::default())?;
    assert_eq!(index.passages.len(), 2);
    assert_eq!(index.passages[0].length, 0);
    let hits = index.search("gauge", 3)?;
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].passage.passage_id, "d:1");
    assert!(
        Index::build_from_passages("tiny", "hash", 1, &passages[..1], Parameters::default())
            .is_err()
    );
    Ok(())
}

#[test]
fn saturation_length_and_ties() -> Result<()> {
    let mut c = corpus();
    c.documents[0].text = "gauge".into();
    c.documents[1].text = "gauge gauge".into();
    c.documents[2].text = "gauge filler filler filler".into();
    let index = Index::build(&c, "h".into(), Parameters::default())?;
    let hits = index.search("gauge", 10)?;
    let score = |id: &str| {
        hits.iter()
            .find(|h| h.passage.document_id == id)
            .unwrap()
            .score
    };
    assert!(score("b") > score("a") && score("b") < 2.0 * score("a"));
    assert!(score("a") > score("c"));
    c.documents[1].text = "gauge".into();
    let index = Index::build(&c, "h".into(), Parameters::default())?;
    let hits = index.search("gauge", 2)?;
    assert_eq!(
        (
            hits[0].passage.document_id.as_str(),
            hits[1].passage.document_id.as_str()
        ),
        ("a", "b")
    );
    Ok(())
}
#[test]
fn persistence_and_incompatibility() -> Result<()> {
    let c = corpus();
    let p = Parameters::default();
    assert!(Index::build(&c, "h".into(), Parameters { k1: -1., b: 0.75 }).is_err());
    assert!(Index::build(&c, "h".into(), Parameters { k1: 1., b: 1.1 }).is_err());
    let mut empty_index = Index::build(&c, "h".into(), p)?;
    empty_index.passages.clear();
    assert!(empty_index.search("gauge", 1).is_err());
    let mut empty = c.clone();
    empty.documents.clear();
    assert!(Index::build(&empty, "h".into(), p).is_err());
    let index = Index::build(&c, "h".into(), p)?;
    let path = std::env::temp_dir().join(format!("bm25-test-{}.json", std::process::id()));
    index.save(&path)?;
    let loaded = Index::load(&path, &c, "h", p)?;
    assert_eq!(loaded, index);
    assert_eq!(
        loaded.search("gauge", 3)?[0].score,
        index.search("gauge", 3)?[0].score
    );
    assert!(Index::load(&path, &c, "different", p).is_err());
    assert!(Index::load(&path, &c, "h", Parameters { k1: 2., b: 0.75 }).is_err());
    let mut bad = index.clone();
    bad.inverted_index.get_mut("gauge").unwrap()[0].frequency = 999;
    bad.save(&path)?;
    assert!(Index::load(&path, &c, "h", p).is_err());
    fs::write(&path, b"{broken")?;
    assert!(Index::load(&path, &c, "h", p).is_err());
    fs::remove_file(path)?;
    Ok(())
}
