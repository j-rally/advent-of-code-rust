//! # Day 10: Hoof It
//!
//! Breadth-first search uphill from every trailhead. Part 1 counts reachable `9`s; part 2 counts
//! distinct paths by carrying each path along in the queue.
use crate::util::grid::Grid;
use crate::util::point::Point;
use std::collections::{HashSet, VecDeque};

/// The height map, and the position of every trailhead.
pub struct Map {
    grid: Grid<u8>,
    trailheads: Vec<Point>,
}

pub fn parse(input: &str) -> Map {
    let grid = Grid::parse(input);
    let trailheads = grid.points().filter(|&p| grid[p] == b'0').collect();
    Map { grid, trailheads }
}

pub fn part1(map: &Map) -> u32 {
    let grid = &map.grid;
    let mut count = 0;
    for &start in &map.trailheads {
        let mut visited = grid.same_size_with(false);
        let mut queue = VecDeque::from([start]);
        visited[start] = true;
        while let Some(p) = queue.pop_front() {
            if grid[p] == b'9' {
                count += 1;
                continue;
            }
            for next in uphill(grid, p) {
                if !visited[next] {
                    visited[next] = true;
                    queue.push_back(next);
                }
            }
        }
    }
    count
}

pub fn part2(map: &Map) -> usize {
    let grid = &map.grid;
    let mut unique_paths = HashSet::new();

    for &start in &map.trailheads {
        let mut queue = VecDeque::from([vec![start]]);
        while let Some(path) = queue.pop_front() {
            let p = *path.last().unwrap();
            if grid[p] == b'9' {
                unique_paths.insert(path);
                continue;
            }
            for next in uphill(grid, p) {
                if !path.contains(&next) {
                    let mut new_path = path.clone();
                    new_path.push(next);
                    queue.push_back(new_path);
                }
            }
        }
    }

    unique_paths.len()
}

/// Neighbours of `p` that are exactly one higher.
fn uphill(grid: &Grid<u8>, p: Point) -> impl Iterator<Item = Point> + '_ {
    p.neighbors()
        .filter(move |&n| grid.get(n) == Some(&(grid[p] + 1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
89010123
78121874
87430965
96549874
45678903
32019012
01329801
10456732";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 36);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 81);
    }
}
