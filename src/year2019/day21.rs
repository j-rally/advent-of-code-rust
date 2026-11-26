//! # Day 21: Springdroid Adventure
//!
//! Hand-written springscript: jump when any of the next three tiles is a hole and D is
//! ground. Part 2 additionally requires that after landing we can either step (E) or jump (H).
use crate::year2019::intcode::{self, IntCode};

pub fn parse(input: &str) -> Vec<i64> {
    intcode::parse(input)
}

fn survey(code: &[i64], script: &str) -> i64 {
    let mut vm = IntCode::from_code(code);
    vm.input_ascii(script);
    let out = vm.run_all();
    let last = *out.last().unwrap();
    assert!(last > 127, "springdroid fell into space");
    last
}

pub fn part1(code: &[i64]) -> i64 {
    survey(
        code,
        "NOT A J\nNOT B T\nOR T J\nNOT C T\nOR T J\nAND D J\nWALK\n",
    )
}

pub fn part2(code: &[i64]) -> i64 {
    survey(
        code,
        "NOT A J\nNOT B T\nOR T J\nNOT C T\nOR T J\nAND D J\nNOT E T\nNOT T T\nOR H T\nAND T J\nRUN\n",
    )
}
