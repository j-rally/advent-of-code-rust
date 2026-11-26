//! # Day 9: Rope Bridge
//!
//! Simulate the knots step by step; each knot moves one step (with signum) toward
//! its predecessor when they are no longer touching.

use rustc_hash::FxHashSet;

fn simulate(input: &str, knots: usize) -> usize {
    let mut rope = vec![(0i32, 0i32); knots];
    let mut seen = FxHashSet::default();
    seen.insert((0, 0));
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (d, n) = line.split_once(' ').unwrap();
        let (dx, dy) = match d {
            "R" => (1, 0),
            "L" => (-1, 0),
            "U" => (0, 1),
            _ => (0, -1),
        };
        for _ in 0..n.parse::<u32>().unwrap() {
            rope[0].0 += dx;
            rope[0].1 += dy;
            for i in 1..knots {
                let (hx, hy) = rope[i - 1];
                let (tx, ty) = &mut rope[i];
                if (hx - *tx).abs() > 1 || (hy - *ty).abs() > 1 {
                    *tx += (hx - *tx).signum();
                    *ty += (hy - *ty).signum();
                }
            }
            seen.insert(rope[knots - 1]);
        }
    }
    seen.len()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    simulate(input, 2)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    simulate(input, 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let small = "R 4\nU 4\nL 3\nD 1\nR 4\nD 1\nL 5\nR 2\n";
        let large = "R 5\nU 8\nL 8\nD 3\nR 17\nD 10\nL 25\nU 20\n";
        assert_eq!(part1(small).to_string(), "13");
        assert_eq!(part2(small).to_string(), "1");
        assert_eq!(part2(large).to_string(), "36");
    }
}
