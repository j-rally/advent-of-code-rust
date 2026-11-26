//! # Day 1: Calorie Counting
//!
//! Sum each blank-line separated group, sort descending, take the top one or three.

fn totals(input: &str) -> Vec<u64> {
    let mut totals = Vec::new();
    let mut current = 0;
    for line in input.lines().map(str::trim) {
        if line.is_empty() {
            totals.push(current);
            current = 0;
        } else {
            current += line.parse::<u64>().unwrap();
        }
    }
    totals.push(current);
    totals.sort_unstable_by(|a, b| b.cmp(a));
    totals
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    totals(input)[0]
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    totals(input).iter().take(3).sum::<u64>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "1000\n2000\n3000\n\n4000\n\n5000\n6000\n\n7000\n8000\n9000\n\n10000\n";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE).to_string(), "24000");
        assert_eq!(part2(EXAMPLE).to_string(), "45000");
    }
}
