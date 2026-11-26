//! Benchmarks every solution against its real input, on stable Rust.
//!
//! `cargo bench`, `cargo bench -- year2023` or `cargo bench -- year2023::day01`.
//! Each day runs repeatedly for about half a second and reports median parse and part times.
use aoc::solutions;
use aoc::util::parse::*;
use std::fs::read_to_string;
use std::time::{Duration, Instant};

fn main() {
    let filter = std::env::args().skip(1).find(|a| !a.starts_with("--"));
    let (year, day) = match &filter {
        Some(arg) => {
            let str = arg.as_str();
            let mut iter = str.iter_unsigned();
            (iter.next(), iter.next())
        }
        None => (None, None),
    };

    println!("{:<14}{:>12}{:>12}{:>12}", "", "parse", "part 1", "part 2");
    let mut total = Duration::ZERO;
    for solution in solutions() {
        if year.is_some_and(|y: u32| y != solution.year)
            || day.is_some_and(|d: u32| d != solution.day)
        {
            continue;
        }
        let Ok(data) = read_to_string(solution.input_path()) else {
            continue;
        };

        let mut samples = Vec::new();
        let start = Instant::now();
        while samples.len() < 3
            || (start.elapsed() < Duration::from_millis(500) && samples.len() < 1000)
        {
            let a = (solution.run)(&data);
            samples.push([a.parse_time, a.part1_time, a.part2_time]);
        }
        let median = |i: usize| {
            let mut v: Vec<Duration> = samples.iter().map(|s| s[i]).collect();
            v.sort();
            v[v.len() / 2]
        };
        let (p, a, b) = (median(0), median(1), median(2));
        total += p + a + b;
        println!(
            "{:<14}{:>12}{:>12}{:>12}",
            format!("{} day {:02}", solution.year, solution.day),
            format!("{p:.1?}"),
            format!("{a:.1?}"),
            format!("{b:.1?}"),
        );
    }
    println!("total {total:.1?}");
}
