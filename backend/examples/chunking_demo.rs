use semanticbench::{
    search::{chunk, ChunkConfig},
    Embedder, Result,
};
use std::io;
use tokenizers::TruncationParams;

fn main() -> Result<()> {
    let model = Embedder::load()?;
    let mut tokenizer = model.tokenizer();
    tokenizer.with_padding(None);
    tokenizer.with_truncation(None::<TruncationParams>)?;
    let text = (1..=24)
        .map(|i| format!("Step {i}: Inspect gauge G-204 and record the reading. "))
        .collect::<String>();
    let config = ChunkConfig {
        max_tokens: 64,
        overlap: 8,
    };
    let passages = chunk(&text, &tokenizer, config)?;
    println!(
        "Original content tokens: {}",
        tokenizer.encode(text.as_str(), false)?.len()
    );
    println!(
        "Original bytes: {}; passages: {}",
        text.len(),
        passages.len()
    );
    let mut covered_end = 0;
    let mut previous_start = 0;
    for (i, passage) in passages.iter().enumerate() {
        let search_start = if i == 0 { 0 } else { previous_start + 1 };
        let start = text[search_start..]
            .find(passage)
            .ok_or_else(|| io::Error::other("passage not found in original"))?
            + search_start;
        let end = start + passage.len();
        if start > covered_end {
            return Err(io::Error::other("gap in passage coverage").into());
        }
        let overlap = covered_end.saturating_sub(start);
        let content_tokens = tokenizer.encode(passage.as_str(), false)?.len();
        let total_tokens = tokenizer.encode(passage.as_str(), true)?.len();
        if total_tokens > 256 {
            return Err(io::Error::other("passage exceeds model limit").into());
        }
        println!("Passage {i}: bytes [{start}, {end}), content tokens {content_tokens}, with special tokens {total_tokens}, overlap bytes {overlap}");
        if overlap > 0 {
            println!("  overlapping text: {:?}", &text[start..covered_end]);
        }
        println!("  text: {passage}");
        previous_start = start;
        covered_end = covered_end.max(end);
    }
    if covered_end != text.len() {
        return Err(io::Error::other("document tail not covered").into());
    }
    println!(
        "Coverage: all {} original bytes covered without gaps",
        text.len()
    );
    Ok(())
}
