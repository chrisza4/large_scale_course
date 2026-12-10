//! MapReduce pattern: map lines to key/value pairs, reduce each chunk in
//! parallel, then merge the partial counts into a final result.

use std::{io, path::Path};
use tokio::{
    io::{AsyncBufReadExt, BufReader},
    task::JoinSet,
};

use crate::{Counts, error_code};

/// Map: emit (error code, 1) for matching lines only.
fn map_line(line: &str) -> Option<(&str, u64)> {
    error_code(line).map(|code| (code, 1))
}

/// Local reduce: group by error code and sum without storing every value.
fn analyze_chunk(chunk: &str) -> Counts {
    let mut partial = Counts::new();
    for (code, count) in chunk.split('\n').filter_map(map_line) {
        *partial.entry(code.to_owned()).or_default() += count;
    }
    partial
}

/// Final reduce: combine a worker's partial counts with the running totals.
fn reduce(totals: &mut Counts, partial: Counts) {
    for (code, count) in partial {
        *totals.entry(code).or_default() += count;
    }
}

fn validate(chunk_size: usize, workers: usize) -> io::Result<()> {
    if chunk_size == 0 || workers == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "chunk size and workers must be positive",
        ));
    }
    Ok(())
}

async fn collect_one(tasks: &mut JoinSet<Counts>, totals: &mut Counts) -> io::Result<()> {
    if let Some(result) = tasks.join_next().await {
        reduce(totals, result.map_err(io::Error::other)?);
    }
    Ok(())
}

/// Bounded CPU-parallel mapping of in-memory input; no process per chunk.
pub async fn analyze_log_map_reduce(
    log: &str,
    chunk_size: usize,
    workers: usize,
) -> io::Result<Counts> {
    validate(chunk_size, workers)?;
    let mut tasks = JoinSet::new();
    let mut totals = Counts::new();
    let mut lines = log.split_inclusive('\n');
    loop {
        let chunk: String = lines.by_ref().take(chunk_size).collect();
        if chunk.is_empty() {
            break;
        }
        tasks.spawn_blocking(move || analyze_chunk(&chunk));
        if tasks.len() >= workers {
            collect_one(&mut tasks, &mut totals).await?;
        }
    }
    while !tasks.is_empty() {
        collect_one(&mut tasks, &mut totals).await?;
    }
    Ok(totals)
}

/// Stream async reads while bounded blocking tasks map and locally reduce chunks.
/// Memory is proportional to workers * chunk size (plus the longest line).
pub async fn analyze_file(
    path: impl AsRef<Path>,
    chunk_size: usize,
    workers: usize,
) -> io::Result<Counts> {
    validate(chunk_size, workers)?;
    let mut reader = BufReader::new(tokio::fs::File::open(path).await?);
    let mut tasks = JoinSet::new();
    let mut totals = Counts::new();
    loop {
        let mut chunk = String::new();
        for _ in 0..chunk_size {
            if reader.read_line(&mut chunk).await? == 0 {
                break;
            }
        }
        if chunk.is_empty() {
            break;
        }
        tasks.spawn_blocking(move || analyze_chunk(&chunk));
        if tasks.len() >= workers {
            collect_one(&mut tasks, &mut totals).await?;
        }
    }
    while !tasks.is_empty() {
        collect_one(&mut tasks, &mut totals).await?;
    }
    Ok(totals)
}
