//! # Day 24: It Hangs in the Balance
//!
//! For increasing group sizes, list every combination summing to a third (or
//! quarter) of the total, sorted by quantum entanglement, and return the first
//! whose remaining packages can still be split into equal groups.

use crate::util::parse::*;
use itertools::Itertools;

/// Package weights.
pub fn parse(input: &str) -> Vec<u64> {
    input.iter_unsigned().collect()
}

pub fn part1(weights: &[u64]) -> u64 {
    balance(weights, 3)
}

pub fn part2(weights: &[u64]) -> u64 {
    balance(weights, 4)
}

/// Smallest quantum entanglement of a minimal first group when splitting into `groups`.
fn balance(weights: &[u64], groups: u64) -> u64 {
    let target = weights.iter().sum::<u64>() / groups;
    for size in 1..=weights.len() {
        let mut candidates: Vec<(u64, Vec<usize>)> = (0..weights.len())
            .combinations(size)
            .filter(|c| c.iter().map(|&i| weights[i]).sum::<u64>() == target)
            .map(|c| (c.iter().map(|&i| weights[i]).product(), c))
            .collect();
        candidates.sort_unstable();
        for (qe, chosen) in candidates {
            let rest: Vec<u64> = (0..weights.len())
                .filter(|i| !chosen.contains(i))
                .map(|i| weights[i])
                .collect();
            if can_split(&rest, groups as usize - 1, target) {
                return qe;
            }
        }
    }
    unreachable!("no valid arrangement")
}

/// Can `items` be split into `parts` groups each summing to `target`?
fn can_split(items: &[u64], parts: usize, target: u64) -> bool {
    if parts <= 1 {
        return items.iter().sum::<u64>() == target * parts as u64;
    }
    fn find(
        items: &[u64],
        used: &mut Vec<bool>,
        start: usize,
        left: u64,
        parts: usize,
        target: u64,
    ) -> bool {
        if left == 0 {
            let rest: Vec<u64> = items
                .iter()
                .zip(used.iter())
                .filter(|&(_, &u)| !u)
                .map(|(&x, _)| x)
                .collect();
            return can_split(&rest, parts - 1, target);
        }
        for i in start..items.len() {
            if !used[i] && items[i] <= left {
                used[i] = true;
                if find(items, used, i + 1, left - items[i], parts, target) {
                    return true;
                }
                used[i] = false;
            }
        }
        false
    }
    find(
        items,
        &mut vec![false; items.len()],
        0,
        target,
        parts,
        target,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "1\n2\n3\n4\n5\n7\n8\n9\n10\n11\n";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 99);
        assert_eq!(part2(&parse(EXAMPLE)), 44);
    }
}
