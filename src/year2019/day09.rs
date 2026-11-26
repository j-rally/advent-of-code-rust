//! # Day 9: Sensor Boost
//!
//! Exercises relative mode and large memory in the shared IntCode VM.
use crate::year2019::intcode::IntCode;

fn boost(input: &str, mode: i64) -> i64 {
    let mut vm = IntCode::new(input);
    vm.input(mode);
    *vm.run_all().last().unwrap()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i64 {
    boost(input, 1)
}

pub fn part2(input: &str) -> i64 {
    boost(input, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(part1("104,1125899906842624,99"), 1125899906842624);
        assert_eq!(boost("109,19,204,-34,99", 0), 0);
    }
}
