//! MapReduce pattern: chunk the input, map each chunk, then reduce the results.

use std::io;
use tokio::task::JoinSet;

use crate::{Counts, error_code};

// # Chunk

/// Separate input into chunks lazily, keeping line boundaries intact.
fn chunk(log: &str, chunk_size: usize) -> impl Iterator<Item = String> + '_ {
    let mut lines = log.split_inclusive('\n');
    std::iter::from_fn(move || {
        let chunk: String = lines.by_ref().take(chunk_size).collect();
        (!chunk.is_empty()).then_some(chunk)
    })
}

// # Map

/// Calculate counts for each chunk with at most `workers` active tasks.
async fn map(chunks: impl Iterator<Item = String>, workers: usize) -> io::Result<Vec<Counts>> {
    let mut tasks = JoinSet::new();
    let mut results = Vec::new();
    for chunk in chunks {
        tasks.spawn_blocking(move || {
            let mut counts = Counts::new();
            for code in chunk.split('\n').filter_map(error_code) {
                *counts.entry(code.to_owned()).or_default() += 1;
            }
            counts
        });
        if tasks.len() >= workers {
            if let Some(result) = tasks.join_next().await {
                results.push(result.map_err(io::Error::other)?);
            }
        }
    }
    while let Some(result) = tasks.join_next().await {
        results.push(result.map_err(io::Error::other)?);
    }
    Ok(results)
}

// # Reduce

/// Combine every chunk's counts into the final result.
fn reduce(results: Vec<Counts>) -> Counts {
    let mut totals = Counts::new();
    for counts in results {
        for (code, count) in counts {
            *totals.entry(code).or_default() += count;
        }
    }
    totals
}

/// Chunk input, map chunks in parallel, then reduce their results.
/// Partial counts are retained until mapping finishes.
pub async fn analyze_log_map_reduce(
    log: &str,
    chunk_size: usize,
    workers: usize,
) -> io::Result<Counts> {
    if chunk_size == 0 || workers == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "chunk size and workers must be positive",
        ));
    }
    let chunks = chunk(log, chunk_size);
    let results = map(chunks, workers).await?;
    Ok(reduce(results))
}
