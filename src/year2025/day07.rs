//! # Day 7: Laboratories
//!
//! Follows the beam down from `S`, recursing left and right at each splitter while drawing the
//! beam into the grid. Part 1 counts splitters hit; part 2 memoises the number of timelines (beam
//! paths reaching the bottom) from each position.
use crate::util::grid::Grid;
use crate::util::point::{DOWN, LEFT, Point, RIGHT};
use std::collections::HashMap;

/// The manifold diagram, and the position just below `S` where the beam starts.
pub struct Manifold {
    grid: Grid<u8>,
    start: Point,
}

pub fn parse(input: &str) -> Manifold {
    let grid = Grid::parse(input);
    let start = grid.find(b'S').unwrap() + DOWN;
    Manifold { grid, start }
}

pub fn part1(manifold: &Manifold) -> usize {
    let mut grid = manifold.grid.clone();
    let mut memo = HashMap::new();
    process_beam(&mut grid, manifold.start, &mut memo)
}

pub fn part2(manifold: &Manifold) -> usize {
    let mut grid = manifold.grid.clone();
    let mut memo = HashMap::new();
    process_beam_p2(&mut grid, manifold.start, &mut memo)
}

/// Number of splitters the beam starting at `start` hits.
fn process_beam(grid: &mut Grid<u8>, start: Point, memo: &mut HashMap<Point, usize>) -> usize {
    let mut pos = start;
    let mut split_count = 0;

    while pos.y < grid.height {
        match grid[pos] {
            b'.' => {
                // Convert to beam
                grid[pos] = b'|';
                pos += DOWN;
            }
            b'|' => {
                // Already a beam, check if we've cached results from this position
                if let Some(&cached) = memo.get(&pos) {
                    split_count += cached;
                }
                break;
            }
            b'^' => {
                // Hit a splitter, create beams to left and right
                split_count += 1;

                // Process left beam
                if pos.x > 0 {
                    split_count += process_beam(grid, pos + LEFT, memo);
                }

                // Process right beam
                if pos.x < grid.width - 1 {
                    split_count += process_beam(grid, pos + RIGHT, memo);
                }

                // Cache result from this splitter position
                memo.insert(pos, split_count - 1); // -1 because we don't count the splitter itself in cache
                break;
            }
            _ => {
                // Hit something else (like 'S'), stop
                break;
            }
        }
    }

    split_count
}

/// Number of timelines for the beam starting at `start`.
fn process_beam_p2(grid: &mut Grid<u8>, start: Point, memo: &mut HashMap<Point, usize>) -> usize {
    // Check memo at entry for this position
    if let Some(&cached) = memo.get(&start) {
        return cached;
    }

    let mut pos = start;
    let mut bottom_hits = 0;

    while pos.y < grid.height {
        let current = grid[pos];

        // Check if we've reached the bottom row
        if pos.y == grid.height - 1 {
            bottom_hits += 1;
            if current == b'.' {
                grid[pos] = b'|';
            }
            break;
        }

        match current {
            b'.' => {
                // Convert to beam
                grid[pos] = b'|';
                pos += DOWN;
            }
            b'|' => {
                // Already a beam, check if next position is cached
                if let Some(&cached) = memo.get(&(pos + DOWN)) {
                    bottom_hits += cached;
                    break;
                }
                pos += DOWN;
            }
            b'^' => {
                // Hit a splitter, create beams to left and right
                if pos.x > 0 {
                    bottom_hits += process_beam_p2(grid, pos + LEFT, memo);
                }
                if pos.x < grid.width - 1 {
                    bottom_hits += process_beam_p2(grid, pos + RIGHT, memo);
                }
                break;
            }
            _ => {
                // Hit something else (like 'S'), stop
                break;
            }
        }
    }

    // Cache the result for this starting position
    memo.insert(start, bottom_hits);
    bottom_hits
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
.......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 21);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 40);
    }
}
