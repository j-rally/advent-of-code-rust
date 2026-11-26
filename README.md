# Advent of Code [![checks-badge]][checks-link]

Solutions in Rust for every [Advent of Code] puzzle from 2015 to 2025.

## Layout

* `src/yearYYYY/dayDD.rs` — one module per puzzle, each exposing
  `pub fn part1(input: &str) -> impl Display` and `pub fn part2(input: &str) -> impl Display`.
  Example-based unit tests live alongside the solution in a `#[cfg(test)]` module.
* `src/util/` — shared parsing and geometry helpers.
* `src/main.rs` — runner that times each part and can check answers.
* `tests/` — extra integration tests for a few days.
* `benches/` — benchmarks against real inputs (nightly only).

## Quickstart

**Input**

Place input files in `input/yearYYYY/dayDD.txt` including leading zeroes, e.g. `input/year2015/day23.txt`.
Optionally put your accepted answers in `input/yearYYYY/dayDD.answer` (part 1 on the first line, part 2 on
the second) so `--check` can verify them. `tools/get_all_days.sh` downloads inputs and answers; set
`AOC_SESSION` to your adventofcode.com session cookie first. The `input` folder is gitignored.

**Run**
* Everything `cargo run --release`
* Specific year `cargo run --release -- year2023`
* Specific day `cargo run --release -- year2023::day01`
* Verify against your answers `cargo run --release -- --check` (add `--totals` for total time)
* Optimized for current CPU `RUSTFLAGS="-C target-cpu=native" cargo run --release`

**Test**
* Everything `cargo test --release`
* Specific year `cargo test --release year2023`
* Specific day `cargo test --release year2023::day01`

**Benchmark** (nightly)
* Everything `cargo +nightly bench`
* Specific day `cargo +nightly bench year2023::day01`

**Miscellaneous**
* Lints `cargo clippy`
* Formatting `cargo fmt`

[checks-badge]: https://img.shields.io/github/actions/workflow/status/jkryspin/advent-of-code-rust/checks.yml?label=checks
[checks-link]: https://github.com/jkryspin/advent-of-code-rust/actions/workflows/checks.yml
[Advent of Code]: https://adventofcode.com
