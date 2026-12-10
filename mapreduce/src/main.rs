use mapreduce::analyze_log_map_reduce;

const LOG_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/log");
const CHUNK_SIZE: usize = 1_000;
const WORKERS: usize = 4;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| LOG_PATH.to_owned());
    let log = tokio::fs::read_to_string(path).await?;
    let counts = analyze_log_map_reduce(&log, CHUNK_SIZE, WORKERS).await?;
    println!("{}", serde_json::to_string_pretty(&counts)?);
    Ok(())
}
