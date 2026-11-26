//! # Day 14: Disk Defragmentation
//!
//! Each of the 128 rows is the knot hash (from day 10) of `key-row`, read as bits.
//! Part 2 counts connected regions of used squares with a flood fill.

use crate::year2017::day10::knot_hash;

fn grid(input: &str) -> Vec<[bool; 128]> {
    let key = input.trim();
    (0..128)
        .map(|row| {
            let hash = knot_hash(&format!("{key}-{row}"));
            let mut bits = [false; 128];
            for (i, bit) in bits.iter_mut().enumerate() {
                *bit = hash[i / 8] >> (7 - i % 8) & 1 == 1;
            }
            bits
        })
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    grid(input).iter().flatten().filter(|&&b| b).count()
}

pub fn part2(input: &str) -> usize {
    let mut g = grid(input);
    let mut regions = 0;
    for y in 0..128 {
        for x in 0..128 {
            if !g[y][x] {
                continue;
            }
            regions += 1;
            let mut stack = vec![(x, y)];
            g[y][x] = false;
            while let Some((cx, cy)) = stack.pop() {
                let neighbours = [
                    (cx.wrapping_sub(1), cy),
                    (cx + 1, cy),
                    (cx, cy.wrapping_sub(1)),
                    (cx, cy + 1),
                ];
                for (nx, ny) in neighbours {
                    if nx < 128 && ny < 128 && g[ny][nx] {
                        g[ny][nx] = false;
                        stack.push((nx, ny));
                    }
                }
            }
        }
    }
    regions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("flqrgnkx"), 8108);
        assert_eq!(part2("flqrgnkx"), 1242);
    }
}
