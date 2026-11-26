//! # Day 7: The Treachery of Whales
//!
//! Linear cost is minimised at the median. Triangular cost is minimised within 1 of the mean, so
//! checking a few positions around the mean suffices.

fn read_input(input: &str) -> Vec<i64> {
    input
        .trim()
        .split(',')
        .map(|s| s.trim().parse().unwrap())
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let mut crabs = read_input(input);
    crabs.sort_unstable();
    let median = crabs[crabs.len() / 2];
    crabs.iter().map(|c| (c - median).abs()).sum::<i64>()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let crabs = read_input(input);
    let mean = crabs.iter().sum::<i64>() / crabs.len() as i64;
    let cost = |t: i64| -> i64 {
        crabs
            .iter()
            .map(|c| {
                let d = (c - t).abs();
                d * (d + 1) / 2
            })
            .sum()
    };
    (mean - 1..=mean + 1).map(cost).min().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "16,1,2,0,4,2,7,1,2,14\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "37");
        assert_eq!(part2(EXAMPLE).to_string(), "168");
    }
}
