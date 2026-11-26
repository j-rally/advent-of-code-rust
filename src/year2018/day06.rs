//! # Day 6: Chronal Coordinates
//!
//! Brute force over the bounding box: each cell goes to its unique closest point, and any
//! point owning a border cell has infinite area. Part 2 sums per-axis distances separately.
use crate::util::parse::*;

type Bounds = (i32, i32, i32, i32);

fn read_input(input: &str) -> (Vec<(i32, i32)>, Bounds) {
    let nums: Vec<i32> = input.iter_signed().collect();
    let points: Vec<(i32, i32)> = nums.chunks_exact(2).map(|c| (c[0], c[1])).collect();
    let x0 = points.iter().map(|p| p.0).min().unwrap();
    let x1 = points.iter().map(|p| p.0).max().unwrap();
    let y0 = points.iter().map(|p| p.1).min().unwrap();
    let y1 = points.iter().map(|p| p.1).max().unwrap();
    (points, (x0, x1, y0, y1))
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let (points, (x0, x1, y0, y1)) = read_input(input);
    let mut area = vec![0usize; points.len()];
    let mut infinite = vec![false; points.len()];
    for y in y0..=y1 {
        for x in x0..=x1 {
            let mut best = i32::MAX;
            let mut owner = None;
            for (i, &(px, py)) in points.iter().enumerate() {
                let d = (px - x).abs() + (py - y).abs();
                if d < best {
                    best = d;
                    owner = Some(i);
                } else if d == best {
                    owner = None;
                }
            }
            if let Some(i) = owner {
                area[i] += 1;
                if x == x0 || x == x1 || y == y0 || y == y1 {
                    infinite[i] = true;
                }
            }
        }
    }
    (0..points.len())
        .filter(|&i| !infinite[i])
        .map(|i| area[i])
        .max()
        .unwrap()
}

fn region(input: &str, limit: i32) -> usize {
    let (points, (x0, x1, y0, y1)) = read_input(input);
    let margin = limit / points.len() as i32 + 1;
    let xs: Vec<i32> = (x0 - margin..=x1 + margin)
        .map(|x| points.iter().map(|p| (p.0 - x).abs()).sum())
        .collect();
    let ys: Vec<i32> = (y0 - margin..=y1 + margin)
        .map(|y| points.iter().map(|p| (p.1 - y).abs()).sum())
        .collect();
    ys.iter()
        .map(|&dy| xs.iter().filter(|&&dx| dx + dy < limit).count())
        .sum()
}

pub fn part2(input: &str) -> usize {
    region(input, 10000)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "1, 1\n1, 6\n8, 3\n3, 4\n5, 5\n8, 9\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE), 17);
        assert_eq!(region(EXAMPLE, 32), 16);
    }
}
