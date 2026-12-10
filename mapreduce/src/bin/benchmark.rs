use std::{error::Error, time::Instant};
use mapreduce::{analyze_log, analyze_log_map_reduce};

const LOG_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/log-large.log");
const ITERATIONS: usize = 3;
const CHUNK_SIZE: usize = 1_000;
const WORKERS: usize = 4;

fn median(times: &[f64]) -> f64 {
    let mut sorted = times.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mid = sorted.len() / 2;
    if sorted.len() % 2 == 0 { (sorted[mid - 1] + sorted[mid]) / 2.0 } else { sorted[mid] }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| LOG_PATH.to_owned());
    let log = tokio::fs::read_to_string(&path).await?;
    let mib = log.len() as f64 / 1048576.0;
    println!("Input: {path} ({mib:.1} MiB); {CHUNK_SIZE} lines/chunk, {WORKERS} workers");
    println!("1 warm-up + {ITERATIONS} measured runs; file I/O excluded, task scheduling included.");
    let expected = analyze_log(&log);
    let mut times = [Vec::new(), Vec::new()];
    for round in 0..=ITERATIONS {
        let order = if round % 2 == 0 { [0, 1] } else { [1, 0] };
        for index in order {
            let start = Instant::now();
            let result = if index == 0 { analyze_log(&log) } else {
                analyze_log_map_reduce(&log, CHUNK_SIZE, WORKERS).await?
            };
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            if result != expected { return Err("implementation returned incorrect counts".into()); }
            if round > 0 { times[index].push(elapsed); }
        }
    }
    for (name, values) in ["Sequential", "MapReduce"].iter().zip(&times) {
        let med = median(values);
        println!("{name}: median {med:.2} ms, min {:.2} ms, max {:.2} ms, {:.2} MiB/s",
            values.iter().copied().fold(f64::INFINITY, f64::min),
            values.iter().copied().fold(0.0, f64::max), mib / (med / 1000.0));
    }
    println!("MapReduce speedup: {:.2}x\nAll results matched.", median(&times[0]) / median(&times[1]));
    Ok(())
}
