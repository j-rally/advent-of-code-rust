//! # Day 1: Dusty Shed

use std::cmp::Reverse;
use std::collections::HashMap;
use std::iter::Map;

/// Parsed once, then shared by both parts.
pub fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

pub fn part1(input: &[&str]) -> usize {
    let mut freq = HashMap::new();
    input
        .iter()
        .map(|line| line.parse::<usize>().unwrap())
        .for_each(|n| {
            *freq.entry(n).or_insert(0) += 1;
        });

    // 1. Move (key, count) pairs into a Vec so they can be sorted
    let mut counts: Vec<(usize, usize)> = freq.into_iter().collect();

    // 2. Sort descending by count (the second tuple element)
    counts.sort_by_key(|&(_id, count)| Reverse(count));

    // 3. Take the top 3
    let top_3: Vec<(usize, usize)> = counts.into_iter().take(3).collect();

    println!("{:?}", top_3); // [(10, 3), (20, 2), (30, 1)]

    let mut sum = 1;
    top_3.iter().for_each(|&(id, count)| {
        sum *= id;
    });

    sum
}

pub fn part2(input: &[&str]) -> usize {
    let mut freq = HashMap::new();
    input
        .iter()
        .map(|line| line.parse::<usize>().unwrap())
        .for_each(|n| {
            *freq.entry(n).or_insert(0) += 1;
        });

    // 1. Move (key, count) pairs into a Vec so they can be sorted
    let mut counts: Vec<(usize, usize)> = freq.into_iter().collect();

    // 2. Sort asc by count (the second tuple element)
    counts.sort_by_key(|&(_id, count)| count);

    // 3. Take the top 3
    let top_3: Vec<(usize, usize)> = counts.into_iter().take(3).collect();

    println!("{:?}", top_3); // [(10, 3), (20, 2), (30, 1)]

    let mut sum = 1;
    top_3.iter().for_each(|&(id, count)| {
        sum *= id;
    });

    sum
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
    #[ignore = "fill in the expected example answer"]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 0);
    }

    #[test]
    #[ignore = "fill in the expected example answer"]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 0);
    }
}
