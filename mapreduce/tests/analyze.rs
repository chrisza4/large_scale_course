use mapreduce::{Counts, analyze_file, analyze_log, analyze_log_map_reduce};

fn counts(entries: &[(&str, u64)]) -> Counts {
    entries.iter().map(|(code, count)| (code.to_string(), *count)).collect()
}

#[tokio::test]
async fn sample_counts() {
    let path = format!("{}/log", env!("CARGO_MANIFEST_DIR"));
    let log = tokio::fs::read_to_string(&path).await.unwrap();
    let expected = counts(&[("E001", 5), ("E002", 3), ("E003", 2), ("E004", 2), ("E005", 1)]);
    assert_eq!(analyze_log(&log), expected);
    for chunk in [1, 3, 1000] {
        assert_eq!(analyze_log_map_reduce(&log, chunk, 2).await.unwrap(), expected);
        assert_eq!(analyze_file(&path, chunk, 2).await.unwrap(), expected);
    }
}

#[tokio::test]
async fn malformed_crlf_and_missing_final_newline() {
    let lines = [
        "2026-12-10 08:00:01 INFO Application started",
        "2026-12-10 08:20:45 WARN [E001] High memory usage",
        "2026-12-10 08:21:45 INFO Message mentions ERROR [E002]",
        "2026-12-10 08:10:23 ERROR [E001] First error",
        "2026-12-10 08:10:24 ERROR Missing code",
        "malformed ERROR [E002]", "",
        "2026-12-10 08:10:25 ERROR [E001] Repeated error",
        "2026-12-10 08:10:26 ERROR [E006] New error",
    ];
    for separator in ["\n", "\r\n"] {
        let log = lines.join(separator);
        let expected = counts(&[("E001", 2), ("E006", 1)]);
        assert_eq!(analyze_log(&log), expected);
        for chunk in [1, 2, 10] {
            for workers in [1, 3] {
                assert_eq!(analyze_log_map_reduce(&log, chunk, workers).await.unwrap(), expected);
            }
        }
    }
    for log in ["", lines[0], lines[1], lines[2]] {
        assert!(analyze_log(log).is_empty());
        assert!(analyze_log_map_reduce(log, 2, 2).await.unwrap().is_empty());
    }
}

#[tokio::test]
async fn rejects_zero_limits_and_missing_files() {
    assert!(analyze_log_map_reduce("", 0, 1).await.is_err());
    assert!(analyze_log_map_reduce("", 1, 0).await.is_err());
    assert!(analyze_file("log", 0, 1).await.is_err());
    assert!(analyze_file("this-file-does-not-exist", 1, 1).await.is_err());
}

#[tokio::test]
async fn repeated_codes_across_chunks() {
    let log = "2026-12-10 08:10:23 ERROR [E001] First\n2026-12-10 08:10:24 ERROR [E002] Second\n2026-12-10 08:10:25 ERROR [E001] Third";
    for chunk in [1, 2, 10] {
        assert_eq!(analyze_log_map_reduce(log, chunk, 2).await.unwrap(), counts(&[("E001", 2), ("E002", 1)]));
    }
}
