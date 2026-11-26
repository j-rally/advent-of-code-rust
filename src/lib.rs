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

/// Declares the day modules and builds [`solutions`] from one list.
///
/// Each entry is `yearYYYY (extra, modules): day01, day02, ...;` — the parenthesised list holds
/// non-day modules shared by that year, and is optional. `cargo start` appends new days here.
macro_rules! solutions {
    ($($(#[$meta:meta])* $year:ident $(($($extra:ident),*))? : $($day:ident),* ;)*) => {
        $(
            $(#[$meta])*
            pub mod $year {
                $($(pub mod $extra;)*)?
                $(pub mod $day;)*
            }
        )*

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

solutions! {
    /// Help Santa by solving puzzles to fix the weather machine's snow function.
    year2015: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    /// Defeat the Easter Bunny to save Christmas.
    year2016: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    /// A technical support callout from the Elves escalates rapidly.
    year2017: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    /// Travel through time to restore the festive timeline.
    year2018: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    /// Rescue Santa from deep space with a solar system voyage.
    year2019 (intcode): day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    /// What could go wrong trying to enjoy a well deserved vacation?
    year2020: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    /// Retrieve the keys to Santa's sleigh with an underwater submarine adventure.
    year2021: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    /// Assist the Elves on their annual jungle expedition.
    year2022: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    /// Restore global snow production.
    year2023: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    /// Locate the Chief Historian in time for the big Christmas sleigh launch.
    year2024: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25;
    /// Decorate the North Pole in twelve days.
    year2025: day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12;
}
