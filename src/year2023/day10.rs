//! # Day 10: Pipe Maze
//!
//! Walk the loop once from `S`, recording every tile. Part 1 is half the loop length; part 2 uses
//! the shoelace formula and Pick's theorem to count the enclosed tiles.
use crate::util::grid::Grid;
use crate::util::point::{DOWN, LEFT, Point, RIGHT, UP};

/// The tiles of the main loop, in walking order, ending back at `S`.
pub fn parse(input: &str) -> Vec<Point> {
    let grid = Grid::parse(input);
    let start = grid.find(b'S').unwrap();
    let mut current = start;
    let mut dir = RIGHT;
    let mut positions = vec![];

    loop {
        dir = next_direction(grid[current], dir).unwrap();
        current += dir;
        positions.push(current);
        if current == start {
            break;
        }
    }
    positions
}

pub fn part1(positions: &[Point]) -> usize {
    positions.len() / 2
}

pub fn part2(positions: &[Point]) -> i64 {
    shoelace(positions)
}

/// The direction to leave `pipe` in after entering it while moving in `dir`.
/// Every input leaves `S` to the right.
fn next_direction(pipe: u8, dir: Point) -> Option<Point> {
    match (pipe, dir) {
        (b'|', UP | DOWN) | (b'-', LEFT | RIGHT) => Some(dir),
        (b'L', DOWN) | (b'F', UP) | (b'S', _) => Some(RIGHT),
        (b'J', DOWN) | (b'7', UP) => Some(LEFT),
        (b'L', LEFT) | (b'J', RIGHT) => Some(UP),
        (b'7', RIGHT) | (b'F', LEFT) => Some(DOWN),
        _ => None,
    }
}

fn shoelace(positions: &[Point]) -> i64 {
    let n = positions.len();
    let twice_area: i64 = (0..n)
        .map(|i| {
            let (a, b) = (positions[i], positions[(i + 1) % n]);
            a.x * b.y - a.y * b.x
        })
        .sum();
    twice_area.abs() / 2 - n as i64 / 2 + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "..F7.
.FJ|.
SJ.L7
|F--J
LJ...";
        assert_eq!(part1(&parse(input)), 8);
    }

    #[test]
    fn test_part2() {
        let input = "...........
.S-------7.
.|F-----7|.
.||.....||.
.||.....||.
.|L-7.F-J|.
.|..|.|..|.
.L--J.L--J.
...........";
        assert_eq!(part2(&parse(input)), 4);
    }
}
