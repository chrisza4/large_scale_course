//! Election derived data: chunk ballots, map/join in parallel, reduce vote counts.

use serde::{Deserialize, Serialize};
use std::{collections::HashMap, io};
use tokio::task::JoinSet;

#[derive(Debug, Deserialize, Serialize)]
struct Ballot {
    #[serde(rename = "ballot_id")]
    _ballot_id: String,
    #[serde(rename = "time")]
    _time: String,
    candidate_id: String,
    district_id: String,
}

#[derive(Debug, Deserialize)]
struct Candidate {
    candidate_id: String,
    name: String,
    party: String,
}

#[derive(Debug, Deserialize)]
struct District {
    district_id: String,
    province: String,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Winner {
    pub winner: String,
    pub party: String,
    pub counts: u32,
}

pub type ElectionResult = HashMap<String, Winner>;
struct ProvinceChunk {
    province: String,
    ballots: Vec<Ballot>,
}

pub struct PartialResult {
    pub province: String,
    pub counts: HashMap<String, u32>,
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

fn parse_lines<T: serde::de::DeserializeOwned>(input: &str) -> io::Result<Vec<T>> {
    input
        .lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(index, line)| {
            serde_json::from_str(line)
                .map_err(|error| invalid(format!("line {}: {error}", index + 1)))
        })
        .collect()
}

// # Chunk — bounded chunks, each containing ballots from only one province.
fn chunk(
    input: &str,
    districts: &HashMap<String, District>,
    chunk_size: usize,
) -> io::Result<std::vec::IntoIter<ProvinceChunk>> {
    if chunk_size == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "chunk size must be positive",
        ));
    }
    let mut buffers = HashMap::<String, Vec<Ballot>>::new();
    let mut chunks = Vec::new();
    for ballot in parse_lines::<Ballot>(input)? {
        let district = districts
            .get(&ballot.district_id)
            .ok_or_else(|| invalid(format!("unknown district: {}", ballot.district_id)))?;
        let buffer = buffers.entry(district.province.clone()).or_default();
        buffer.push(ballot);
        if buffer.len() == chunk_size {
            chunks.push(ProvinceChunk {
                province: district.province.clone(),
                ballots: std::mem::take(buffer),
            });
        }
    }
    chunks.extend(
        buffers
            .into_iter()
            .filter(|(_, ballots)| !ballots.is_empty())
            .map(|(province, ballots)| ProvinceChunk { province, ballots }),
    );
    Ok(chunks.into_iter())
}

// # Work — process chunks in bounded parallel workers.
async fn work(
    chunks: impl Iterator<Item = ProvinceChunk>,
    workers: usize,
) -> io::Result<Vec<PartialResult>> {
    let mut tasks = JoinSet::new();
    let mut results = Vec::new();
    for chunk in chunks {
        tasks.spawn_blocking(move || map(chunk));
        if tasks.len() >= workers {
            if let Some(result) = tasks.join_next().await {
                results.push(result.map_err(io::Error::other)??);
            }
        }
    }
    while let Some(result) = tasks.join_next().await {
        results.push(result.map_err(io::Error::other)??);
    }
    Ok(results)
}

// Map: Guarantee each map have only one province, but one province can be in multiple worker
fn map(input: ProvinceChunk) -> io::Result<PartialResult> {
    let mut counts = HashMap::<String, u32>::new();
    for ballot in input.ballots {
        let total = counts.entry(ballot.candidate_id).or_default();
        *total += 1
    }
    Ok(PartialResult {
        province: input.province,
        counts,
    })
}

// # Reduce — merge all chunks before selecting each province's winner.
fn reduce(
    results: Vec<PartialResult>,
    candidates: &HashMap<String, Candidate>,
) -> io::Result<ElectionResult> {
    let mut provinces = HashMap::<String, HashMap<String, u32>>::new();
    for result in results {
        let totals = provinces.entry(result.province).or_default();
        for (id, count) in result.counts {
            if !candidates.contains_key(&id) {
                return Err(invalid(format!("unknown candidate: {id}")));
            }
            let total = totals.entry(id).or_default();
            *total = total
                .checked_add(count)
                .ok_or_else(|| invalid("vote count exceeds u32"))?;
        }
    }
    let mut winners = ElectionResult::new();
    for (province, counts) in provinces {
        let Some((id, &count)) = counts.iter().max_by_key(|(_, count)| *count) else {
            continue;
        };
        if counts.values().filter(|&&total| total == count).count() > 1 {
            return Err(invalid(format!("tied winner in province: {province}")));
        }
        let candidate = &candidates[id];
        winners.insert(
            province,
            Winner {
                winner: candidate.name.clone(),
                party: candidate.party.clone(),
                counts: count,
            },
        );
    }
    Ok(winners)
}

pub async fn election_pipeline(
    ballots: &str,
    candidates: &str,
    districts: &str,
    workers: usize,
) -> io::Result<ElectionResult> {
    if workers == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "workers must be positive",
        ));
    }
    let candidates = parse_lines::<Candidate>(candidates)?
        .into_iter()
        .map(|candidate| (candidate.candidate_id.clone(), candidate))
        .collect();
    let districts = parse_lines::<District>(districts)?
        .into_iter()
        .map(|district| (district.district_id.clone(), district))
        .collect();
    let results = work(chunk(ballots, &districts, 1_000)?, workers).await?;
    reduce(results, &candidates)
}

