//! # Day 1: Historian Hysteria
//!
//! Part 1 sorts both columns and sums the pairwise differences; part 2 counts how often each
//! right-hand number occurs and weights the left-hand numbers by that count.
use std::collections::HashMap;

/// The left and right location-ID columns.
pub struct Input {
    lefts: Vec<i32>,
    rights: Vec<i32>,
}

pub fn parse(input: &str) -> Input {
    let mut lefts = vec![];
    let mut rights = vec![];
    for l in input.lines() {
        let mut ans = l.split_whitespace();
        lefts.push(ans.next().unwrap().parse::<i32>().unwrap());
        rights.push(ans.next().unwrap().parse::<i32>().unwrap());
        assert!(ans.next().is_none());
    }
    Input { lefts, rights }
}

pub fn part1(input: &Input) -> usize {
    let mut lefts = input.lefts.clone();
    let mut rights = input.rights.clone();
    lefts.sort_unstable();
    rights.sort_unstable();

    let mut diffs = 0;
    for (left, right) in lefts.iter().zip(rights) {
        diffs += (right - left).abs();
    }

    diffs as usize
}

pub fn part2(input: &Input) -> u32 {
    let mut num_found = HashMap::new();
    for item in &input.rights {
        *num_found.entry(item).or_insert(0) += 1;
    }

    let mut diffs = 0;
    for left in &input.lefts {
        diffs += left * num_found.get(left).unwrap_or(&0);
    }
    diffs as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
3   4
4   3
2   5
1   3
3   9
3   3";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 11);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 31);
    }
}
