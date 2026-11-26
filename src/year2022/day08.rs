//! # Day 8: Treetop Tree House
//!
//! Brute force each tree by walking outward in four directions (grid is ~100x100).

fn grid(input: &str) -> Vec<Vec<u8>> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.bytes().collect())
        .collect()
}

const DIRS: [(isize, isize); 4] = [(0, 1), (0, -1), (1, 0), (-1, 0)];

/// For a tree, returns (visible from outside in this direction, viewing distance).
fn look(g: &[Vec<u8>], r: usize, c: usize, (dr, dc): (isize, isize)) -> (bool, usize) {
    let h = g[r][c];
    let (mut y, mut x) = (r as isize, c as isize);
    let mut dist = 0;
    loop {
        y += dr;
        x += dc;
        if y < 0 || x < 0 || y >= g.len() as isize || x >= g[0].len() as isize {
            return (true, dist);
        }
        dist += 1;
        if g[y as usize][x as usize] >= h {
            return (false, dist);
        }
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let g = grid(input);
    let mut n = 0;
    for r in 0..g.len() {
        for c in 0..g[0].len() {
            if DIRS.iter().any(|&d| look(&g, r, c, d).0) {
                n += 1;
            }
        }
    }
    n
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let g = grid(input);
    let mut best = 0;
    for r in 0..g.len() {
        for c in 0..g[0].len() {
            best = best.max(DIRS.iter().map(|&d| look(&g, r, c, d).1).product::<usize>());
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "30373\n25512\n65332\n33549\n35390\n";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE).to_string(), "21");
        assert_eq!(part2(EXAMPLE).to_string(), "8");
    }
}
