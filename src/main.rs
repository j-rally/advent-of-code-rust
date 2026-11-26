//! Runs solutions and prints answers with timings.
//!
//! `cargo run --release -- [yearYYYY[::dayDD]] [--check] [--totals]`
//!
//! `--check` compares each answer with `input/yearYYYY/dayDD.answer` (one answer per line) and
//! exits non-zero on any mismatch or panic.
use aoc::util::ansi::*;
use aoc::util::parse::*;
use aoc::{Answers, solutions};
use std::env::args;
use std::fs::read_to_string;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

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

    let mut total = Duration::ZERO;
    let (mut stars, mut wrong, mut missing) = (0, 0, 0);

    let selected = solutions()
        .into_iter()
        .filter(|s| year.is_none_or(|y: u32| y == s.year) && day.is_none_or(|d: u32| d == s.day));
    for solution in selected {
        let (year, day) = (solution.year, solution.day);
        let path = solution.input_path();
        let Ok(data) = read_to_string(&path) else {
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

        let Ok(answers) = catch_unwind(AssertUnwindSafe(|| (solution.run)(&data))) else {
            wrong += 1;
            println!("    {RED}Panicked{RESET}");
            continue;
        };
        let Answers {
            part1,
            part2,
            parse_time,
            part1_time,
            part2_time,
        } = answers;
        total += parse_time + part1_time + part2_time;

        let expected: Vec<String> = read_to_string(path.with_extension("answer"))
            .map(|s| s.lines().map(|l| l.trim().to_string()).collect())
            .unwrap_or_default();

        // Parsing is shared by both parts, so its time is shown with part 1.
        let parts = [(part1, parse_time + part1_time), (part2, part2_time)];
        for (n, (answer, time)) in parts.into_iter().enumerate() {
            let status = match expected.get(n).filter(|e| !e.is_empty()) {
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
            println!(
                "    Part {}: {answer} ({}){status}",
                n + 1,
                format_time(time)
            );
        }
    }

    if check {
        println!(
            "{BOLD}{YELLOW}⭐ {stars} verified, {wrong} wrong or panicked, {missing} missing input{RESET}"
        );
    }
    if args().any(|a| a == "--totals") {
        println!("{BOLD}{WHITE}🕓 {} ms{RESET}", total.as_millis());
    }
    if check && wrong > 0 {
        std::process::exit(1);
    }
}

fn format_time(time: Duration) -> String {
    let micros = time.as_micros();
    if micros >= 1000 {
        format!("{:.1} ms", micros as f64 / 1000.0)
    } else {
        format!("{micros} µs")
    }
}
