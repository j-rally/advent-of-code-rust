//! # Day 15: Dueling Generators
//!
//! Straight simulation of both Lehmer generators, using the Mersenne prime `2^31 - 1`
//! to replace the modulo with a shift and add.

const MOD: u64 = 0x7fff_ffff;
const FACTOR_A: u64 = 16807;
const FACTOR_B: u64 = 48271;

fn read_input(input: &str) -> (u64, u64) {
    let mut nums = input
        .split_whitespace()
        .filter_map(|w| w.parse::<u64>().ok());
    (nums.next().unwrap(), nums.next().unwrap())
}

#[inline]
fn next(x: u64, factor: u64) -> u64 {
    let p = x * factor;
    let r = (p & MOD) + (p >> 31);
    if r >= MOD {
        r - MOD
    } else {
        r
    }
}

#[inline]
fn next_multiple(mut x: u64, factor: u64, mask: u64) -> u64 {
    loop {
        x = next(x, factor);
        if x & mask == 0 {
            return x;
        }
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let (mut a, mut b) = read_input(input);
    let mut count = 0;
    for _ in 0..40_000_000 {
        a = next(a, FACTOR_A);
        b = next(b, FACTOR_B);
        count += usize::from(a & 0xffff == b & 0xffff);
    }
    count
}

pub fn part2(input: &str) -> usize {
    let (mut a, mut b) = read_input(input);
    let mut count = 0;
    for _ in 0..5_000_000 {
        a = next_multiple(a, FACTOR_A, 3);
        b = next_multiple(b, FACTOR_B, 7);
        count += usize::from(a & 0xffff == b & 0xffff);
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Generator A starts with 65\nGenerator B starts with 8921\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE), 588);
        assert_eq!(part2(EXAMPLE), 309);
    }
}
