# Advent of Code [![checks-badge]][checks-link]

Solutions in Rust for every [Advent of Code] puzzle from 2015 to 2025, plus tooling to start new days quickly.

## Layout

* `src/yearYYYY/dayDD.rs` — one module per puzzle, each exposing the same three functions:
  ```rust
  pub fn parse(input: &str) -> Input;           // parse once…
  pub fn part1(input: &Input) -> impl Display;  // …share between both parts
  pub fn part2(input: &Input) -> impl Display;
  ```
  Example-based unit tests live alongside each solution in a `#[cfg(test)]` module.
* `src/lib.rs` — the `solutions!` list: the single place every day is registered. The runner,
  benchmarks and `cargo start` all use it.
* `src/util/` — shared helpers: `grid` (2D maps indexed by `Point`), `point` (coordinates and
  directions), `ocr` (reads block-letter answers), `parse` (number extraction), `integer`, `ansi`.
* `src/main.rs` — runner that times parsing and each part, and can check answers.
* `benches/` — benchmarks against real inputs (stable Rust).
* `tools/aoc-tool/` — daily helper behind `cargo start`, `cargo today` and `cargo submit`.

## Solving a new day

`tools/aoc-tool` is a small cross-platform helper (macOS, Linux, Windows) driven by cargo aliases.
It is a separate crate, so it keeps working while the day you're on doesn't compile.

**One-time setup**
1. Copy the `session` cookie from adventofcode.com (browser dev tools → Application/Storage → Cookies)
   into a file named `.aoc-session` in the repository root (gitignored), or export `AOC_SESSION`.
2. Tell it which editor to open, e.g. in `~/.zshrc`:
   * JetBrains IDE with Toolbox shell scripts enabled: `export AOC_EDITOR=rider` (or `rustrover`)
   * Without the launcher script: `export AOC_EDITOR="open -na Rider.app --args"`
   * VS Code: `export AOC_EDITOR=code`

   Without `AOC_EDITOR`, files open with the system default app. Set `AOC_BROWSER=0` to stop it
   opening the puzzle page in your browser.

**Each day**
* `cargo start` — run it any time before midnight US Eastern: it counts down to the unlock, then
  creates `src/yearYYYY/dayDD.rs` from a template (puzzle title and first example pre-filled),
  adds it to the `solutions!` list in `lib.rs`, downloads the input and puzzle text
  (`input/yearYYYY/dayDD.md`), and opens the file in your editor and the puzzle in your browser.
  Once today's file exists, it targets the next day instead. `cargo start 2015 7` opens a specific day.
* `cargo today` — run the current day (and check it against answers you've already had accepted).
* `cargo test --release yearYYYY::dayDD` — run the example tests (remove `#[ignore]` once you fill
  in the expected value).
* `cargo submit 1` / `cargo submit 2` — compute the answer, confirm, and submit it. Pass the answer
  explicitly with `cargo submit 1 12345`, or skip the prompt with `-y`. A correct answer is saved to
  `input/yearYYYY/dayDD.answer`, and part two's text is added to `dayDD.md`.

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

**Benchmark** (median parse / part times)
* Everything `cargo bench`
* Specific year or day `cargo bench -- year2023` / `cargo bench -- year2023::day01`

**Miscellaneous**
* Lints `cargo clippy`
* Formatting `cargo fmt`

[checks-badge]: https://img.shields.io/github/actions/workflow/status/jkryspin/advent-of-code-rust/checks.yml?label=checks
[checks-link]: https://github.com/jkryspin/advent-of-code-rust/actions/workflows/checks.yml
[Advent of Code]: https://adventofcode.com
