//! # Day 20: Firewall Rules
//!
//! Sort the blocked ranges by start and sweep once, tracking the first allowed
//! address and the size of every gap between merged ranges.

const MAX: u64 = u32::MAX as u64;

/// The blocked ranges (inclusive), sorted by start.
pub fn parse(input: &str) -> Vec<(u64, u64)> {
    let mut ranges: Vec<(u64, u64)> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (a, b) = l.trim().split_once('-').unwrap();
            (a.parse().unwrap(), b.parse().unwrap())
        })
        .collect();
    ranges.sort_unstable();
    ranges
}

pub fn part1(ranges: &[(u64, u64)]) -> u64 {
    sweep(ranges, MAX).0
}

pub fn part2(ranges: &[(u64, u64)]) -> u64 {
    sweep(ranges, MAX).1
}

/// The lowest allowed address and the number of allowed addresses in `0..=max`.
fn sweep(ranges: &[(u64, u64)], max: u64) -> (u64, u64) {
    let (mut next, mut first, mut allowed) = (0u64, None, 0);
    for &(lo, hi) in ranges {
        if lo > next {
            first.get_or_insert(next);
            allowed += lo - next;
        }
        next = next.max(hi + 1);
    }
    if next <= max {
        first.get_or_insert(next);
        allowed += max + 1 - next;
    }
    (first.unwrap(), allowed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(sweep(&parse("5-8\n0-2\n4-7\n"), 9), (3, 2));
    }
}
