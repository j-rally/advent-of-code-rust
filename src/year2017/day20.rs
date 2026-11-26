//! # Day 20: Particle Swarm
//!
//! Part 1 evaluates each particle's closed-form position at a very large time, where
//! acceleration (then velocity) dominates. Part 2 simulates ticks, removing collisions,
//! until no collision has happened for a long stretch.

use rustc_hash::FxHashMap;

type Particle = [i64; 9];

fn read_input(input: &str) -> Vec<Particle> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let nums: Vec<i64> = l
                .split(|c: char| !(c.is_ascii_digit() || c == '-'))
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            nums.try_into().unwrap()
        })
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let t: i64 = 1_000_000;
    read_input(input)
        .iter()
        .enumerate()
        .min_by_key(|(_, p)| {
            (0..3)
                .map(|i| (p[i] + p[3 + i] * t + p[6 + i] * t * (t + 1) / 2).abs())
                .sum::<i64>()
        })
        .unwrap()
        .0
}

pub fn part2(input: &str) -> usize {
    let mut particles = read_input(input);
    let mut quiet = 0;
    while quiet < 200 && particles.len() > 1 {
        let mut counts: FxHashMap<[i64; 3], usize> = FxHashMap::default();
        for p in particles.iter_mut() {
            for i in 0..3 {
                p[3 + i] += p[6 + i];
                p[i] += p[3 + i];
            }
            *counts.entry([p[0], p[1], p[2]]).or_insert(0) += 1;
        }
        let before = particles.len();
        particles.retain(|p| counts[&[p[0], p[1], p[2]]] == 1);
        if particles.len() == before {
            quiet += 1;
        } else {
            quiet = 0;
        }
    }
    particles.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let p1 = "p=< 3,0,0>, v=< 2,0,0>, a=<-1,0,0>\np=< 4,0,0>, v=< 0,0,0>, a=<-2,0,0>\n";
        assert_eq!(part1(p1), 0);
        let p2 = "p=<-6,0,0>, v=< 3,0,0>, a=< 0,0,0>
p=<-4,0,0>, v=< 2,0,0>, a=< 0,0,0>
p=<-2,0,0>, v=< 1,0,0>, a=< 0,0,0>
p=< 3,0,0>, v=<-1,0,0>, a=< 0,0,0>
";
        assert_eq!(part2(p2), 1);
    }
}
