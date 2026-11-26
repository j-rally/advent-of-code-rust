//! # Day 3: Perfectly Spherical Houses in a Vacuum
//!
//! Track visited coordinates in a hash set. In part 2 the moves alternate
//! between Santa and Robo-Santa.

use crate::util::point::{ORIGIN, Point};
use rustc_hash::FxHashSet;

/// The sequence of moves as direction vectors.
pub fn parse(input: &str) -> Vec<Point> {
    input.bytes().filter_map(Point::from_direction).collect()
}

pub fn part1(moves: &[Point]) -> usize {
    visit(moves, 1)
}

pub fn part2(moves: &[Point]) -> usize {
    visit(moves, 2)
}

/// Number of distinct houses visited when `walkers` take turns following `moves`.
fn visit(moves: &[Point], walkers: usize) -> usize {
    let mut positions = vec![ORIGIN; walkers];
    let mut seen = FxHashSet::default();
    seen.insert(ORIGIN);
    for (i, &step) in moves.iter().enumerate() {
        let p = &mut positions[i % walkers];
        *p += step;
        seen.insert(*p);
    }
    seen.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(">")), 2);
        assert_eq!(part1(&parse("^>v<")), 4);
        assert_eq!(part1(&parse("^v^v^v^v^v")), 2);
        assert_eq!(part2(&parse("^v")), 3);
        assert_eq!(part2(&parse("^>v<")), 3);
        assert_eq!(part2(&parse("^v^v^v^v^v")), 11);
    }
}
