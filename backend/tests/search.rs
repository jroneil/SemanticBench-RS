use semanticbench::{
    search::{chunk, load_corpus, validate_corpus, ChunkConfig, Corpus, Document, Index, Passage},
    Embedder, Result, MODEL, REVISION,
};
use std::fs;
fn vector(i: usize) -> Vec<f32> {
    let mut v = vec![0.; 384];
    v[i] = 1.;
    v
}
fn passage(id: &str, v: Vec<f32>) -> Passage {
    Passage {
        document_id: id.into(),
        title: id.into(),
        passage_id: format!("{id}:0"),
        ordinal: 0,
        text: id.into(),
        embedding: v,
        metadata: None,
    }
}
fn corpus() -> Corpus {
    Corpus {
        dataset_id: "test".into(),
        documents: vec![Document {
            id: "a".into(),
            title: "A".into(),
            text: "Café calibration test. ".repeat(70),
            metadata: None,
        }],
    }
}
#[test]
fn validation_and_ranking_without_model() -> Result<()> {
    let mut c = corpus();
    validate_corpus(&c)?;
    c.documents.push(c.documents[0].clone());
    assert!(validate_corpus(&c).is_err());
    c.documents.pop();
    c.documents[0].text = " ".into();
    assert!(validate_corpus(&c).is_err());
    let mut index = Index {
        format_version: 1,
        dataset_id: "test".into(),
        fingerprint: "x".into(),
        model: MODEL.into(),
        revision: REVISION.into(),
        dimensions: 384,
        chunking: ChunkConfig {
            max_tokens: 16,
            overlap: 2,
        },
        document_count: 2,
        passages: vec![
            passage("b", vector(0)),
            passage("a", vector(0)),
            passage("c", vector(1)),
        ],
    };
    let hits = index.rank(&vector(0), 2)?;
    assert_eq!(
        hits.iter()
            .map(|h| h.passage.document_id.as_str())
            .collect::<Vec<_>>(),
        vec!["a", "b"]
    );
    assert_eq!(hits[0].score, 1.);
    assert!(index.rank(&vector(0), 0)?.is_empty());
    assert_eq!(index.rank(&vector(0), 20)?.len(), 3);
    index.passages.clear();
    assert!(index.rank(&vector(0), 1).is_err());
    Ok(())
}
#[test]
fn chunk_build_reload_and_reject_stale() -> Result<()> {
    let model = Embedder::load()?;
    let tok = model.tokenizer();
    let config = ChunkConfig {
        max_tokens: 16,
        overlap: 3,
    };
    let c = corpus();
    let chunks = chunk(&c.documents[0].text, &tok, config)?;
    assert!(chunks.len() > 2);
    for pair in chunks.windows(2) {
        let a = pair[0].split_whitespace().last().unwrap();
        assert!(pair[1].contains(a));
    }
    for s in &chunks {
        assert!(model.tokenize(&[s.as_str()])?[0].len() <= 18);
    }
    let no_overlap = chunk(
        &c.documents[0].text,
        &tok,
        ChunkConfig {
            max_tokens: 16,
            overlap: 0,
        },
    )?;
    assert_eq!(no_overlap.concat(), c.documents[0].text);
    assert!(chunk("  ", &tok, config).is_err());
    assert!(chunk(
        "text",
        &tok,
        ChunkConfig {
            max_tokens: 2,
            overlap: 2
        }
    )
    .is_err());
    let temp = std::env::temp_dir().join(format!("semanticbench-search-{}", std::process::id()));
    fs::create_dir_all(&temp)?;
    let corpus_path = temp.join("corpus.json");
    let index_path = temp.join("index.json");
    fs::write(&corpus_path, serde_json::to_vec(&c)?)?;
    let (loaded, hash) = load_corpus(&corpus_path)?;
    let index = Index::build(&model, &loaded, hash.clone(), config)?;
    index.save(&index_path)?;
    let loaded_index = Index::load(&index_path, &loaded, &hash, config, &tok)?;
    let q = model.embed("calibration")?;
    let a = index.rank(&q, 3)?;
    let b = loaded_index.rank(&q, 3)?;
    assert_eq!(
        a.iter()
            .map(|h| (&h.passage.passage_id, h.score))
            .collect::<Vec<_>>(),
        b.iter()
            .map(|h| (&h.passage.passage_id, h.score))
            .collect::<Vec<_>>()
    );
    assert!(index.search(&model, " ", 2).is_err());
    let mut wrong = loaded_index;
    wrong.revision = "wrong".into();
    wrong.save(&index_path)?;
    assert!(Index::load(&index_path, &loaded, &hash, config, &tok).is_err());
    index.save(&index_path)?;
    fs::write(&corpus_path, b"{}")?;
    assert!(load_corpus(&corpus_path).is_err());
    let mut changed = loaded.clone();
    changed.documents[0].text.push('x');
    fs::write(&corpus_path, serde_json::to_vec(&changed)?)?;
    let (changed, new_hash) = load_corpus(&corpus_path)?;
    assert!(Index::load(&index_path, &changed, &new_hash, config, &tok).is_err());
    fs::write(&index_path, b"not json")?;
    assert!(Index::load(&index_path, &loaded, &hash, config, &tok).is_err());
    fs::remove_dir_all(temp)?;
    Ok(())
}

#[test]
fn long_unbroken_text_is_segmented_without_truncation() -> Result<()> {
    let model = Embedder::load()?;
    let tokenizer = model.tokenizer();
    let text = "supercalifragilistic expialidocious calibration ".repeat(100);
    let chunks = chunk(
        &text,
        &tokenizer,
        ChunkConfig {
            max_tokens: 32,
            overlap: 0,
        },
    )?;
    assert!(chunks.len() > 1);
    assert_eq!(chunks.concat(), text);
    for chunk in &chunks {
        assert!(model.tokenize(&[chunk.as_str()])?[0].len() <= 34);
    }
    Ok(())
}
