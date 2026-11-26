//! # Day 3: Binary Diagnostic
//!
//! Count ones per bit column for gamma/epsilon. For the ratings, repeatedly filter the list by
//! the most (or least) common bit at each position until one number remains.

fn read_input(input: &str) -> (Vec<u32>, usize) {
    let lines: Vec<&str> = input.split_ascii_whitespace().collect();
    let width = lines[0].len();
    let nums = lines
        .iter()
        .map(|l| u32::from_str_radix(l, 2).unwrap())
        .collect();
    (nums, width)
}

fn ones(nums: &[u32], bit: usize) -> usize {
    nums.iter().filter(|&&n| n >> bit & 1 == 1).count()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let (nums, width) = read_input(input);
    let mut gamma = 0;
    for bit in 0..width {
        if 2 * ones(&nums, bit) > nums.len() {
            gamma |= 1 << bit;
        }
    }
    let epsilon = !gamma & ((1 << width) - 1);
    gamma * epsilon
}

fn rating(mut nums: Vec<u32>, width: usize, most: bool) -> u32 {
    for bit in (0..width).rev() {
        if nums.len() == 1 {
            break;
        }
        let one = ones(&nums, bit);
        let keep_ones = (2 * one >= nums.len()) == most;
        nums.retain(|&n| (n >> bit & 1 == 1) == keep_ones);
    }
    nums[0]
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let (nums, width) = read_input(input);
    rating(nums.clone(), width, true) * rating(nums, width, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str =
        "00100\n11110\n10110\n10111\n10101\n01111\n00111\n11100\n10000\n11001\n00010\n01010\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "198");
        assert_eq!(part2(EXAMPLE).to_string(), "230");
    }
}
