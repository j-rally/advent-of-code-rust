//! # Day 9: Rope Bridge
//!
//! Simulate the knots step by step; each knot moves one step (with signum) toward
//! its predecessor when they are no longer touching.

use crate::util::point::{ORIGIN, Point};
use rustc_hash::FxHashSet;

/// `(direction, steps)` per motion.
pub fn parse(input: &str) -> Vec<(Point, u32)> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let (d, n) = line.split_once(' ').unwrap();
            (
                Point::from_direction(d.as_bytes()[0]).unwrap(),
                n.parse().unwrap(),
            )
        })
        .collect()
}

fn simulate(motions: &[(Point, u32)], knots: usize) -> usize {
    let mut rope = vec![ORIGIN; knots];
    let mut seen = FxHashSet::default();
    seen.insert(ORIGIN);
    for &(dir, n) in motions {
        for _ in 0..n {
            rope[0] += dir;
            for i in 1..knots {
                let head = rope[i - 1];
                let tail = &mut rope[i];
                if (head.x - tail.x).abs() > 1 || (head.y - tail.y).abs() > 1 {
                    tail.x += (head.x - tail.x).signum();
                    tail.y += (head.y - tail.y).signum();
                }
            }
            seen.insert(rope[knots - 1]);
        }
    }
    seen.len()
}

pub fn part1(input: &[(Point, u32)]) -> impl std::fmt::Display + use<> {
    simulate(input, 2)
}

pub fn part2(input: &[(Point, u32)]) -> impl std::fmt::Display + use<> {
    simulate(input, 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let small = "R 4\nU 4\nL 3\nD 1\nR 4\nD 1\nL 5\nR 2\n";
        let large = "R 5\nU 8\nL 8\nD 3\nR 17\nD 10\nL 25\nU 20\n";
        assert_eq!(part1(&parse(small)).to_string(), "13");
        assert_eq!(part2(&parse(small)).to_string(), "1");
        assert_eq!(part2(&parse(large)).to_string(), "36");
    }
}
