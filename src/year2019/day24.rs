//! # Day 24: Planet of Discord
//!
//! The 5x5 grid fits in a 25-bit mask whose value is the biodiversity rating; part 1 finds
//! the first repeated mask. Part 2 keeps one mask per recursion level and resolves the
//! neighbours across levels through the centre tile and the outer edges.
use rustc_hash::FxHashSet;

fn read_input(input: &str) -> u32 {
    input
        .bytes()
        .filter(|b| matches!(b, b'#' | b'.' | b'?'))
        .enumerate()
        .filter(|&(_, b)| b == b'#')
        .fold(0, |acc, (i, _)| acc | 1 << i)
}

fn bug(mask: u32, x: i32, y: i32) -> u32 {
    if (0..5).contains(&x) && (0..5).contains(&y) {
        (mask >> (y * 5 + x)) & 1
    } else {
        0
    }
}

fn rule(alive: bool, n: u32) -> bool {
    n == 1 || (!alive && n == 2)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    let mut mask = read_input(input);
    let mut seen = FxHashSet::default();
    while seen.insert(mask) {
        let mut next = 0;
        for y in 0..5 {
            for x in 0..5 {
                let n = bug(mask, x - 1, y)
                    + bug(mask, x + 1, y)
                    + bug(mask, x, y - 1)
                    + bug(mask, x, y + 1);
                if rule(bug(mask, x, y) == 1, n) {
                    next |= 1 << (y * 5 + x);
                }
            }
        }
        mask = next;
    }
    mask
}

/// Count bugs adjacent to (x, y) on level `l`, with `outer` = level l-1 and `inner` = level l+1.
fn neighbours(outer: u32, this: u32, inner: u32, x: i32, y: i32) -> u32 {
    let mut n = 0;
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let (nx, ny) = (x + dx, y + dy);
        if !(0..5).contains(&nx) || !(0..5).contains(&ny) {
            // Off the edge: the tile next to the centre on the outer level.
            n += bug(outer, 2 + dx, 2 + dy);
        } else if (nx, ny) == (2, 2) {
            // Into the centre: the whole facing edge of the inner level.
            for i in 0..5 {
                n += match (dx, dy) {
                    (1, 0) => bug(inner, 0, i),
                    (-1, 0) => bug(inner, 4, i),
                    (0, 1) => bug(inner, i, 0),
                    _ => bug(inner, i, 4),
                };
            }
        } else {
            n += bug(this, nx, ny);
        }
    }
    n
}

pub fn recursive(input: &str, minutes: usize) -> u32 {
    let size = 2 * minutes + 3;
    let mut levels = vec![0u32; size];
    levels[size / 2] = read_input(input) & !(1 << 12);
    for _ in 0..minutes {
        let mut next = vec![0u32; size];
        for l in 1..size - 1 {
            for y in 0..5 {
                for x in 0..5 {
                    if (x, y) == (2, 2) {
                        continue;
                    }
                    let n = neighbours(levels[l - 1], levels[l], levels[l + 1], x, y);
                    if rule(bug(levels[l], x, y) == 1, n) {
                        next[l] |= 1 << (y * 5 + x);
                    }
                }
            }
        }
        levels = next;
    }
    levels.iter().map(|m| m.count_ones()).sum()
}

pub fn part2(input: &str) -> u32 {
    recursive(input, 200)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "....#\n#..#.\n#..##\n..#..\n#....";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE), 2129920);
        assert_eq!(recursive(EXAMPLE, 10), 99);
    }
}
