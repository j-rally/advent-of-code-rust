//! # Day 1: Calorie Counting
//!
//! Sum each blank-line separated group, sort descending, take the top one or three.

/// Calories carried by each elf, largest first.
pub fn parse(input: &str) -> Vec<u64> {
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

pub fn part1(input: &[u64]) -> impl std::fmt::Display + use<> {
    input[0]
}

pub fn part2(input: &[u64]) -> impl std::fmt::Display + use<> {
    input.iter().take(3).sum::<u64>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "1000\n2000\n3000\n\n4000\n\n5000\n6000\n\n7000\n8000\n9000\n\n10000\n";

    #[test]
    fn example() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "24000");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "45000");
    }
}
