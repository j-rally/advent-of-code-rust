//! # Day 9: Encoding Error
//!
//! Part 1 checks each number against all pairs in the preceding window. Part 2 uses a
//! sliding window (all numbers are positive) to find the contiguous range.
fn read_input(input: &str) -> Vec<u64> {
    input
        .split_ascii_whitespace()
        .map(|s| s.parse().unwrap())
        .collect()
}

fn invalid(nums: &[u64], preamble: usize) -> u64 {
    nums.windows(preamble + 1)
        .find(|w| {
            let (prev, &[target]) = w.split_at(preamble) else {
                unreachable!()
            };
            !prev
                .iter()
                .enumerate()
                .any(|(i, &a)| prev[i + 1..].iter().any(|&b| a != b && a + b == target))
        })
        .map(|w| w[preamble])
        .unwrap()
}

fn weakness(nums: &[u64], preamble: usize) -> u64 {
    let target = invalid(nums, preamble);
    let (mut lo, mut sum) = (0, 0);
    for hi in 0..nums.len() {
        sum += nums[hi];
        while sum > target && lo < hi {
            sum -= nums[lo];
            lo += 1;
        }
        if sum == target && hi > lo {
            let range = &nums[lo..=hi];
            return range.iter().min().unwrap() + range.iter().max().unwrap();
        }
    }
    unreachable!()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    invalid(&read_input(input), 25)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    weakness(&read_input(input), 25)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "35 20 15 25 47 40 62 55 65 95 102 117 150 182 127 219 299 277 309 576";

    #[test]
    fn examples() {
        let nums = read_input(EXAMPLE);
        assert_eq!(invalid(&nums, 5), 127);
        assert_eq!(weakness(&nums, 5), 62);
    }
}
