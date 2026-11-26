//! # Day 2: I Was Told There Would Be No Math
//!
//! Sort each box's dimensions so the smallest side and smallest perimeter are
//! always formed by the first two values.

use crate::util::parse::*;

/// Each box's dimensions, sorted ascending.
pub fn parse(input: &str) -> Vec<[u32; 3]> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let mut d: Vec<u32> = line.iter_unsigned().collect();
            d.sort_unstable();
            [d[0], d[1], d[2]]
        })
        .collect()
}

pub fn part1(boxes: &[[u32; 3]]) -> u32 {
    boxes
        .iter()
        .map(|&[l, w, h]| 2 * (l * w + w * h + h * l) + l * w)
        .sum()
}

pub fn part2(boxes: &[[u32; 3]]) -> u32 {
    boxes
        .iter()
        .map(|&[l, w, h]| 2 * (l + w) + l * w * h)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(&parse("2x3x4")), 58);
        assert_eq!(part1(&parse("1x1x10")), 43);
        assert_eq!(part2(&parse("2x3x4")), 34);
        assert_eq!(part2(&parse("1x1x10")), 14);
    }
}
