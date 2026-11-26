//! # Day 20: Firewall Rules
//!
//! Sort the blocked ranges by start and sweep once, tracking the first allowed
//! address and the size of every gap between merged ranges.

fn sweep(input: &str, max: u64) -> (u64, u64) {
    let mut ranges: Vec<(u64, u64)> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (a, b) = l.trim().split_once('-').unwrap();
            (a.parse().unwrap(), b.parse().unwrap())
        })
        .collect();
    ranges.sort_unstable();
    let (mut next, mut first, mut allowed) = (0u64, None, 0);
    for (lo, hi) in ranges {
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

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u64 {
    sweep(input, u32::MAX as u64).0
}

pub fn part2(input: &str) -> u64 {
    sweep(input, u32::MAX as u64).1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(sweep("5-8\n0-2\n4-7\n", 9), (3, 2));
    }
}
