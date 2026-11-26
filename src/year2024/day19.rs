//! # Day 19: Linen Layout
//!
//! Memoised recursion: the ways to make a design are the sum, over towel patterns it starts
//! with, of the ways to make the rest.
use std::collections::HashMap;

/// The available towel patterns and the desired designs.
pub struct Onsen {
    towel_patterns: Vec<String>,
    towels: Vec<String>,
}

pub fn parse(input: &str) -> Onsen {
    let (top, bottom) = input.split_once("\n\n").unwrap();
    Onsen {
        towel_patterns: top.split(',').map(|x| x.trim().to_string()).collect(),
        towels: bottom.lines().map(|x| x.trim().to_string()).collect(),
    }
}

pub fn part1(onsen: &Onsen) -> usize {
    let mut memo = HashMap::new();
    onsen
        .towels
        .iter()
        .filter(|towel| ways(&onsen.towel_patterns, towel, &mut memo) > 0)
        .count()
}

pub fn part2(onsen: &Onsen) -> u64 {
    let mut memo = HashMap::new();
    onsen
        .towels
        .iter()
        .map(|towel| ways(&onsen.towel_patterns, towel, &mut memo))
        .sum()
}

fn ways<'a>(towel_patterns: &[String], towel: &'a str, memo: &mut HashMap<&'a str, u64>) -> u64 {
    if towel.is_empty() {
        return 1;
    }
    if let Some(&count) = memo.get(towel) {
        return count;
    }
    let mut count = 0;
    for pattern in towel_patterns {
        if let Some(rest) = towel.strip_prefix(pattern.as_str()) {
            count += ways(towel_patterns, rest, memo);
        }
    }
    memo.insert(towel, count);
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
r, wr, b, g, bwu, rb, gb, br

brwrr
bggr
gbbr
rrbgbr
ubwu
bwurrg
brgr
bbrgwb";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 6);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 16);
    }
}
