//! # Day 4: Printing Department
//!
//! A roll is accessible when fewer than four of its eight neighbours are rolls. Part 2 removes
//! all accessible rolls in rounds until none are left to remove.
use crate::util::grid::Grid;
use crate::util::point::{DIAGONAL, Point};

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

pub fn part1(grid: &Grid<u8>) -> usize {
    accessible(grid).len()
}

pub fn part2(grid: &Grid<u8>) -> usize {
    let mut grid = grid.clone();
    let mut total_count = 0;

    loop {
        // Find all @ signs with fewer than 4 @ neighbors
        let to_remove = accessible(&grid);

        // If no @ signs to remove, we're done
        if to_remove.is_empty() {
            break;
        }

        // Mark them as '.' and count them
        total_count += to_remove.len();
        for p in to_remove {
            grid[p] = b'.';
        }
    }

    total_count
}

/// Rolls (`@`) with fewer than four rolls among their eight neighbours.
fn accessible(grid: &Grid<u8>) -> Vec<Point> {
    let mut found = Vec::new();
    for y in 0..grid.height {
        for x in 0..grid.width {
            let p = Point::new(x, y);
            if grid[p] != b'@' {
                continue;
            }
            let at_sign_neighbors = DIAGONAL
                .iter()
                .filter(|&&d| grid.get(p + d) == Some(&b'@'))
                .count();
            if at_sign_neighbors < 4 {
                found.push(p);
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 13);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 43);
    }
}
