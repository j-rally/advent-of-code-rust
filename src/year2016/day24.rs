//! # Day 24: Air Duct Spelunking
//!
//! BFS from every numbered location to get a distance matrix, then solve the
//! small travelling-salesman problem with a bitmask DP.

use std::collections::VecDeque;

fn distances(input: &str) -> Vec<Vec<usize>> {
    let grid: Vec<&[u8]> = input
        .lines()
        .map(|l| l.trim().as_bytes())
        .filter(|l| !l.is_empty())
        .collect();
    let mut points = Vec::new();
    for (y, row) in grid.iter().enumerate() {
        for (x, &b) in row.iter().enumerate() {
            if b.is_ascii_digit() {
                points.push(((b - b'0') as usize, x, y));
            }
        }
    }
    points.sort_unstable();
    let n = points.len();
    let mut dist = vec![vec![0; n]; n];
    for &(i, sx, sy) in &points {
        let mut seen = vec![vec![usize::MAX; grid[0].len()]; grid.len()];
        seen[sy][sx] = 0;
        let mut queue = VecDeque::from([(sx, sy)]);
        while let Some((x, y)) = queue.pop_front() {
            let d = seen[y][x];
            if grid[y][x].is_ascii_digit() {
                dist[i][(grid[y][x] - b'0') as usize] = d;
            }
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if grid[ny][nx] != b'#' && seen[ny][nx] == usize::MAX {
                    seen[ny][nx] = d + 1;
                    queue.push_back((nx, ny));
                }
            }
        }
    }
    dist
}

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

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    tsp(&distances(input), false)
}

pub fn part2(input: &str) -> usize {
    tsp(&distances(input), true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let ex = "###########\n#0.1.....2#\n#.#######.#\n#4.......3#\n###########\n";
        assert_eq!(part1(ex), 14);
    }
}
