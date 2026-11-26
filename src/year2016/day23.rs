//! # Day 23: Safe Cracking
//!
//! Reuses the assembunny interpreter from day 12, which handles `tgl` and
//! collapses the multiply loop so part 2 (a = 12, i.e. 12! + c) is instant.

use super::day12::{Ins, execute};

/// The assembunny program, parsed by day 12.
pub fn parse(input: &str) -> Vec<Ins> {
    super::day12::parse(input)
}

pub fn part1(prog: &[Ins]) -> i64 {
    execute(prog, [7, 0, 0, 0])
}

pub fn part2(prog: &[Ins]) -> i64 {
    execute(prog, [12, 0, 0, 0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let ex = "cpy 2 a\ntgl a\ntgl a\ntgl a\ncpy 1 a\ndec a\ndec a\n";
        assert_eq!(execute(&parse(ex), [0; 4]), 3);
    }
}
