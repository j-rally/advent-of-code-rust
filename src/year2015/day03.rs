//! # Day 3: Perfectly Spherical Houses in a Vacuum
//!
//! Track visited coordinates in a hash set. In part 2 the moves alternate
//! between Santa and Robo-Santa.

use rustc_hash::FxHashSet;

fn visit(input: &str, walkers: usize) -> usize {
    let mut positions = vec![(0i32, 0i32); walkers];
    let mut seen = FxHashSet::default();
    seen.insert((0, 0));
    for (i, b) in input.trim().bytes().enumerate() {
        let p = &mut positions[i % walkers];
        match b {
            b'^' => p.1 -= 1,
            b'v' => p.1 += 1,
            b'<' => p.0 -= 1,
            b'>' => p.0 += 1,
            _ => continue,
        }
        seen.insert(*p);
    }
    seen.len()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    visit(input, 1)
}

pub fn part2(input: &str) -> usize {
    visit(input, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(">"), 2);
        assert_eq!(part1("^>v<"), 4);
        assert_eq!(part1("^v^v^v^v^v"), 2);
        assert_eq!(part2("^v"), 3);
        assert_eq!(part2("^>v<"), 3);
        assert_eq!(part2("^v^v^v^v^v"), 11);
    }
}
