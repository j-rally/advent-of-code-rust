//! # Day 1: Sonar Sweep
//!
//! Count increases between readings `k` apart. Comparing sliding windows of three reduces to
//! comparing readings three apart, since the two middle values are shared.

fn read_input(input: &str) -> Vec<u32> {
    input
        .split_ascii_whitespace()
        .map(|s| s.parse().unwrap())
        .collect()
}

fn count(depths: &[u32], gap: usize) -> usize {
    depths.windows(gap + 1).filter(|w| w[gap] > w[0]).count()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    count(&read_input(input), 1)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    count(&read_input(input), 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "199\n200\n208\n210\n200\n207\n240\n269\n260\n263\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "7");
        assert_eq!(part2(EXAMPLE).to_string(), "5");
    }
}
