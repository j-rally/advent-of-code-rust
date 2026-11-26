//! # Day 14: Reindeer Olympics
//!
//! Part 1 computes each reindeer's distance in closed form. Part 2 simulates
//! second by second, awarding a point to every reindeer currently in the lead.

use crate::util::parse::*;

const RACE: u32 = 2503;

fn read_input(input: &str) -> Vec<[u32; 3]> {
    input
        .lines()
        .filter_map(|l| {
            let n: Vec<u32> = l.iter_unsigned().collect();
            (n.len() == 3).then(|| [n[0], n[1], n[2]])
        })
        .collect()
}

fn distance([speed, fly, rest]: [u32; 3], t: u32) -> u32 {
    let cycle = fly + rest;
    speed * (t / cycle * fly + (t % cycle).min(fly))
}

fn furthest(input: &str, t: u32) -> u32 {
    read_input(input)
        .into_iter()
        .map(|r| distance(r, t))
        .max()
        .unwrap()
}

fn points(input: &str, t: u32) -> u32 {
    let deer = read_input(input);
    let mut score = vec![0; deer.len()];
    for s in 1..=t {
        let d: Vec<u32> = deer.iter().map(|&r| distance(r, s)).collect();
        let lead = *d.iter().max().unwrap();
        for (i, &x) in d.iter().enumerate() {
            if x == lead {
                score[i] += 1;
            }
        }
    }
    score.into_iter().max().unwrap()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    furthest(input, RACE)
}

pub fn part2(input: &str) -> u32 {
    points(input, RACE)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Comet can fly 14 km/s for 10 seconds, but then must rest for 127 seconds.
Dancer can fly 16 km/s for 11 seconds, but then must rest for 162 seconds.
";

    #[test]
    fn examples() {
        assert_eq!(furthest(EXAMPLE, 1000), 1120);
        assert_eq!(points(EXAMPLE, 1000), 689);
    }
}
