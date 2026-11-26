//! # Day 24: Air Duct Spelunking
//!
//! BFS from every numbered location to get a distance matrix, then solve the
//! small travelling-salesman problem with a bitmask DP.

use crate::util::grid::Grid;
use std::collections::VecDeque;

/// Shortest distances between every pair of numbered locations.
pub fn parse(input: &str) -> Vec<Vec<usize>> {
    let grid = Grid::parse(input);
    let mut points: Vec<_> = grid
        .points()
        .filter(|&p| grid[p].is_ascii_digit())
        .map(|p| ((grid[p] - b'0') as usize, p))
        .collect();
    points.sort_unstable();
    let n = points.len();
    let mut dist = vec![vec![0; n]; n];
    for &(i, start) in &points {
        let mut seen = grid.same_size_with(usize::MAX);
        seen[start] = 0;
        let mut queue = VecDeque::from([start]);
        while let Some(p) = queue.pop_front() {
            let d = seen[p];
            if grid[p].is_ascii_digit() {
                dist[i][(grid[p] - b'0') as usize] = d;
            }
            for next in p.neighbors() {
                if grid[next] != b'#' && seen[next] == usize::MAX {
                    seen[next] = d + 1;
                    queue.push_back(next);
                }
            }
        }
    }
    dist
}

pub fn part1(dist: &[Vec<usize>]) -> usize {
    tsp(dist, false)
}

pub fn part2(dist: &[Vec<usize>]) -> usize {
    tsp(dist, true)
}

/// Shortest route from location 0 visiting every location, optionally returning to 0.
fn tsp(dist: &[Vec<usize>], return_home: bool) -> usize {
    let n = dist.len();
    let full = (1 << n) - 1;
    let mut dp = vec![vec![usize::MAX; n]; 1 << n];
    dp[1][0] = 0;
    for mask in 1..=full {
        for last in 0..n {
            let cur = dp[mask][last];
            if cur == usize::MAX {
                continue;
            }
            for next in 0..n {
                if mask & (1 << next) == 0 {
                    let m = mask | (1 << next);
                    dp[m][next] = dp[m][next].min(cur + dist[last][next]);
                }
            }
        }
    }
    (0..n)
        .filter(|&l| dp[full][l] != usize::MAX)
        .map(|l| dp[full][l] + if return_home { dist[l][0] } else { 0 })
        .min()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let ex = "###########\n#0.1.....2#\n#.#######.#\n#4.......3#\n###########\n";
        assert_eq!(part1(&parse(ex)), 14);
    }
}
