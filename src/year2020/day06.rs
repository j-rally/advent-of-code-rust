//! # Day 6: Custom Customs
//!
//! Each person's answers become a 26-bit mask; groups take the union (part 1) or
//! intersection (part 2) and count bits.
fn groups(input: &str) -> Vec<Vec<u32>> {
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

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    groups(input)
        .iter()
        .map(|g| g.iter().fold(0, |a, b| a | b).count_ones())
        .sum::<u32>()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    groups(input)
        .iter()
        .map(|g| g.iter().fold(!0, |a, b| a & b).count_ones())
        .sum::<u32>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "abc\n\na\nb\nc\n\nab\nac\n\na\na\na\na\n\nb\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "11");
        assert_eq!(part2(EXAMPLE).to_string(), "6");
    }
}
