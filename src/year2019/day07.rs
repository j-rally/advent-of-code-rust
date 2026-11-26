//! # Day 7: Amplification Circuit
//!
//! Tries every phase permutation. Part 2 keeps five paused IntCode VMs and passes
//! signals around the feedback loop until the last amplifier halts.
use crate::year2019::intcode::{parse as parse_program, IntCode, State};
use itertools::Itertools;

fn chain(code: &[i64], phases: &[i64]) -> i64 {
    let mut vms: Vec<_> = phases
        .iter()
        .map(|&p| {
            let mut vm = IntCode::from_code(code);
            vm.input(p);
            vm
        })
        .collect();
    let mut signal = 0;
    loop {
        for vm in vms.iter_mut() {
            vm.input(signal);
            match vm.run() {
                State::Output(v) => signal = v,
                _ => return signal,
            }
        }
    }
}

fn best(input: &str, range: std::ops::Range<i64>) -> i64 {
    let code = parse_program(input);
    range
        .permutations(5)
        .map(|p| chain(&code, &p))
        .max()
        .unwrap()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i64 {
    best(input, 0..5)
}

pub fn part2(input: &str) -> i64 {
    best(input, 5..10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(
            part1("3,15,3,16,1002,16,10,16,1,16,15,15,4,15,99,0,0"),
            43210
        );
        assert_eq!(
            part1("3,23,3,24,1002,24,10,24,1002,23,-1,23,101,5,23,23,1,24,23,23,4,23,99,0,0"),
            54321
        );
        assert_eq!(
            part2("3,26,1001,26,-4,26,3,27,1002,27,2,27,1,27,26,27,4,27,1001,28,-1,28,1005,28,6,99,0,0,5"),
            139629729
        );
    }
}
