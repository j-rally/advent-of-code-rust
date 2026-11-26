//! # Day 13: A Maze of Twisty Little Cubicles
//!
//! Plain BFS over the implicit maze; walls are computed on the fly from the
//! favourite number's bit-count formula.

use std::collections::VecDeque;

use rustc_hash::FxHashMap;

fn open(fav: i64, x: i64, y: i64) -> bool {
    x >= 0 && y >= 0 && (x * x + 3 * x + 2 * x * y + y + y * y + fav).count_ones() % 2 == 0
}

/// Distances from (1,1) to every cell reachable within `limit` steps.
fn bfs(fav: i64, limit: usize, target: (i64, i64)) -> FxHashMap<(i64, i64), usize> {
    let mut dist = FxHashMap::default();
    dist.insert((1, 1), 0);
    let mut queue = VecDeque::from([(1i64, 1i64)]);
    while let Some((x, y)) = queue.pop_front() {
        let d = dist[&(x, y)];
        if d == limit || (x, y) == target {
            if (x, y) == target {
                break;
            }
            continue;
        }
        for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
            if open(fav, nx, ny) && !dist.contains_key(&(nx, ny)) {
                dist.insert((nx, ny), d + 1);
                queue.push_back((nx, ny));
            }
        }
    }
    dist
}

fn shortest(fav: i64, target: (i64, i64)) -> usize {
    bfs(fav, usize::MAX, target)[&target]
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    shortest(input.trim().parse().unwrap(), (31, 39))
}

pub fn part2(input: &str) -> usize {
    bfs(input.trim().parse().unwrap(), 50, (-1, -1)).len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(shortest(10, (7, 4)), 11);
    }
}
