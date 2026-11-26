//! # Day 9: All in a Single Night
//!
//! Only a handful of locations, so try every permutation of routes and keep
//! the shortest and longest totals.

use itertools::Itertools;
use rustc_hash::FxHashMap;

/// Symmetric matrix of distances between locations.
pub fn parse(input: &str) -> Vec<Vec<u32>> {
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
    dist
}

pub fn part1(dist: &[Vec<u32>]) -> u32 {
    routes(dist).min().unwrap()
}

pub fn part2(dist: &[Vec<u32>]) -> u32 {
    routes(dist).max().unwrap()
}

/// Total length of every route visiting each location once.
fn routes(dist: &[Vec<u32>]) -> impl Iterator<Item = u32> + '_ {
    let n = dist.len();
    (0..n)
        .permutations(n)
        .map(|perm| perm.windows(2).map(|w| dist[w[0]][w[1]]).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str =
        "London to Dublin = 464\nLondon to Belfast = 518\nDublin to Belfast = 141\n";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 605);
        assert_eq!(part2(&parse(EXAMPLE)), 982);
    }
}
