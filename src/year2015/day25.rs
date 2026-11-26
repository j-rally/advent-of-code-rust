//! # Day 25: Let It Snow
//!
//! Convert (row, column) to its position along the diagonals, then jump
//! straight to that code with modular exponentiation.

use crate::util::parse::*;

const FIRST: u64 = 20151125;
const MUL: u64 = 252533;
const MOD: u64 = 33554393;

fn pow_mod(mut base: u64, mut exp: u64) -> u64 {
    let mut result = 1;
    base %= MOD;
    while exp > 0 {
        if exp & 1 == 1 {
            result = result * base % MOD;
        }
        base = base * base % MOD;
        exp >>= 1;
    }
    result
}

fn code(row: u64, col: u64) -> u64 {
    let diagonal = row + col - 1;
    let index = diagonal * (diagonal - 1) / 2 + col;
    FIRST * pow_mod(MUL, index - 1) % MOD
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u64 {
    let n: Vec<u64> = input.iter_unsigned().collect();
    code(n[0], n[1])
}

pub fn part2(_input: &str) -> &'static str {
    "Merry Christmas!"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(code(1, 1), 20151125);
        assert_eq!(code(4, 2), 32451966);
        assert_eq!(code(1, 6), 33511524);
        assert_eq!(code(6, 6), 27995004);
    }
}
