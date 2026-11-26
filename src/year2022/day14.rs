//! # Day 14: Regolith Reservoir
//!
//! Dense grid. Sand falls along a path stack so each new grain resumes from the
//! point where the previous grain's path diverged.

const W: usize = 1000;

fn read_input(input: &str) -> (Vec<bool>, usize) {
    let paths: Vec<Vec<(usize, usize)>> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            l.split(" -> ")
                .map(|p| {
                    let (x, y) = p.split_once(',').unwrap();
                    (x.parse().unwrap(), y.parse().unwrap())
                })
                .collect()
        })
        .collect();
    let max_y = paths.iter().flatten().map(|p| p.1).max().unwrap();
    let mut grid = vec![false; W * (max_y + 3)];
    for path in &paths {
        for seg in path.windows(2) {
            let (x0, x1) = (seg[0].0.min(seg[1].0), seg[0].0.max(seg[1].0));
            let (y0, y1) = (seg[0].1.min(seg[1].1), seg[0].1.max(seg[1].1));
            for x in x0..=x1 {
                for y in y0..=y1 {
                    grid[y * W + x] = true;
                }
            }
        }
    }
    (grid, max_y)
}

fn simulate(input: &str, floor: bool) -> usize {
    let (mut grid, max_y) = read_input(input);
    let floor_y = max_y + 2;
    let blocked = |g: &[bool], x: usize, y: usize| (floor && y == floor_y) || g[y * W + x];
    let mut count = 0;
    let mut path = vec![(500usize, 0usize)];
    while let Some(&(x, y)) = path.last() {
        if !floor && y > max_y {
            break;
        }
        if !blocked(&grid, x, y + 1) {
            path.push((x, y + 1));
        } else if !blocked(&grid, x - 1, y + 1) {
            path.push((x - 1, y + 1));
        } else if !blocked(&grid, x + 1, y + 1) {
            path.push((x + 1, y + 1));
        } else {
            grid[y * W + x] = true;
            count += 1;
            path.pop();
        }
    }
    count
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    simulate(input, false)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    simulate(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "498,4 -> 498,6 -> 496,6\n503,4 -> 502,4 -> 502,9 -> 494,9\n";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE).to_string(), "24");
        assert_eq!(part2(EXAMPLE).to_string(), "93");
    }
}
