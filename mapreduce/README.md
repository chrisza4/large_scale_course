# Async Rust MapReduce

Run from `mapreduce/`:

```sh
cargo run --release -- [path-to-log] [lines-per-chunk] [workers]
cargo run --release --bin generate-log -- [size-in-MiB] [output-path]
cargo run --release --bin benchmark -- [iterations] [lines-per-chunk] [workers] [path-to-log]
cargo test
```

The analyzer defaults to the bundled `log`, 1,000 lines per chunk, and the available CPU parallelism. The generator defaults to 200 MiB and `log-large.log`. The benchmark defaults to three measured iterations and the bundled `log-large.log`.

`analyze_log` is the sequential reference. `analyze_log_map_reduce` processes an in-memory string. `analyze_file` streams a file using Tokio async I/O, overlapping reads with CPU-parallel `spawn_blocking` tasks. Each task maps ERROR lines and locally reduces counts; the caller merges partial maps. In-flight tasks are bounded by the worker count, with no child processes or unbounded task fan-out. Streaming memory scales with chunk size and worker count, not file size (individual lines can still be arbitrarily large).

Tokio filesystem operations use its blocking pool internally; async I/O keeps the executor responsive, while blocking tasks provide actual CPU parallelism. Async tasks alone do not make regex parsing parallel.

The benchmark excludes file I/O, verifies every result, warms both implementations, alternates execution order, and reports median/min/max and throughput. Parallel processing isn't guaranteed to beat sequential parsing on small inputs. Use release builds for meaningful comparisons.

Counts use sorted keys for deterministic JSON output. Parsing preserves the original anchored timestamp/ERROR/code pattern and accepts LF, CRLF, and a missing final newline. Chunk sizes and worker counts are positive Rust integers; invalid CLI values fail rather than silently falling back.
