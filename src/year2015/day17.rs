//! # Day 17: No Such Thing as Too Much
//!
//! Dynamic programming: `ways[k][v]` counts the combinations of exactly `k`
//! containers holding `v` liters, built up one container at a time.

use crate::util::parse::*;

fn ways(input: &str, target: usize) -> Vec<u64> {
    let sizes: Vec<usize> = input.iter_unsigned().collect();
    let n = sizes.len();
    let mut dp = vec![vec![0u64; target + 1]; n + 1];
    dp[0][0] = 1;
    for (i, &s) in sizes.iter().enumerate() {
        for k in (0..=i).rev() {
            for v in (s..=target).rev() {
                dp[k + 1][v] += dp[k][v - s];
            }
        }
    }
    dp.iter().map(|row| row[target]).collect()
}

fn count_all(input: &str, target: usize) -> u64 {
    ways(input, target).iter().sum()
}

fn count_min(input: &str, target: usize) -> u64 {
    ways(input, target)
        .into_iter()
        .find(|&w| w > 0)
        .unwrap_or(0)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u64 {
    count_all(input, 150)
}

pub fn part2(input: &str) -> u64 {
    count_min(input, 150)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let input = "20\n15\n10\n5\n5\n";
        assert_eq!(count_all(input, 25), 4);
        assert_eq!(count_min(input, 25), 3);
    }
}
