use std::collections::{BTreeMap, BTreeSet};
fn tokens(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .collect()
}
fn main() {
    let documents = [
        (
            "Out-of-Tolerance Instrument Disposition",
            "Stop using a gauge with unreliable readings, tag it and notify quality.",
        ),
        (
            "Calibration Failure Procedure",
            "Isolate a measuring device that fails calibration and arrange adjustment.",
        ),
        (
            "Equipment Preventive Maintenance",
            "Lubricate bearings and replace worn belts on scheduled machines.",
        ),
        (
            "Purchase Order Approval",
            "Purchasing reviews price and authorizes the supplier order.",
        ),
        (
            "Employee Training Requirements",
            "Employees complete role-specific training before working independently.",
        ),
    ];
    let query = "What should I do when a measuring device is giving incorrect readings?";
    let words: Vec<Vec<String>> = documents.iter().map(|(_, text)| tokens(text)).collect();
    let average = words.iter().map(Vec::len).sum::<usize>() as f64 / words.len() as f64;
    let terms: BTreeSet<String> = tokens(query).into_iter().collect();
    let mut df = BTreeMap::new();
    for term in &terms {
        df.insert(term, words.iter().filter(|w| w.contains(term)).count());
    }
    let (k1, b) = (1.2, 0.75);
    let mut results: Vec<_> = documents
        .iter()
        .zip(&words)
        .map(|(doc, w)| {
            let mut score = 0.0;
            for term in &terms {
                let tf = w.iter().filter(|t| *t == term).count() as f64;
                if tf > 0.0 {
                    let count = df[term] as f64;
                    let idf = (1.0 + (words.len() as f64 - count + 0.5) / (count + 0.5)).ln();
                    score += idf * tf * (k1 + 1.0)
                        / (tf + k1 * (1.0 - b + b * w.len() as f64 / average));
                }
            }
            (doc, score)
        })
        .collect();
    results.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0 .0.cmp(b.0 .0)));
    println!("Query: {query}\nAverage document length: {average:.2} tokens");
    for (i, ((title, text), score)) in results.iter().enumerate() {
        println!("{}. {} ({:.4})\n   {}", i + 1, title, score, text);
    }
}
