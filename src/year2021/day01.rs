//! # Day 1: Sonar Sweep
//!
//! Count increases between readings `k` apart. Comparing sliding windows of three reduces to
//! comparing readings three apart, since the two middle values are shared.

pub fn parse(input: &str) -> Vec<u32> {
    input
        .split_ascii_whitespace()
        .map(|s| s.parse().unwrap())
        .collect()
}

fn count(depths: &[u32], gap: usize) -> usize {
    depths.windows(gap + 1).filter(|w| w[gap] > w[0]).count()
}

pub fn part1(input: &[u32]) -> impl std::fmt::Display + use<> {
    count(input, 1)
}

pub fn part2(input: &[u32]) -> impl std::fmt::Display + use<> {
    count(input, 3)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "199\n200\n208\n210\n200\n207\n240\n269\n260\n263\n";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "7");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "5");
    }
}
