//! # Day 6: Memory Reallocation
//!
//! Simulate redistribution cycles, remembering the step at which each configuration was
//! first seen. Part 1 is the step of the first repeat, part 2 the length of the loop.

use rustc_hash::FxHashMap;

fn solve(input: &str) -> (usize, usize) {
    let mut banks: Vec<u32> = input
        .split_whitespace()
        .map(|n| n.parse().unwrap())
        .collect();
    let n = banks.len();
    let mut seen: FxHashMap<Vec<u32>, usize> = FxHashMap::default();
    let mut step = 0;
    loop {
        if let Some(&first) = seen.get(&banks) {
            return (step, step - first);
        }
        seen.insert(banks.clone(), step);
        // First index holding the maximum (max_by_key keeps the last, so iterate reversed).
        let (idx, &max) = banks
            .iter()
            .enumerate()
            .rev()
            .max_by_key(|&(_, v)| *v)
            .unwrap();
        banks[idx] = 0;
        for i in 1..=max as usize {
            banks[(idx + i) % n] += 1;
        }
        step += 1;
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    solve(input).0
}

pub fn part2(input: &str) -> usize {
    solve(input).1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("0 2 7 0"), 5);
        assert_eq!(part2("0 2 7 0"), 4);
    }
}
