//! # Day 1: No Time for a Taxicab
//!
//! Walk the instructions keeping a heading; part 2 records every visited
//! block in a hash set and stops at the first repeat.

use rustc_hash::FxHashSet;

fn steps(input: &str) -> impl Iterator<Item = (u8, i32)> + '_ {
    input.trim().split(',').map(|s| {
        let s = s.trim();
        (s.as_bytes()[0], s[1..].parse().unwrap())
    })
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i32 {
    let (mut x, mut y, mut dx, mut dy) = (0i32, 0i32, 0i32, 1i32);
    for (turn, n) in steps(input) {
        (dx, dy) = if turn == b'R' { (dy, -dx) } else { (-dy, dx) };
        x += dx * n;
        y += dy * n;
    }
    x.abs() + y.abs()
}

pub fn part2(input: &str) -> i32 {
    let (mut x, mut y, mut dx, mut dy) = (0i32, 0i32, 0i32, 1i32);
    let mut seen = FxHashSet::default();
    seen.insert((0, 0));
    for (turn, n) in steps(input) {
        (dx, dy) = if turn == b'R' { (dy, -dx) } else { (-dy, dx) };
        for _ in 0..n {
            x += dx;
            y += dy;
            if !seen.insert((x, y)) {
                return x.abs() + y.abs();
            }
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("R2, L3"), 5);
        assert_eq!(part1("R2, R2, R2"), 2);
        assert_eq!(part1("R5, L5, R5, R3"), 12);
        assert_eq!(part2("R8, R4, R4, R8"), 4);
    }
}
