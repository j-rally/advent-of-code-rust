//! # Day 14: Reindeer Olympics
//!
//! Part 1 computes each reindeer's distance in closed form. Part 2 simulates
//! second by second, awarding a point to every reindeer currently in the lead.

use crate::util::parse::*;

const RACE: u32 = 2503;

/// Each reindeer's `[speed, fly time, rest time]`.
pub fn parse(input: &str) -> Vec<[u32; 3]> {
    input
        .lines()
        .filter_map(|l| {
            let n: Vec<u32> = l.iter_unsigned().collect();
            (n.len() == 3).then(|| [n[0], n[1], n[2]])
        })
        .collect()
}

pub fn part1(deer: &[[u32; 3]]) -> u32 {
    furthest(deer, RACE)
}

pub fn part2(deer: &[[u32; 3]]) -> u32 {
    points(deer, RACE)
}

fn distance([speed, fly, rest]: [u32; 3], t: u32) -> u32 {
    let cycle = fly + rest;
    speed * (t / cycle * fly + (t % cycle).min(fly))
}

fn furthest(deer: &[[u32; 3]], t: u32) -> u32 {
    deer.iter().map(|&r| distance(r, t)).max().unwrap()
}

fn points(deer: &[[u32; 3]], t: u32) -> u32 {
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

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Comet can fly 14 km/s for 10 seconds, but then must rest for 127 seconds.
Dancer can fly 16 km/s for 11 seconds, but then must rest for 162 seconds.
";

    #[test]
    fn examples() {
        let deer = parse(EXAMPLE);
        assert_eq!(furthest(&deer, 1000), 1120);
        assert_eq!(points(&deer, 1000), 689);
    }
}
