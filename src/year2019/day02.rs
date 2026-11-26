//! # Day 2: 1202 Program Alarm
//!
//! Runs the IntCode VM with patched noun/verb; part 2 brute forces all 100x100 pairs.
use crate::year2019::intcode::{self, IntCode};

pub fn parse(input: &str) -> Vec<i64> {
    intcode::parse(input)
}

/// Run the program with the given noun and verb and return memory address 0.
fn run(code: &[i64], noun: i64, verb: i64) -> i64 {
    let mut vm = IntCode::from_code(code);
    vm.write(1, noun);
    vm.write(2, verb);
    vm.run_all();
    vm.read(0)
}

pub fn part1(code: &[i64]) -> i64 {
    run(code, 12, 2)
}

pub fn part2(code: &[i64]) -> i64 {
    for noun in 0..100 {
        for verb in 0..100 {
            if run(code, noun, verb) == 19690720 {
                return 100 * noun + verb;
            }
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run the program unmodified and return memory address 0.
    fn execute(input: &str) -> i64 {
        let mut vm = IntCode::from_code(&parse(input));
        vm.run_all();
        vm.read(0)
    }

    #[test]
    fn execute_test() {
        assert_eq!(execute("1,9,10,3,2,3,11,0,99,30,40,50"), 3500);
        assert_eq!(execute("1,1,1,4,99,5,6,0,99"), 30);
    }
}
