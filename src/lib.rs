//! # Advent of Code solutions in Rust.
//!
//! Every day module (`yearYYYY::dayDD`) exposes the same three functions:
//!
//! ```ignore
//! pub fn parse(input: &str) -> Input;
//! pub fn part1(input: &Input) -> impl Display;
//! pub fn part2(input: &Input) -> impl Display;
//! ```
//!
//! [`solutions`] lists them all; the runner, benchmarks and `cargo start` all use that one list.
use std::time::{Duration, Instant};

pub mod util {
    //! Helpers for patterns that recur across puzzles.
    pub mod ansi;
    pub mod grid;
    pub mod integer;
    pub mod ocr;
    pub mod parse;
    pub mod point;
}

/// One puzzle: its date and a function that parses the input and solves both parts.
pub struct Solution {
    pub year: u32,
    pub day: u32,
    pub run: fn(&str) -> Answers,
}

/// Results and timings of one run of a [`Solution`].
pub struct Answers {
    pub part1: String,
    pub part2: String,
    pub parse_time: Duration,
    pub part1_time: Duration,
    pub part2_time: Duration,
}

impl Solution {
    /// The input file for this day: `input/yearYYYY/dayDD.txt`.
    pub fn input_path(&self) -> std::path::PathBuf {
        format!("input/year{}/day{:02}.txt", self.year, self.day).into()
    }
}

/// Builds [`solutions`] from one list of days. The modules themselves are declared as plain
/// `pub mod` items (here and in each `src/yearYYYY/mod.rs`) rather than by this macro, so IDEs such
/// as RustRover can see them. `cargo start` adds new days to both.
macro_rules! solutions {
    ($($year:ident : $($day:ident),* ;)*) => {
        /// Every solution, in date order.
        pub fn solutions() -> Vec<Solution> {
            let number = |name: &str| name.trim_start_matches(char::is_alphabetic).parse().unwrap();
            vec![$($(
                Solution {
                    year: number(stringify!($year)),
                    day: number(stringify!($day)),
                    run: |input| {
                        use $year::$day::{parse, part1, part2};
                        let instant = Instant::now();
                        let parsed = parse(input);
                        let parse_time = instant.elapsed();
                        let instant = Instant::now();
                        let part1 = part1(&parsed).to_string();
                        let part1_time = instant.elapsed();
                        let instant = Instant::now();
                        let part2 = part2(&parsed).to_string();
                        let part2_time = instant.elapsed();
                        Answers { part1, part2, parse_time, part1_time, part2_time }
                    },
                },
            )*)*]
        }
    };
}

pub mod year2015;
pub mod year2016;
pub mod year2017;
pub mod year2018;
pub mod year2019;
pub mod year2020;
pub mod year2021;
pub mod year2022;
pub mod year2023;
pub mod year2024;
pub mod year2025;
pub mod year2026;

solutions! {
    year2015: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    year2016: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    year2017: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    year2018: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    year2019: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    year2020: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    year2021: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    year2022: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    year2023: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    year2024: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    year2025: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12;
    year2026: day01, day02, day03, day04, day05, day06, day07, day08, day10, day09, day11, day12;
}
