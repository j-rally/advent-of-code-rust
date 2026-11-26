use aoc::util::ansi::*;
use aoc::util::parse::*;
use aoc::*;
use std::env::args;
use std::fs::read_to_string;
use std::iter::empty;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Usage: `cargo run --release -- [yearYYYY[::dayDD]] [--check] [--totals]`
///
/// `--check` compares each answer with `input/yearYYYY/dayDD.answer` (one answer per line).
fn main() {
    let filter = args().skip(1).find(|a| !a.starts_with("--"));
    let (year, day) = match filter {
        Some(arg) => {
            let str = arg.as_str();
            let mut iter = str.iter_unsigned();
            (iter.next(), iter.next())
        }
        None => (None, None),
    };
    let check = args().any(|a| a == "--check");

    let solutions: Vec<_> = empty()
        .chain(year2015())
        .chain(year2016())
        .chain(year2017())
        .chain(year2018())
        .chain(year2019())
        .chain(year2020())
        .chain(year2021())
        .chain(year2022())
        .chain(year2023())
        .chain(year2024())
        .chain(year2025())
        .filter(|solution| year.is_none_or(|y: u32| y == solution.year))
        .filter(|solution| day.is_none_or(|d: u32| d == solution.day))
        .collect();

    let mut duration = Duration::ZERO;
    let (mut stars, mut wrong, mut missing) = (0, 0, 0);

    for Solution {
        year,
        day,
        path,
        wrapper,
    } in &solutions
    {
        let Ok(data) = read_to_string(path) else {
            missing += 1;
            eprintln!("{BOLD}{RED}{year} Day {day:02}{RESET}");
            eprintln!("    Missing input!");
            eprintln!(
                "    Place input file in {BOLD}{WHITE}{}{RESET}",
                path.display()
            );
            continue;
        };
        println!("{BOLD}{GREEN}{year} Day {day:02}{RESET}");

        let instant = Instant::now();
        let result = catch_unwind(AssertUnwindSafe(|| wrapper(data)));
        duration += instant.elapsed();
        let Ok((part1, part2, part1_time, part2_time)) = result else {
            wrong += 1;
            println!("    {RED}Panicked{RESET}");
            continue;
        };

        let expected: Vec<String> = read_to_string(path.with_extension("answer"))
            .map(|s| s.lines().map(|l| l.trim().to_string()).collect())
            .unwrap_or_default();

        for (n, (answer, time)) in [(part1, part1_time), (part2, part2_time)]
            .into_iter()
            .enumerate()
        {
            let status = match expected.get(n) {
                _ if !check => String::new(),
                Some(e) if *e == answer => {
                    stars += 1;
                    format!(" {GREEN}✓{RESET}")
                }
                Some(e) => {
                    wrong += 1;
                    format!(" {RED}✗ expected {e}{RESET}")
                }
                None => String::new(),
            };
            let time = if time >= 1000 {
                format!("{:.1} ms", time as f64 / 1000.0)
            } else {
                format!("{time} µs")
            };
            println!("    Part {}: {answer} ({time}){status}", n + 1);
        }
    }

    if check {
        println!("{BOLD}{YELLOW}⭐ {stars} verified, {wrong} wrong or panicked, {missing} missing input{RESET}");
    }
    if args().any(|a| a == "--totals") {
        println!("{BOLD}{WHITE}🕓 {} ms{RESET}", duration.as_millis());
    }
    if check && wrong > 0 {
        std::process::exit(1);
    }
}

struct Solution {
    year: u32,
    day: u32,
    path: PathBuf,
    wrapper: fn(String) -> (String, String, u128, u128),
}

macro_rules! run {
    ($year:tt $($day:tt),*) => {
        fn $year() -> Vec<Solution> {
            vec![$({
                let year = stringify!($year);
                let day = stringify!($day);
                let path = Path::new("input").join(year).join(day).with_extension("txt");

                let wrapper = |data: String| {
                    use $year::$day::*;

                    let instant = Instant::now();
                    let part1 = part1(&data).to_string();
                    let part1_time = instant.elapsed().as_micros();
                    let instant = Instant::now();
                    let part2 = part2(&data).to_string();
                    let part2_time = instant.elapsed().as_micros();

                    (part1, part2, part1_time, part2_time)
                };

                Solution { year: year.unsigned(), day: day.unsigned(), path, wrapper }
            },)*]
        }
    }
}

run!(year2015
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

run!(year2016
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

run!(year2017
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

run!(year2018
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

run!(year2019
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

run!(year2020
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

run!(year2021
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

run!(year2022
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

run!(year2023
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

run!(year2024
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12, day13, day14, day15, day16, day17, day18, day19, day20, day21, day22, day23, day24, day25
);

run!(year2025
    day01, day02, day03, day04, day05, day06, day07, day08, day09, day10, day11, day12
);
