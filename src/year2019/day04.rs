//! # Day 4: Secure Container
//!
//! Brute forces every number in the range, checking digits are non-decreasing and contain a
//! repeated pair (part 2: a pair that is not part of a longer run).
use std::ops::RangeInclusive;

pub fn parse(input: &str) -> RangeInclusive<u32> {
    let (left, right) = input.trim().split_once('-').unwrap();
    left.trim().parse().unwrap()..=right.trim().parse().unwrap()
}

pub fn part1(range: &RangeInclusive<u32>) -> usize {
    range
        .clone()
        .filter(|&i| increasing_digits(i) && has_double(i))
        .count()
}

pub fn part2(range: &RangeInclusive<u32>) -> usize {
    range
        .clone()
        .filter(|&i| increasing_digits(i) && has_exact_double(i))
        .count()
}

fn digits(num: u32) -> impl Iterator<Item = u32> {
    num.to_string()
        .into_bytes()
        .into_iter()
        .map(|b| u32::from(b - b'0'))
}

fn increasing_digits(num: u32) -> bool {
    let mut prev = 0;
    for digit in digits(num) {
        if digit < prev {
            return false;
        }
        prev = digit;
    }
    true
}

fn has_double(num: u32) -> bool {
    let mut prev = 10;
    for digit in digits(num) {
        if digit == prev {
            return true;
        }
        prev = digit;
    }
    false
}

fn has_exact_double(num: u32) -> bool {
    let mut prev = 10;
    let mut count = 1;
    for digit in digits(num) {
        if digit == prev {
            count += 1;
        } else {
            if count == 2 {
                return true;
            }
            count = 1;
        }
        prev = digit;
    }
    count == 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules() {
        assert!(increasing_digits(111111) && has_double(111111));
        assert!(!increasing_digits(223450));
        assert!(!has_double(123789));
        assert!(has_exact_double(112233));
        assert!(!has_exact_double(123444));
        assert!(has_exact_double(111122));
    }

    #[test]
    fn ranges() {
        assert_eq!(part1(&parse("111110-111112")), 2);
        assert_eq!(part2(&parse("111120-111122")), 1);
    }
}
