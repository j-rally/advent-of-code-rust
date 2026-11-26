//! # Day 6: Custom Customs
//!
//! Each person's answers become a 26-bit mask; groups take the union (part 1) or
//! intersection (part 2) and count bits.

/// One answer mask per person, grouped.
pub fn parse(input: &str) -> Vec<Vec<u32>> {
    input
        .replace("\r\n", "\n")
        .trim()
        .split("\n\n")
        .map(|g| {
            g.split_ascii_whitespace()
                .map(|p| p.bytes().fold(0, |m, c| m | 1 << (c - b'a')))
                .collect()
        })
        .collect()
}

pub fn part1(groups: &[Vec<u32>]) -> u32 {
    groups
        .iter()
        .map(|g| g.iter().fold(0, |a, b| a | b).count_ones())
        .sum()
}

pub fn part2(groups: &[Vec<u32>]) -> u32 {
    groups
        .iter()
        .map(|g| g.iter().fold(!0, |a, b| a & b).count_ones())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "abc\n\na\nb\nc\n\nab\nac\n\na\na\na\na\n\nb\n";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 11);
        assert_eq!(part2(&parse(EXAMPLE)), 6);
    }
}
