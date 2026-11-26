//! # Day 12: Hill Climbing Algorithm
//!
//! BFS backwards from `E` (allowed step: drop of at most one), stopping at `S`
//! for part 1 or at the first square of height `a` for part 2.

use crate::util::grid::Grid;
use crate::util::point::Point;
use std::collections::VecDeque;

pub struct Hill {
    /// Elevations `a..=z`, with `S` and `E` replaced by their heights.
    heights: Grid<u8>,
    start: Point,
    end: Point,
}

pub fn parse(input: &str) -> Hill {
    let mut heights = Grid::parse(input);
    let start = heights.find(b'S').unwrap();
    let end = heights.find(b'E').unwrap();
    heights[start] = b'a';
    heights[end] = b'z';
    Hill {
        heights,
        start,
        end,
    }
}

fn bfs(hill: &Hill, any_a: bool) -> usize {
    let grid = &hill.heights;
    let mut seen = grid.same_size_with(false);
    let mut queue = VecDeque::new();
    seen[hill.end] = true;
    queue.push_back((hill.end, 0));
    while let Some((p, d)) = queue.pop_front() {
        let cur = grid[p];
        if p == hill.start || (any_a && cur == b'a') {
            return d;
        }
        for n in p.neighbors() {
            if let Some(&h) = grid.get(n)
                && h + 1 >= cur
                && !seen[n]
            {
                seen[n] = true;
                queue.push_back((n, d + 1));
            }
        }
    }
    unreachable!()
}

pub fn part1(input: &Hill) -> impl std::fmt::Display + use<> {
    bfs(input, false)
}

pub fn part2(input: &Hill) -> impl std::fmt::Display + use<> {
    bfs(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Sabqponm\nabcryxxl\naccszExk\nacctuvwj\nabdefghi\n";

    #[test]
    fn example() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "31");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "29");
    }
}
