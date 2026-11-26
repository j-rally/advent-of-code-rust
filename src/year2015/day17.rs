//! # Day 17: No Such Thing as Too Much
//!
//! Dynamic programming: `ways[k][v]` counts the combinations of exactly `k`
//! containers holding `v` liters, built up one container at a time.

use crate::util::parse::*;

const EGGNOG: usize = 150;

/// Container sizes in liters.
pub fn parse(input: &str) -> Vec<usize> {
    input.iter_unsigned().collect()
}

pub fn part1(sizes: &[usize]) -> u64 {
    count_all(sizes, EGGNOG)
}

pub fn part2(sizes: &[usize]) -> u64 {
    count_min(sizes, EGGNOG)
}

/// `ways(..)[k]` is the number of combinations of exactly `k` containers holding `target`.
fn ways(sizes: &[usize], target: usize) -> Vec<u64> {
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

fn count_all(sizes: &[usize], target: usize) -> u64 {
    ways(sizes, target).iter().sum()
}

fn count_min(sizes: &[usize], target: usize) -> u64 {
    ways(sizes, target)
        .into_iter()
        .find(|&w| w > 0)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let sizes = parse("20\n15\n10\n5\n5\n");
        assert_eq!(count_all(&sizes, 25), 4);
        assert_eq!(count_min(&sizes, 25), 3);
    }
}
