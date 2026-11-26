//! # Day 9: All in a Single Night
//!
//! Only a handful of locations, so try every permutation of routes and keep
//! the shortest and longest totals.

use itertools::Itertools;
use rustc_hash::FxHashMap;

fn distances(input: &str) -> (u32, u32) {
    let mut ids: FxHashMap<&str, usize> = FxHashMap::default();
    let mut edges = Vec::new();
    for line in input.lines() {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if let [a, "to", b, "=", d] = tokens.as_slice() {
            let n = ids.len();
            let a = *ids.entry(a).or_insert(n);
            let n = ids.len();
            let b = *ids.entry(b).or_insert(n);
            edges.push((a, b, d.parse::<u32>().unwrap()));
        }
    }
    let n = ids.len();
    let mut dist = vec![vec![0; n]; n];
    for (a, b, d) in edges {
        dist[a][b] = d;
        dist[b][a] = d;
    }
    let (mut lo, mut hi) = (u32::MAX, 0);
    for perm in (0..n).permutations(n) {
        let total: u32 = perm.windows(2).map(|w| dist[w[0]][w[1]]).sum();
        lo = lo.min(total);
        hi = hi.max(total);
    }
    (lo, hi)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    distances(input).0
}

pub fn part2(input: &str) -> u32 {
    distances(input).1
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str =
        "London to Dublin = 464\nLondon to Belfast = 518\nDublin to Belfast = 141\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE), 605);
        assert_eq!(part2(EXAMPLE), 982);
    }
}
