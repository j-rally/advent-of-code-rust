//! # Day 5: Sunny with a Chance of Asteroids
//!
//! Feeds the system ID to the IntCode VM and returns the final diagnostic output.
use crate::year2019::intcode::IntCode;

pub fn diagnostic(input: &str, id: i64) -> i64 {
    let mut vm = IntCode::new(input);
    vm.input(id);
    *vm.run_all().last().unwrap()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i64 {
    diagnostic(input, 1)
}

pub fn part2(input: &str) -> i64 {
    diagnostic(input, 5)
}

#[cfg(test)]
mod example_tests {
use super::*;

const LARGER: &str = "3,21,1008,21,8,20,1005,20,22,107,8,21,20,1006,20,31,1106,0,36,98,0,0,1002,21,125,20,4,20,1105,1,46,104,999,1105,1,46,1101,1000,1,20,4,20,1105,1,46,98,99";

#[test]
fn echo_test() {
    assert_eq!(part1("3,0,4,0,99"), 1);
    assert_eq!(part2("3,0,4,0,99"), 5);
}

#[test]
fn compare_test() {
    assert_eq!(diagnostic("3,9,8,9,10,9,4,9,99,-1,8", 8), 1);
    assert_eq!(diagnostic("3,3,1107,-1,8,3,4,3,99", 9), 0);
    assert_eq!(diagnostic(LARGER, 7), 999);
    assert_eq!(diagnostic(LARGER, 8), 1000);
    assert_eq!(part2(LARGER), 999);
}
}
