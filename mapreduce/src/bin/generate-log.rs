use std::error::Error;
use tokio::io::{AsyncWriteExt, BufWriter};
use mapreduce::Counts;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let mib: f64 = args.next().unwrap_or_else(|| "200".into()).parse()?;
    let target = (mib * 1024.0 * 1024.0).ceil();
    if !target.is_finite() || target <= 0.0 || target >= u64::MAX as f64 {
        return Err("size must be a positive, representable number of MiB".into());
    }
    let path = args.next().unwrap_or_else(|| "log-large.log".into());
    let templates = [
        "INFO Application started", "INFO User login successful",
        "ERROR [E001] Database connection timeout", "INFO Request processed successfully",
        "WARN High memory usage", "ERROR [E002] Invalid request parameter",
        "INFO Cache hit", "ERROR [E003] Authentication failed",
        "ERROR [E004] Upstream service unavailable", "ERROR [E005] Rate limit exceeded",
    ];
    let mut writer = BufWriter::with_capacity(64 * 1024, tokio::fs::File::create(&path).await?);
    let mut counts = Counts::new();
    let (mut bytes, mut lines) = (0u64, 0u64);
    while bytes < target as u64 {
        let message = templates[(lines % templates.len() as u64) as usize];
        let seconds = lines % 86_400;
        let line = format!("2026-12-10 {:02}:{:02}:{:02} {message}\n", seconds / 3600, seconds / 60 % 60, seconds % 60);
        writer.write_all(line.as_bytes()).await?;
        bytes += line.len() as u64;
        lines += 1;
        if let Some(rest) = message.strip_prefix("ERROR [") {
            let code = rest.split(']').next().unwrap();
            *counts.entry(code.into()).or_default() += 1;
        }
    }
    writer.flush().await?;
    println!("Generated {path}\n{bytes} bytes ({:.2} MiB), {lines} lines", bytes as f64 / 1048576.0);
    println!("Expected error counts: {}", serde_json::to_string(&counts)?);
    Ok(())
}
