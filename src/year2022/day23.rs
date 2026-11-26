//! # Day 23: Unstable Diffusion
//!
//! Dense grid with a wide margin. Each round collects proposals into a per-cell
//! counter, then moves the elves whose target was proposed exactly once.

use crate::util::grid::Grid;
use crate::util::point::{DIAGONAL, DOWN, LEFT, Point, RIGHT, UP};

const SIZE: i64 = 512;
const OFFSET: i64 = 200;

/// Elf positions, shifted by `OFFSET` so they stay inside a `SIZE` x `SIZE` grid.
pub fn parse(input: &str) -> Vec<Point> {
    let grove = Grid::parse(input);
    grove
        .points()
        .filter(|&p| grove[p] == b'#')
        .map(|p| p + Point::new(OFFSET, OFFSET))
        .collect()
}

/// Runs rounds until none moves or `limit` is reached; returns (rounds run, elves).
fn run(elves: &[Point], limit: usize) -> (usize, Vec<Point>) {
    let mut elves = elves.to_vec();
    let mut grid = Grid::new(SIZE, SIZE, false);
    let mut proposals = Grid::new(SIZE, SIZE, 0u8);
    for &e in &elves {
        grid[e] = true;
    }
    // Cells to check and the move, per direction: N, S, W, E.
    let dirs = [
        ([UP + LEFT, UP, UP + RIGHT], UP),
        ([DOWN + LEFT, DOWN, DOWN + RIGHT], DOWN),
        ([UP + LEFT, LEFT, DOWN + LEFT], LEFT),
        ([UP + RIGHT, RIGHT, DOWN + RIGHT], RIGHT),
    ];
    let mut targets = vec![None; elves.len()];
    for round in 0..limit {
        for (i, &p) in elves.iter().enumerate() {
            targets[i] = None;
            if DIAGONAL.iter().all(|&o| !grid[p + o]) {
                continue;
            }
            for k in 0..4 {
                let (checks, mv) = dirs[(round + k) % 4];
                if checks.iter().all(|&o| !grid[p + o]) {
                    let t = p + mv;
                    targets[i] = Some(t);
                    proposals[t] += 1;
                    break;
                }
            }
        }
        let mut moved = false;
        for (p, target) in elves.iter_mut().zip(&targets) {
            if let Some(t) = *target
                && proposals[t] == 1
            {
                grid[*p] = false;
                grid[t] = true;
                *p = t;
                moved = true;
            }
        }
        for &t in targets.iter().flatten() {
            proposals[t] = 0;
        }
        if !moved {
            return (round + 1, elves);
        }
    }
    (limit, elves)
}

pub fn part1(input: &[Point]) -> impl std::fmt::Display + use<> {
    let (_, elves) = run(input, 10);
    let xs = elves.iter().map(|p| p.x);
    let ys = elves.iter().map(|p| p.y);
    let w = xs.clone().max().unwrap() - xs.min().unwrap() + 1;
    let h = ys.clone().max().unwrap() - ys.min().unwrap() + 1;
    h * w - elves.len() as i64
}

pub fn part2(input: &[Point]) -> impl std::fmt::Display + use<> {
    run(input, usize::MAX).0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "....#..
..###.#
#...#.#
.#...##
#.###..
##.#.##
.#..#..
";

    #[test]
    fn example() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "110");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "20");
    }
}
