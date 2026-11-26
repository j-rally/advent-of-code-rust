//! # Day 3: Toboggan Trajectory
//!
//! Walk each slope over the grid, wrapping the column index modulo the row width.
use crate::util::grid::Grid;
use crate::util::point::Point;

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

fn trees(grid: &Grid<u8>, right: i64, down: i64) -> usize {
    (0..grid.height)
        .step_by(down as usize)
        .enumerate()
        .filter(|&(i, y)| grid[Point::new((i as i64 * right) % grid.width, y)] == b'#')
        .count()
}

pub fn part1(grid: &Grid<u8>) -> usize {
    trees(grid, 3, 1)
}

pub fn part2(grid: &Grid<u8>) -> usize {
    [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)]
        .iter()
        .map(|&(r, d)| trees(grid, r, d))
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "..##.......
#...#...#..
.#....#..#.
..#.#...#.#
.#...##..#.
..#.##.....
.#.#.#....#
.#........#
#.##...#...
#...##....#
.#..#...#.#
";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 7);
        assert_eq!(part2(&parse(EXAMPLE)), 336);
    }
}
