//! # Day 14: Parabolic Reflector Dish
//!
//! Roll each round rock as far as it goes, nearest the destination edge first. Part 2 spins until
//! a platform state repeats, then indexes into the cycle to find the billionth spin's load.
use crate::util::grid::Grid;
use crate::util::point::{DOWN, LEFT, Point, RIGHT, UP};
use std::collections::HashMap;

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

pub fn part1(grid: &Grid<u8>) -> i64 {
    let mut grid = grid.clone();
    simulate(UP, &mut grid);
    score(&grid)
}

pub fn part2(grid: &Grid<u8>) -> i64 {
    let mut grid = grid.clone();
    let mut seen = HashMap::<Grid<u8>, usize>::new();
    let mut ans_map = Vec::<i64>::new();
    let mut steps = 0;
    let cycle_start = loop {
        for dir in [UP, LEFT, DOWN, RIGHT] {
            simulate(dir, &mut grid);
        }
        ans_map.push(score(&grid));
        if let Some(&cycle_start) = seen.get(&grid) {
            break cycle_start;
        }
        seen.insert(grid.clone(), steps);
        steps += 1;
    };
    let cycle_length = steps - cycle_start;
    let target = 1_000_000_000usize;

    let target_pos_in_cycle = (target - cycle_start) % cycle_length;
    let answer_pos = cycle_start + target_pos_in_cycle - 1;

    ans_map[answer_pos]
}

/// Total load on the north support beams.
fn score(grid: &Grid<u8>) -> i64 {
    grid.points()
        .filter(|&p| grid[p] == b'O')
        .map(|p| grid.height - p.y)
        .sum()
}

fn simulate(dir: Point, grid: &mut Grid<u8>) {
    let mut round_rocks: Vec<_> = grid.points().filter(|&p| grid[p] == b'O').collect();
    // Move the rocks closest to the destination edge first.
    round_rocks.sort_by_key(|p| -(p.x * dir.x + p.y * dir.y));
    for rock in round_rocks {
        let mut curr = rock + dir;
        while grid.get(curr) == Some(&b'.') {
            curr += dir;
        }
        curr -= dir;

        grid[rock] = b'.';
        grid[curr] = b'O';
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "O....#....
O.OO#....#
.....##...
OO.#O....O
.O.....O#.
O.#..O.#.#
..O..#O..O
.......O..
#....###..
#OO..#....";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 136);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 64);
    }
}
