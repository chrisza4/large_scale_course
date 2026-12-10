//! Shared parsing and public API for the naive and MapReduce implementations.

use regex::Regex;
use std::{collections::BTreeMap, sync::LazyLock};

pub mod map_reduce;
pub mod naive;

pub use map_reduce::{analyze_file, analyze_log_map_reduce};
pub use naive::analyze_log;

pub type Counts = BTreeMap<String, u64>;

static ERROR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}\s+[0-9]{2}:[0-9]{2}:[0-9]{2}\s+ERROR\s+\[(E[0-9]+)\]")
        .unwrap()
});

fn error_code(line: &str) -> Option<&str> {
    ERROR.captures(line)?.get(1).map(|code| code.as_str())
}

pub fn parallelism() -> usize {
    std::thread::available_parallelism()
        .map(usize::from)
        .unwrap_or(1)
}

pub fn positive_arg(
    value: Option<String>,
    default: usize,
) -> Result<usize, Box<dyn std::error::Error>> {
    let number = value
        .map(|v| v.parse::<usize>())
        .transpose()?
        .unwrap_or(default);
    if number == 0 {
        return Err("value must be a positive integer".into());
    }
    Ok(number)
}
