//! # Day 6: Guard Gallivant
//!
//! Walks the guard until she leaves the map. Part 2 tries a blocker on every cell of the
//! original route (blockers elsewhere can't change it) and detects a loop when the guard turns
//! at the same cell in the same direction twice.
use crate::util::grid::Grid;
use crate::util::point::{ORTHOGONAL, Point};

/// The lab map and the guard's starting position.
pub struct Lab {
    grid: Grid<u8>,
    start: Point,
}

pub fn parse(input: &str) -> Lab {
    let grid = Grid::parse(input);
    let start = grid.find(b'^').expect("No starting point found");
    Lab { grid, start }
}

pub fn part1(lab: &Lab) -> usize {
    let mut visited = lab.grid.same_size_with(false);
    simulate(&lab.grid, lab.start, Some(&mut visited));
    visited.cells.iter().filter(|&&v| v).count()
}

pub fn part2(lab: &Lab) -> usize {
    let mut visited = lab.grid.same_size_with(false);
    simulate(&lab.grid, lab.start, Some(&mut visited));

    // Brute force every possible blocker on the guard's route.
    let mut grid = lab.grid.clone();
    let mut count = 0;
    for p in lab.grid.points() {
        if !visited[p] || p == lab.start {
            continue;
        }
        let before = grid[p];
        grid[p] = b'#';
        if simulate(&grid, lab.start, None) {
            count += 1;
        }
        grid[p] = before;
    }
    count
}

/// Walks the guard from `start` facing up, marking `visited` cells. Returns whether she loops.
fn simulate(grid: &Grid<u8>, start: Point, mut visited: Option<&mut Grid<bool>>) -> bool {
    let mut position = start;
    let mut direction = 0;
    // Bitmask of directions the guard has turned from at each cell.
    let mut turned = grid.same_size_with(0u8);
    loop {
        if let Some(visited) = visited.as_deref_mut() {
            visited[position] = true;
        }
        let next = position + ORTHOGONAL[direction];
        match grid.get(next) {
            None => return false,
            Some(b'#') => {
                let bit = 1 << direction;
                if turned[position] & bit != 0 {
                    return true;
                }
                turned[position] |= bit;
                direction = (direction + 1) % 4;
            }
            Some(_) => position = next,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
....#.....
.........#
..........
..#.......
.......#..
..........
.#..^.....
........#.
#.........
......#...";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 41);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 6);
    }
}
