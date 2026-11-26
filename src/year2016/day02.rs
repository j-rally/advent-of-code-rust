//! # Day 2: Bathroom Security
//!
//! Model each keypad as a grid of bytes with spaces for invalid cells and
//! only move when the destination is a real key.

use crate::util::grid::Grid;
use crate::util::point::Point;

/// The moves for each digit of the code.
pub fn parse(input: &str) -> Vec<Vec<Point>> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| line.bytes().filter_map(Point::from_direction).collect())
        .collect()
}

pub fn part1(lines: &[Vec<Point>]) -> String {
    solve(lines, "123\n456\n789", Point::new(1, 1))
}

pub fn part2(lines: &[Vec<Point>]) -> String {
    solve(
        lines,
        "  1  \n 234 \n56789\n ABC \n  D  ",
        Point::new(0, 2),
    )
}

/// Follows the moves on `keypad` (spaces are gaps) and returns the keys pressed.
fn solve(lines: &[Vec<Point>], keypad: &str, start: Point) -> String {
    let pad = Grid::parse(keypad);
    let mut pos = start;
    let mut out = String::new();
    for line in lines {
        for &step in line {
            if pad.get(pos + step).is_some_and(|&k| k != b' ') {
                pos += step;
            }
        }
        out.push(pad[pos] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "ULL\nRRDDD\nLURDL\nUUUUD\n";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EX)), "1985");
        assert_eq!(part2(&parse(EX)), "5DB3");
    }
}
