use semanticbench::{Embedder, Result};
fn main() -> Result<()> {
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
    let model = Embedder::load()?;
    let texts: Vec<&str> = documents.iter().map(|(_, text)| *text).collect();
    let vectors = model.embed_batch(&texts)?;
    let q = model.embed(query)?;
    let mut ranked: Vec<_> = documents
        .iter()
        .zip(vectors.iter())
        .map(|(doc, vector)| {
            let score: f32 = q.iter().zip(vector).map(|(a, b)| a * b).sum();
            (doc, score)
        })
        .collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0 .0.cmp(b.0 .0)));
    println!("Query: {query}");
    for (rank, ((title, text), score)) in ranked.iter().enumerate() {
        println!("{}. {} ({:.4})\n   {}", rank + 1, title, score, text);
    }
    Ok(())
}
