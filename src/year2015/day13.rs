//! # Day 13: Knights of the Dinner Table
//!
//! Build a symmetric happiness matrix, fix the first guest's seat and try every
//! permutation of the rest. Part 2 adds a neutral guest (yourself).

use itertools::Itertools;
use rustc_hash::FxHashMap;

fn read_input(input: &str) -> Vec<Vec<i32>> {
    let mut ids: FxHashMap<&str, usize> = FxHashMap::default();
    let mut pairs = Vec::new();
    for line in input.lines() {
        let t: Vec<&str> = line.split_whitespace().collect();
        if t.len() < 11 {
            continue;
        }
        let n = ids.len();
        let a = *ids.entry(t[0]).or_insert(n);
        let n = ids.len();
        let b = *ids.entry(t[10].trim_end_matches('.')).or_insert(n);
        let v: i32 = t[3].parse().unwrap();
        pairs.push((a, b, if t[2] == "lose" { -v } else { v }));
    }
    let n = ids.len();
    let mut m = vec![vec![0; n]; n];
    for (a, b, v) in pairs {
        m[a][b] += v;
        m[b][a] += v;
    }
    m
}

fn best(m: &[Vec<i32>]) -> i32 {
    let n = m.len();
    (1..n)
        .permutations(n - 1)
        .map(|p| {
            let mut total = m[0][p[0]] + m[p[n - 2]][0];
            total += p.windows(2).map(|w| m[w[0]][w[1]]).sum::<i32>();
            total
        })
        .max()
        .unwrap()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i32 {
    best(&read_input(input))
}

pub fn part2(input: &str) -> i32 {
    let mut m = read_input(input);
    for row in &mut m {
        row.push(0);
    }
    m.push(vec![0; m.len() + 1]);
    best(&m)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Alice would gain 54 happiness units by sitting next to Bob.
Alice would lose 79 happiness units by sitting next to Carol.
Alice would lose 2 happiness units by sitting next to David.
Bob would gain 83 happiness units by sitting next to Alice.
Bob would lose 7 happiness units by sitting next to Carol.
Bob would lose 63 happiness units by sitting next to David.
Carol would lose 62 happiness units by sitting next to Alice.
Carol would gain 60 happiness units by sitting next to Bob.
Carol would gain 55 happiness units by sitting next to David.
David would gain 46 happiness units by sitting next to Alice.
David would lose 7 happiness units by sitting next to Bob.
David would gain 41 happiness units by sitting next to Carol.
";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE), 330);
    }
}
