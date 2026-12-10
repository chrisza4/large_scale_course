//! Naive pattern: scan every line sequentially and update one count map.

use crate::{Counts, error_code};

pub fn analyze_log(log: &str) -> Counts {
    let mut counts = Counts::new();
    for line in log.split('\n') {
        if let Some(code) = error_code(line) {
            *counts.entry(code.to_owned()).or_default() += 1;
        }
    }
    counts
}
