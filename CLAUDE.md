# Advent of Code

Rust workspace with one crate per year (`2023` and later, package `rust-<year>`). Earlier years (2015, 2021, 2022) are TypeScript and are no longer worked on.

A day lives in `<year>/src/day<N>/mod.rs` and exposes `part1(input: &str)` and `part2(input: &str)`. Its puzzle input is `<year>/src/day<N>/input.txt`, downloaded with the `aoc` CLI. `~/.adventofcode.session` holds the login cookie: never print, copy or commit it.

## How a day is solved

The user usually writes from their phone, in messages like "day 3 part 1: <approach>". The year is the current one unless they say otherwise. Keep replies short.

The user solves each puzzle themselves and takes every decision: you implement and run what they describe, you don't solve it for them. This holds for optimizing too.

1. **Scaffold** (first message of a day, if `<year>/src/day<N>/` doesn't exist yet): copy `template/rust/mod.rs` to `<year>/src/day<N>/mod.rs`, add `pub mod day<N>;` to `<year>/src/lib.rs`, and add `N => run_day!(N, day<N>),` to the match in `<year>/src/main.rs`.
2. **Download and read**: `aoc download -y <year> -d <N> -I -o -i <year>/src/day<N>/input.txt`, then `aoc read -y <year> -d <N>` for the statement (part 2 appears there once part 1 is solved).
3. **Implement the user's approach exactly**, widening the return type when the answer can overflow `u32`. Make the implementation fast by default: read the input as bytes (no `lines()`, `parse` or per-line allocations), keep values in the smallest integer type that fits (`u8` coordinates, colors and counts), prefer stack arrays sized from the input over hash maps when the key space is small, and reuse buffers instead of allocating in loops. When it is unclear, wrong, too slow for the input, or breaks (failing example, panic, wrong answer), stop and report what breaks with the evidence: the input, expected versus actual, the line that panics. Don't fix it, propose a fix or hint at one: wait for theirs. When optimizing, show where the time goes and leave finding the cut to them.
4. **Check the example**: put the statement's example in `EXAMPLE_INPUT`, assert its answer in `test_example_part<P>`, and run `cargo test -p rust-<year> day<N>::`.
5. **Get the answer**: `cargo run --release -p rust-<year> -- -d <N>`.
6. **Submit** only once the example test passes: `aoc submit -y <year> -d <N> <P> <answer>`. Quote AoC's verdict (right, wrong, too high or low, or wait). After a wrong answer, don't resubmit until the user says so.
7. **Record it**: once AoC accepts the answer, assert it in `test_part<P>`, run the day's tests again, commit as `feat(<year>): day <N> part <P>` (or `feat(<year>): day <N>` once both parts are done). Push to `main` only once both parts are done: CI benchmarks every part on `main`, so a pushed day with an unsolved part records a near-zero CodSpeed baseline for it.

## A new year

Create the crate by copying the previous year's `Cargo.toml`, `src/lib.rs` and `src/main.rs`: rename the package to `rust-<year>`, keep only the `day1` module (scaffolded from `template/rust/mod.rs`), and set `N_DAYS` to the number of puzzle days. Add the year to `members` in the root `Cargo.toml` and add `<year>/**/*.txt` to the input ignore list in `.gitignore`.
