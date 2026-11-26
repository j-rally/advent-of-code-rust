//! # Day 8: Treetop Tree House
//!
//! Brute force each tree by walking outward in four directions (grid is ~100x100).

use crate::util::grid::Grid;
use crate::util::point::{ORTHOGONAL, Point};

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

/// For a tree, returns (visible from outside in this direction, viewing distance).
fn look(grid: &Grid<u8>, tree: Point, dir: Point) -> (bool, usize) {
    let h = grid[tree];
    let mut p = tree;
    let mut dist = 0;
    loop {
        p += dir;
        let Some(&other) = grid.get(p) else {
            return (true, dist);
        };
        dist += 1;
        if other >= h {
            return (false, dist);
        }
    }
}

pub fn part1(grid: &Grid<u8>) -> impl std::fmt::Display + use<> {
    grid.points()
        .filter(|&p| ORTHOGONAL.iter().any(|&d| look(grid, p, d).0))
        .count()
}

pub fn part2(grid: &Grid<u8>) -> impl std::fmt::Display + use<> {
    grid.points()
        .map(|p| {
            ORTHOGONAL
                .iter()
                .map(|&d| look(grid, p, d).1)
                .product::<usize>()
        })
        .max()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "30373\n25512\n65332\n33549\n35390\n";

    #[test]
    fn example() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "21");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "8");
    }
}
