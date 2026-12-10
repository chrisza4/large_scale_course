//! Shared parsing and public API for the naive and MapReduce implementations.

use regex::Regex;
use std::{collections::HashMap, sync::LazyLock};

pub mod map_reduce;
pub mod naive;

pub use map_reduce::analyze_log_map_reduce;
pub use naive::analyze_log;

pub type Counts = HashMap<String, u64>;

static ERROR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^[0-9]{4}-[0-9]{2}-[0-9]{2}\s+[0-9]{2}:[0-9]{2}:[0-9]{2}\s+ERROR\s+\[(E[0-9]+)\]")
        .unwrap()
});

fn error_code(line: &str) -> Option<&str> {
    ERROR.captures(line)?.get(1).map(|code| code.as_str())
}