#[tokio::main]
async fn main() -> io::Result<()> {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data/election");
    let ballots = tokio::fs::read_to_string(directory.join("ballots.jsonl")).await?;
    let candidates = tokio::fs::read_to_string(directory.join("candidates.jsonl")).await?;
    let districts = tokio::fs::read_to_string(directory.join("districts.jsonl")).await?;
    let result = election_pipeline(&ballots, &candidates, &districts, 2).await?;
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    const BALLOTS: &str = include_str!("../../data/election/ballots.jsonl");
    const CANDIDATES: &str = include_str!("../../data/election/candidates.jsonl");
    const DISTRICTS: &str = include_str!("../../data/election/districts.jsonl");

    #[tokio::test]
    async fn returns_province_winners_independent_of_worker_count() {
        for workers in [1, 2, 8] {
            let result = election_pipeline(BALLOTS, CANDIDATES, DISTRICTS, workers)
                .await
                .unwrap();
            assert_eq!(
                result,
                ElectionResult::from([
                    (
                        "Bangkok".into(),
                        Winner {
                            winner: "Anan".into(),
                            party: "Forward".into(),
                            counts: 57
                        }
                    ),
                    (
                        "Chiang Mai".into(),
                        Winner {
                            winner: "Chai".into(),
                            party: "Forward".into(),
                            counts: 92
                        }
                    ),
                ])
            );
        }
    }

    #[tokio::test]
    async fn keeps_interleaved_districts_together_and_rejects_only_a_final_tie() {
        let districts = "{\"district_id\":\"D1\",\"province\":\"Bangkok\"}\n{\"district_id\":\"D2\",\"province\":\"Bangkok\"}";
        let mut ballots = String::new();
        for (index, (candidate, district)) in [
            ("C2", "D1"),
            ("C1", "D2"),
            ("C1", "D1"),
            ("C2", "D2"),
            ("C1", "D2"),
        ]
        .into_iter()
        .enumerate()
        {
            ballots.push_str(
                &serde_json::json!({"ballot_id": format!("T{index}"), "time": "now",
                "candidate_id": candidate, "district_id": district})
                .to_string(),
            );
            ballots.push('\n');
        }
        let result = election_pipeline(&ballots, CANDIDATES, districts, 2)
            .await
            .unwrap();
        assert_eq!(result["Bangkok"].counts, 3);
        assert_eq!(result["Bangkok"].winner, "Anan");
        let tied = ballots.lines().take(4).collect::<Vec<_>>().join("\n");
        let error = election_pipeline(&tied, CANDIDATES, districts, 2)
            .await
            .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("tied winner in province: Bangkok")
        );
    }

    #[tokio::test]
    async fn rejects_missing_references_and_malformed_input() {
        for (ballots, candidates, districts, message) in [
            (BALLOTS, "", DISTRICTS, "unknown candidate:"),
            (BALLOTS, CANDIDATES, "", "unknown district:"),
            ("not JSON", CANDIDATES, DISTRICTS, "line 1:"),
        ] {
            let error = election_pipeline(ballots, candidates, districts, 1)
                .await
                .unwrap_err();
            assert!(error.to_string().contains(message), "{error}");
        }
    }

    #[tokio::test]
    async fn handles_empty_input_blank_lines_and_crlf() {
        assert!(
            election_pipeline("\n  \n", CANDIDATES, DISTRICTS, 2)
                .await
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            election_pipeline(&BALLOTS.replace('\n', "\r\n"), CANDIDATES, DISTRICTS, 2)
                .await
                .unwrap(),
            election_pipeline(BALLOTS, CANDIDATES, DISTRICTS, 2)
                .await
                .unwrap()
        );
    }

    #[tokio::test]
    async fn merges_split_provinces_before_selecting_winners() {
        let districts = parse_lines::<District>(DISTRICTS)
            .unwrap()
            .into_iter()
            .map(|district| (district.district_id.clone(), district))
            .collect();
        let candidates = parse_lines::<Candidate>(CANDIDATES)
            .unwrap()
            .into_iter()
            .map(|candidate| (candidate.candidate_id.clone(), candidate))
            .collect();
        let expected = election_pipeline(BALLOTS, CANDIDATES, DISTRICTS, 2)
            .await
            .unwrap();
        for size in [1, 2, 7] {
            let chunks: Vec<_> = chunk(BALLOTS, &districts, size).unwrap().collect();
            assert!(
                chunks
                    .iter()
                    .all(|chunk| !chunk.ballots.is_empty() && chunk.ballots.len() <= size)
            );
            let partials = work(chunks.into_iter(), 2).await.unwrap();
            assert_eq!(reduce(partials, &candidates).unwrap(), expected);
        }
        assert!(chunk(BALLOTS, &districts, 0).is_err());
    }

    #[test]
    fn local_ties_are_valid_and_global_counts_determine_winner() {
        let candidates = parse_lines::<Candidate>(CANDIDATES)
            .unwrap()
            .into_iter()
            .map(|candidate| (candidate.candidate_id.clone(), candidate))
            .collect();
        let results = vec![
            PartialResult {
                province: "Bangkok".into(),
                counts: HashMap::from([("C1".into(), 2), ("C2".into(), 2)]),
            },
            PartialResult {
                province: "Bangkok".into(),
                counts: HashMap::from([("C1".into(), 1)]),
            },
        ];
        let result = reduce(results, &candidates).unwrap();
        assert_eq!(result["Bangkok"].winner, "Anan");
        assert_eq!(result["Bangkok"].counts, 3);
    }

    #[tokio::test]
    async fn rejects_zero_workers() {
        let error = election_pipeline(BALLOTS, CANDIDATES, DISTRICTS, 0)
            .await
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    }
}
