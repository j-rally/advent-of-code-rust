//! # Day 3: No Matter How You Slice It
//!
//! Paint every claim onto a grid of counters. Part 2 finds the single claim whose cells all
//! have count one.
use crate::util::parse::*;

type Claim = [usize; 5];

fn read_input(input: &str) -> (Vec<Claim>, Vec<u16>, usize) {
    let claims: Vec<Claim> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: Vec<usize> = l.iter_unsigned().collect();
            [v[0], v[1], v[2], v[3], v[4]]
        })
        .collect();
    let size = claims
        .iter()
        .map(|c| (c[1] + c[3]).max(c[2] + c[4]))
        .max()
        .unwrap_or(0);
    let mut grid = vec![0u16; size * size];
    for &[_, x, y, w, h] in &claims {
        for row in y..y + h {
            for cell in &mut grid[row * size + x..row * size + x + w] {
                *cell += 1;
            }
        }
    }
    (claims, grid, size)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let (_, grid, _) = read_input(input);
    grid.iter().filter(|&&c| c > 1).count()
}

pub fn part2(input: &str) -> usize {
    let (claims, grid, size) = read_input(input);
    claims
        .iter()
        .find(|&&[_, x, y, w, h]| {
            (y..y + h).all(|row| {
                grid[row * size + x..row * size + x + w]
                    .iter()
                    .all(|&c| c == 1)
            })
        })
        .unwrap()[0]
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "#1 @ 1,3: 4x4\n#2 @ 3,1: 4x4\n#3 @ 5,5: 2x2\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE), 4);
        assert_eq!(part2(EXAMPLE), 3);
    }
}
