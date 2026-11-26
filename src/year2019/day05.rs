//! # Day 5: Sunny with a Chance of Asteroids
//!
//! Feeds the system ID to the IntCode VM and returns the final diagnostic output.
use crate::year2019::intcode::{self, IntCode};

pub fn parse(input: &str) -> Vec<i64> {
    intcode::parse(input)
}

fn diagnostic(code: &[i64], id: i64) -> i64 {
    let mut vm = IntCode::from_code(code);
    vm.input(id);
    *vm.run_all().last().unwrap()
}

pub fn part1(code: &[i64]) -> i64 {
    diagnostic(code, 1)
}

pub fn part2(code: &[i64]) -> i64 {
    diagnostic(code, 5)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LARGER: &str = "3,21,1008,21,8,20,1005,20,22,107,8,21,20,1006,20,31,1106,0,36,98,0,0,1002,21,125,20,4,20,1105,1,46,104,999,1105,1,46,1101,1000,1,20,4,20,1105,1,46,98,99";

    #[test]
    fn echo_test() {
        assert_eq!(part1(&parse("3,0,4,0,99")), 1);
        assert_eq!(part2(&parse("3,0,4,0,99")), 5);
    }

    #[test]
    fn compare_test() {
        assert_eq!(diagnostic(&parse("3,9,8,9,10,9,4,9,99,-1,8"), 8), 1);
        assert_eq!(diagnostic(&parse("3,3,1107,-1,8,3,4,3,99"), 9), 0);
        assert_eq!(diagnostic(&parse(LARGER), 7), 999);
        assert_eq!(diagnostic(&parse(LARGER), 8), 1000);
        assert_eq!(part2(&parse(LARGER)), 999);
    }
}
