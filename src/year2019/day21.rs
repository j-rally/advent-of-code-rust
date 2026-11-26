//! # Day 21: Springdroid Adventure
//!
//! Hand-written springscript: jump when any of the next three tiles is a hole and D is
//! ground. Part 2 additionally requires that after landing we can either step (E) or jump (H).
use crate::year2019::intcode::IntCode;

fn survey(input: &str, script: &str) -> i64 {
    let mut vm = IntCode::new(input);
    vm.input_ascii(script);
    let out = vm.run_all();
    let last = *out.last().unwrap();
    assert!(last > 127, "springdroid fell into space");
    last
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i64 {
    survey(
        input,
        "NOT A J\nNOT B T\nOR T J\nNOT C T\nOR T J\nAND D J\nWALK\n",
    )
}

pub fn part2(input: &str) -> i64 {
    survey(
        input,
        "NOT A J\nNOT B T\nOR T J\nNOT C T\nOR T J\nAND D J\nNOT E T\nNOT T T\nOR H T\nAND T J\nRUN\n",
    )
}
