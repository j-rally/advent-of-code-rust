//! # Day 2: I Was Told There Would Be No Math
//!
//! Sort each box's dimensions so the smallest side and smallest perimeter are
//! always formed by the first two values.

use crate::util::parse::*;

fn boxes(input: &str) -> impl Iterator<Item = [u32; 3]> + '_ {
    input.lines().filter(|l| !l.trim().is_empty()).map(|line| {
        let mut d: Vec<u32> = line.iter_unsigned().collect();
        d.sort_unstable();
        [d[0], d[1], d[2]]
    })
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    boxes(input)
        .map(|[l, w, h]| 2 * (l * w + w * h + h * l) + l * w)
        .sum()
}

pub fn part2(input: &str) -> u32 {
    boxes(input).map(|[l, w, h]| 2 * (l + w) + l * w * h).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("2x3x4"), 58);
        assert_eq!(part1("1x1x10"), 43);
        assert_eq!(part2("2x3x4"), 34);
        assert_eq!(part2("1x1x10"), 14);
    }
}
