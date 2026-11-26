//! # Day 3: Spiral Memory
//!
//! Part 1 uses closed-form ring arithmetic: ring `k` ends at `(2k+1)^2` and the distance is
//! `k` plus the offset from the middle of a side. Part 2 walks the spiral summing neighbours.

use crate::util::point::{DOWN, LEFT, ORIGIN, Point, RIGHT, UP};
use rustc_hash::FxHashMap;

pub fn parse(input: &str) -> u64 {
    input.trim().parse().unwrap()
}

pub fn part1(&n: &u64) -> u64 {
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

pub fn part2(&target: &u64) -> u64 {
    let mut values: FxHashMap<Point, u64> = FxHashMap::default();
    values.insert(ORIGIN, 1);
    let mut pos = ORIGIN;
    let dirs = [RIGHT, DOWN, LEFT, UP];
    let mut d = 0;
    let mut len = 1;
    loop {
        for _ in 0..2 {
            for _ in 0..len {
                pos += dirs[d];
                let sum: u64 = pos.all_neighbors().filter_map(|n| values.get(&n)).sum();
                if sum > target {
                    return sum;
                }
                values.insert(pos, sum);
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
        assert_eq!(part1(&parse("1")), 0);
        assert_eq!(part1(&parse("12")), 3);
        assert_eq!(part1(&parse("23")), 2);
        assert_eq!(part1(&parse("1024")), 31);
        assert_eq!(part2(&parse("5")), 10);
        assert_eq!(part2(&parse("747")), 806);
        assert_eq!(part2(&parse("1")), 2);
    }
}
