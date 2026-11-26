//! # Day 5: Sunny with a Chance of Asteroids
//!
//! Feeds the system ID to the IntCode VM and returns the final diagnostic output.
use crate::year2019::intcode::IntCode;

pub fn diagnostic(input: &str, id: i64) -> i64 {
    let mut vm = IntCode::new(input);
    vm.input(id);
    *vm.run_all().last().unwrap()
}

pub fn part1(input: &str) -> i64 {
    diagnostic(input, 1)
}

pub fn part2(input: &str) -> i64 {
    diagnostic(input, 5)
}
