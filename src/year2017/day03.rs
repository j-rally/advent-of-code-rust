//! # Day 3: Spiral Memory
//!
//! Part 1 uses closed-form ring arithmetic: ring `k` ends at `(2k+1)^2` and the distance is
//! `k` plus the offset from the middle of a side. Part 2 walks the spiral summing neighbours.

use rustc_hash::FxHashMap;

fn read_input(input: &str) -> u64 {
    input.trim().parse().unwrap()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u64 {
    let n = read_input(input);
    if n <= 1 {
        return 0;
    }
    // Smallest k with (2k+1)^2 >= n.
    let mut k = 0;
    while (2 * k + 1) * (2 * k + 1) < n {
        k += 1;
    }
    let side = 2 * k;
    let max = (2 * k + 1) * (2 * k + 1);
    let d = (max - n) % side;
    k + d.abs_diff(k)
}

pub fn part2(input: &str) -> u64 {
    let target = read_input(input);
    let mut values: FxHashMap<(i32, i32), u64> = FxHashMap::default();
    values.insert((0, 0), 1);
    let (mut x, mut y) = (0i32, 0i32);
    let dirs = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    let mut d = 0;
    let mut len = 1;
    loop {
        for _ in 0..2 {
            let (dx, dy) = dirs[d];
            for _ in 0..len {
                x += dx;
                y += dy;
                let mut sum = 0;
                for nx in -1..=1 {
                    for ny in -1..=1 {
                        if nx != 0 || ny != 0 {
                            sum += values.get(&(x + nx, y + ny)).copied().unwrap_or(0);
                        }
                    }
                }
                if sum > target {
                    return sum;
                }
                values.insert((x, y), sum);
            }
            d = (d + 1) % 4;
        }
        len += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("1"), 0);
        assert_eq!(part1("12"), 3);
        assert_eq!(part1("23"), 2);
        assert_eq!(part1("1024"), 31);
        assert_eq!(part2("5"), 10);
        assert_eq!(part2("747"), 806);
        assert_eq!(part2("1"), 2);
    }
}
