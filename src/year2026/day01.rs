//! # Day 1: Dusty Shed
//!
//! Counts how often each ID appears and ranks the IDs from most to least common. Part one
//! multiplies the first three, part two the last three.
use rustc_hash::FxHashMap;
use std::cmp::Reverse;

/// Distinct IDs, most common first. Ties are broken by ID so the order never depends on
/// hash map iteration order.
pub fn parse(input: &str) -> Vec<usize> {
    let mut counts = FxHashMap::default();
    for id in input.split_ascii_whitespace().map(|s| s.parse().unwrap()) {
        *counts.entry(id).or_insert(0) += 1;
    }
    let mut ranked: Vec<(usize, usize)> = counts.into_iter().collect();
    ranked.sort_unstable_by_key(|&(id, count)| (Reverse(count), id));
    ranked.into_iter().map(|(id, _)| id).collect()
}

pub fn part1(ids: &[usize]) -> usize {
    ids.iter().take(3).product()
}

pub fn part2(ids: &[usize]) -> usize {
    ids.iter().rev().take(3).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 193050);
    }
}
