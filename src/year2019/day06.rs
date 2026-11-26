//! # Day 6: Universal Orbit Map
//!
//! Builds a parent map of the orbit tree. Part 1 sums every object's depth; part 2 walks both
//! `YOU` and `SAN` up to their lowest common ancestor.
use std::collections::HashMap;

/// Maps each object to the object it orbits.
pub struct Orbits<'a> {
    parent: HashMap<&'a str, &'a str>,
}

pub fn parse(input: &str) -> Orbits<'_> {
    let parent = input
        .lines()
        .map(|line| {
            let (parent, child) = line.trim().split_once(')').unwrap();
            (child, parent)
        })
        .collect();
    Orbits { parent }
}

impl<'a> Orbits<'a> {
    /// The chain of objects from `node`'s parent up to `COM`.
    fn ancestors(&self, node: &'a str) -> impl Iterator<Item = &'a str> + '_ {
        std::iter::successors(self.parent.get(node).copied(), |n| {
            self.parent.get(n).copied()
        })
    }
}

pub fn part1(orbits: &Orbits<'_>) -> usize {
    let mut depth: HashMap<&str, usize> = HashMap::from([("COM", 0)]);
    let mut total = 0;
    for &node in orbits.parent.keys() {
        // Walk up until an object with a known depth, then fill in the chain on the way back.
        let mut chain = vec![node];
        let mut current = node;
        while !depth.contains_key(current) {
            current = orbits.parent[current];
            chain.push(current);
        }
        let mut d = depth[chain.pop().unwrap()];
        for &n in chain.iter().rev() {
            d += 1;
            depth.insert(n, d);
        }
        total += depth[node];
    }
    total
}

pub fn part2(orbits: &Orbits<'_>) -> usize {
    let you: Vec<&str> = orbits.ancestors("YOU").collect();
    let san: HashMap<&str, usize> = orbits
        .ancestors("SAN")
        .enumerate()
        .map(|(i, n)| (n, i))
        .collect();
    you.iter()
        .enumerate()
        .find_map(|(i, n)| san.get(n).map(|j| i + j))
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "COM)B
B)C
C)D
D)E
E)F
B)G
G)H
D)I
E)J
J)K
K)L
";

    #[test]
    fn part1_test() {
        assert_eq!(part1(&parse(EXAMPLE)), 42);
    }

    #[test]
    fn part2_test() {
        let input = format!("{EXAMPLE}K)YOU\nI)SAN");
        assert_eq!(part2(&parse(&input)), 4);
    }
}
