//! # Day 18: Lavaduct Lagoon
//!
//! Trace the trench corners and use the shoelace formula with Pick's theorem: the lagoon holds the
//! interior points plus the trench itself. Part 2 decodes the plan from the hex colours.
use crate::util::point::{DOWN, LEFT, Point, RIGHT, UP};

/// Each dig instruction as read for part 1, and as decoded from the colour for part 2.
pub fn parse(input: &str) -> Vec<[(Point, i64); 2]> {
    input
        .lines()
        .map(|l| {
            let mut parts = l.split_whitespace();
            let dir = Point::from_direction(parts.next().unwrap().as_bytes()[0]).unwrap();
            let amount = parts.next().unwrap().parse().unwrap();

            let hex = parts.next().unwrap().trim_matches(['(', ')', '#']);
            let hex_amount = i64::from_str_radix(&hex[..5], 16).unwrap();
            let hex_dir = match hex.as_bytes()[5] {
                b'0' => RIGHT,
                b'1' => DOWN,
                b'2' => LEFT,
                b'3' => UP,
                _ => panic!("unmapped"),
            };
            [(dir, amount), (hex_dir, hex_amount)]
        })
        .collect()
}

pub fn part1(plan: &[[(Point, i64); 2]]) -> i64 {
    lagoon_size(plan.iter().map(|p| p[0]))
}

pub fn part2(plan: &[[(Point, i64); 2]]) -> i64 {
    lagoon_size(plan.iter().map(|p| p[1]))
}

fn lagoon_size(steps: impl Iterator<Item = (Point, i64)>) -> i64 {
    let mut corners = vec![];
    let mut perimeter = 0;
    let mut curr = Point::new(0, 0);
    for (dir, amount) in steps {
        curr += dir * amount;
        perimeter += amount;
        corners.push(curr);
    }
    shoelace(&corners, perimeter) + perimeter
}

/// Interior points of the polygon, by Pick's theorem.
fn shoelace(corners: &[Point], perimeter: i64) -> i64 {
    let n = corners.len();
    let twice_area: i64 = (0..n)
        .map(|i| {
            let (a, b) = (corners[i], corners[(i + 1) % n]);
            a.x * b.y - a.y * b.x
        })
        .sum();
    twice_area.abs() / 2 - perimeter / 2 + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "R 6 (#70c710)
D 5 (#0dc571)
L 2 (#5713f0)
D 2 (#d2c081)
R 2 (#59c680)
D 2 (#411b91)
L 5 (#8ceee2)
U 2 (#caa173)
L 1 (#1b58a2)
U 2 (#caa171)
R 2 (#7807d2)
U 3 (#a77fa3)
L 2 (#015232)
U 2 (#7a21e3)";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 62);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 952408144115);
    }
}
