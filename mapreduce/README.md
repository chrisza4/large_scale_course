# Async Rust MapReduce

There are two implementations: naive.rs vs. mapreduce.rs

```sh
# Generate dataset for 200 MB
cargo run --bin generate-log -- 200
cargo run --release --bin benchmark
```

## Explanation

Below is a diagram

![MapReduce diagram](mapreduce.png)

## Map reduce quote

“MapReduce is a programming model and an associated implementation for processing and generating large data sets. Users specify a map function that processes a key/value pair to generate a set of intermediate key/value pairs, and a reduce function that merges all intermediate values associated with the same intermediate key. Many real world tasks are expressible in this model, as shown in the paper”

https://research.google/pubs/mapreduce-simplified-data-processing-on-large-clusters/?utm_source=chatgpt.com

## Excersise

There are one exercise, fill in map() and reduce() in the code.

Rust: excersise.rs
TypeScript: excersise.ts

### Run the Rust exercise tests

From the `mapreduce` directory:

```sh
cargo test --bin excersise
```

## Run the TypeScript exercise tests

From the `mapreduce` directory, install dependencies and run the tests with Bun:

```sh
bun install
bun test excersise.test.ts
```
