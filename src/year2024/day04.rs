//! # Day 4: Ceres Search
//!
//! Part 1 tries to read `XMAS` in all eight directions from every `X`. Part 2 looks at the
//! corners around every `A` and checks whether some rotation reads `M M S S` (two `M`s on one
//! side, two `S`s opposite).
use crate::util::grid::Grid;
use crate::util::point::{DIAGONAL, Point};

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

pub fn part1(grid: &Grid<u8>) -> usize {
    grid.points().map(|p| count_ways(grid, p)).sum()
}

pub fn part2(grid: &Grid<u8>) -> usize {
    grid.points().filter(|&p| is_x_mas(grid, p)).count()
}

fn count_ways(grid: &Grid<u8>, start: Point) -> usize {
    if grid[start] != b'X' {
        return 0;
    }
    let count = DIAGONAL
        .iter()
        .filter(|&&dir| {
            b"XMAS"
                .iter()
                .enumerate()
                .all(|(i, &c)| grid.get(start + dir * i as i64) == Some(&c))
        })
        .count();
    assert!(count < 9);
    count
}

fn is_x_mas(grid: &Grid<u8>, centre: Point) -> bool {
    if grid[centre] != b'A' {
        return false;
    }
    // Corners clockwise from top-left.
    let offsets = [
        Point::new(-1, -1),
        Point::new(1, -1),
        Point::new(1, 1),
        Point::new(-1, 1),
    ];
    let mut corners = [0; 4];
    for (corner, offset) in corners.iter_mut().zip(offsets) {
        match grid.get(centre + offset) {
            Some(&c) => *corner = c,
            None => return false,
        }
    }
    // M.S
    // .A.
    // M.S
    // in any of the four rotations.
    (0..4).any(|_| {
        corners.rotate_left(1);
        corners == *b"MSSM"
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
MMMSXXMASM
MSAMXMSMSA
AMXSXMAAMM
MSAMASMSMX
XMASAMXAMM
XXAMMXXAMA
SMSMSASXSS
SAXAMASAAA
MAMMMXMMMM
MXMXAXMASX";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 18);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 9);
    }
}
