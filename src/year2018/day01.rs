//! # Day 1: Chronal Calibration
//!
//! Part 1 sums the changes. Part 2 cycles through the list with a hash set of seen
//! frequencies until one repeats.
use crate::util::parse::*;
use rustc_hash::FxHashSet;

pub fn parse(input: &str) -> Vec<i64> {
    input.iter_signed().collect()
}

pub fn part1(changes: &[i64]) -> i64 {
    changes.iter().sum()
}

pub fn part2(changes: &[i64]) -> i64 {
    let mut seen = FxHashSet::default();
    let mut freq = 0;
    seen.insert(freq);
    for delta in changes.iter().cycle() {
        freq += delta;
        if !seen.insert(freq) {
            return freq;
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(&parse("+1\n-2\n+3\n+1")), 3);
        assert_eq!(part1(&parse("-1\n-2\n-3")), -6);
        assert_eq!(part2(&parse("+1\n-1")), 0);
        assert_eq!(part2(&parse("+3\n+3\n+4\n-2\n-4")), 10);
        assert_eq!(part2(&parse("-6\n+3\n+8\n+5\n-6")), 5);
        assert_eq!(part2(&parse("+7\n+7\n-2\n-7\n-4")), 14);
    }
}
