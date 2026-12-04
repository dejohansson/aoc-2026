# aoc-2026

Advent of Code 2026 solutions in Rust. Each day is a crate in a Cargo workspace (`day01`, `day02`, ...).

## Build

```sh
cd day01 && cargo build
cd day01 && cargo build --release
```

## Run

```sh
cd day01 && cargo run
cd day01 && cargo run --release   # use for real puzzle inputs
```

To run the checks first and only run if they all pass:

```sh
cd day01 && cargo start
cd day01 && cargo start --release
```

`cargo start` only works inside a day folder.

## CI

```sh
cargo ci
```

Runs `cargo fmt --check`, `cargo clippy -- -D warnings` and `cargo build`, stopping at the first failure.
It is scoped to where you run it: inside `day01` it checks only that day, from the repo root it checks every day.

## Add a day

```sh
cargo day 2
```

Creates `day02/` using the shared workspace settings, with empty `input.txt` and `example.txt` files. `input.txt` is gitignored. Works from anywhere in the repo.
