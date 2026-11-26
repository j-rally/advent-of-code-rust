//! # Day 9: Sensor Boost
//!
//! Exercises relative mode and large memory in the shared IntCode VM.
use crate::year2019::intcode::{self, IntCode};

pub fn parse(input: &str) -> Vec<i64> {
    intcode::parse(input)
}

fn boost(code: &[i64], mode: i64) -> i64 {
    let mut vm = IntCode::from_code(code);
    vm.input(mode);
    *vm.run_all().last().unwrap()
}

pub fn part1(code: &[i64]) -> i64 {
    boost(code, 1)
}

pub fn part2(code: &[i64]) -> i64 {
    boost(code, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(part1(&parse("104,1125899906842624,99")), 1125899906842624);
        assert_eq!(boost(&parse("109,19,204,-34,99"), 0), 0);
    }
}
