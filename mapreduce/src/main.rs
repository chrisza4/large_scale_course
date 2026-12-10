use mapreduce::{analyze_file, parallelism, positive_arg};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let path = args.next().unwrap_or_else(|| format!("{}/log", env!("CARGO_MANIFEST_DIR")));
    let chunk_size = positive_arg(args.next(), 1_000)?;
    let workers = positive_arg(args.next(), parallelism())?;
    let counts = analyze_file(path, chunk_size, workers).await?;
    println!("{}", serde_json::to_string_pretty(&counts)?);
    Ok(())
}
