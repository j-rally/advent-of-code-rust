//! # Day 18: RAM Run
//!
//! Breadth-first search across the memory space. Part 2 drops bytes one at a time after the
//! first kilobyte and re-runs the search until the exit becomes unreachable.
use crate::util::grid::Grid;
use crate::util::point::Point;
use std::collections::VecDeque;

const SIZE: i64 = 71;
const FIRST_KILOBYTE: usize = 1024;

/// The positions of the falling bytes, in order.
pub fn parse(input: &str) -> Vec<Point> {
    input
        .lines()
        .map(|s| {
            let (left, right) = s.split_once(',').unwrap();
            Point::new(left.parse().unwrap(), right.parse().unwrap())
        })
        .collect()
}

pub fn part1(bytes: &[Point]) -> u32 {
    shortest_path(bytes, SIZE, FIRST_KILOBYTE)
}

pub fn part2(bytes: &[Point]) -> String {
    first_blocker(bytes, SIZE, FIRST_KILOBYTE)
}

/// Steps to the exit once `limit` bytes have fallen into a `size` square.
fn shortest_path(bytes: &[Point], size: i64, limit: usize) -> u32 {
    let mut grid = Grid::new(size, size, b'.');
    for &p in &bytes[..limit] {
        grid[p] = b'#';
    }
    bfs(&grid)
}

/// The first byte (after the first `skip`) that cuts the exit off.
fn first_blocker(bytes: &[Point], size: i64, skip: usize) -> String {
    let mut grid = Grid::new(size, size, b'.');
    for &p in &bytes[..skip] {
        grid[p] = b'#';
    }
    for &p in &bytes[skip..] {
        grid[p] = b'#';
        if bfs(&grid) == 0 {
            return format!("{},{}", p.x, p.y);
        }
    }
    unreachable!("the exit is never cut off")
}

/// Steps from the top-left to the bottom-right corner, or 0 if it is unreachable.
fn bfs(grid: &Grid<u8>) -> u32 {
    let end = Point::new(grid.width - 1, grid.height - 1);
    let mut q = VecDeque::new();
    let mut visited = grid.same_size_with(false);
    q.push_back((Point::new(0, 0), 0));
    while let Some((curr, len)) = q.pop_front() {
        if visited[curr] {
            continue;
        }
        visited[curr] = true;
        if curr == end {
            return len;
        }

        for next in curr.neighbors() {
            if grid.get(next).is_some_and(|&c| c != b'#') {
                q.push_back((next, len + 1));
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
5,4
4,2
4,5
3,0
2,1
6,3
2,4
1,5
0,6
3,3
2,6
5,1
1,2
5,5
2,5
6,5
1,4
0,4
6,4
1,1
6,1
1,0
0,5
1,6
2,0";

    #[test]
    fn part1_example() {
        // The example memory space is 7 by 7, and only the first 12 bytes fall.
        assert_eq!(shortest_path(&parse(EXAMPLE), 7, 12), 22);
    }

    #[test]
    fn part2_example() {
        assert_eq!(first_blocker(&parse(EXAMPLE), 7, 12), "6,1");
    }
}
