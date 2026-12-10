# Async Rust MapReduce

There are two implementations: naive.rs vs. mapreduce.rs

```sh
# Generate dataset for 200 MB
cargo run --bin generate-log -- 200
cargo run --release --bin benchmark
```
