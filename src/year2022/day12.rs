//! # Day 12: Hill Climbing Algorithm
//!
//! BFS backwards from `E` (allowed step: drop of at most one), stopping at `S`
//! for part 1 or at the first square of height `a` for part 2.

use std::collections::VecDeque;

fn bfs(input: &str, any_a: bool) -> usize {
    let grid: Vec<&[u8]> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::as_bytes)
        .collect();
    let (h, w) = (grid.len(), grid[0].len());
    let height = |c: u8| match c {
        b'S' => b'a',
        b'E' => b'z',
        c => c,
    };
    let mut dist = vec![usize::MAX; h * w];
    let mut queue = VecDeque::new();
    for r in 0..h {
        for c in 0..w {
            if grid[r][c] == b'E' {
                dist[r * w + c] = 0;
                queue.push_back((r, c));
            }
        }
    }
    while let Some((r, c)) = queue.pop_front() {
        let d = dist[r * w + c];
        let cur = grid[r][c];
        if cur == b'S' || (any_a && height(cur) == b'a') {
            return d;
        }
        for (dr, dc) in [(0isize, 1isize), (0, -1), (1, 0), (-1, 0)] {
            let (nr, nc) = (r as isize + dr, c as isize + dc);
            if nr < 0 || nc < 0 || nr >= h as isize || nc >= w as isize {
                continue;
            }
            let (nr, nc) = (nr as usize, nc as usize);
            if dist[nr * w + nc] == usize::MAX && height(grid[nr][nc]) + 1 >= height(cur) {
                dist[nr * w + nc] = d + 1;
                queue.push_back((nr, nc));
            }
        }
    }
    unreachable!()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    bfs(input, false)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    bfs(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Sabqponm\nabcryxxl\naccszExk\nacctuvwj\nabdefghi\n";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE).to_string(), "31");
        assert_eq!(part2(EXAMPLE).to_string(), "29");
    }
}
