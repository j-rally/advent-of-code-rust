//! # Day 23: Safe Cracking
//!
//! Reuses the assembunny interpreter from day 12, which handles `tgl` and
//! collapses the multiply loop so part 2 (a = 12, i.e. 12! + c) is instant.

use super::day12::{read_input, run};

fn execute(input: &str, a: i64) -> i64 {
    let mut prog = read_input(input);
    let mut regs = [a, 0, 0, 0];
    run(&mut prog, &mut regs, |_| true);
    regs[0]
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i64 {
    execute(input, 7)
}

pub fn part2(input: &str) -> i64 {
    execute(input, 12)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let ex = "cpy 2 a\ntgl a\ntgl a\ntgl a\ncpy 1 a\ndec a\ndec a\n";
        assert_eq!(execute(ex, 0), 3);
    }
}
