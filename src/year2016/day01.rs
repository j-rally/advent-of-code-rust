//! # Day 1: No Time for a Taxicab
//!
//! Walk the instructions keeping a heading; part 2 records every visited
//! block in a hash set and stops at the first repeat.

use crate::util::point::{ORIGIN, Point, UP};
use rustc_hash::FxHashSet;

/// Each step's turn (`b'L'` or `b'R'`) and distance.
pub fn parse(input: &str) -> Vec<(u8, i64)> {
    input
        .trim()
        .split(',')
        .map(|s| {
            let s = s.trim();
            (s.as_bytes()[0], s[1..].parse().unwrap())
        })
        .collect()
}

pub fn part1(steps: &[(u8, i64)]) -> i64 {
    let (mut pos, mut dir) = (ORIGIN, UP);
    for &(turn, n) in steps {
        dir = rotate(dir, turn);
        pos += dir * n;
    }
    pos.manhattan_distance(&ORIGIN)
}

pub fn part2(steps: &[(u8, i64)]) -> i64 {
    let (mut pos, mut dir) = (ORIGIN, UP);
    let mut seen = FxHashSet::default();
    seen.insert(pos);
    for &(turn, n) in steps {
        dir = rotate(dir, turn);
        for _ in 0..n {
            pos += dir;
            if !seen.insert(pos) {
                return pos.manhattan_distance(&ORIGIN);
            }
        }
    }
    unreachable!("no location is visited twice")
}

fn rotate(dir: Point, turn: u8) -> Point {
    if turn == b'R' {
        dir.clockwise()
    } else {
        dir.counter_clockwise()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(&parse("R2, L3")), 5);
        assert_eq!(part1(&parse("R2, R2, R2")), 2);
        assert_eq!(part1(&parse("R5, L5, R5, R3")), 12);
        assert_eq!(part2(&parse("R8, R4, R4, R8")), 4);
    }
}
