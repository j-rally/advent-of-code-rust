//! # Day 6: Lanternfish
//!
//! Track only the number of fish per timer value (0..=8) and rotate the counts each day.

fn simulate(input: &str, days: usize) -> u64 {
    let mut counts = [0u64; 9];
    for s in input.trim().split(',') {
        counts[s.trim().parse::<usize>().unwrap()] += 1;
    }
    for _ in 0..days {
        counts.rotate_left(1);
        counts[6] += counts[8];
    }
    counts.iter().sum()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    simulate(input, 80)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    simulate(input, 256)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(simulate("3,4,3,1,2", 18), 26);
        assert_eq!(part1("3,4,3,1,2\n").to_string(), "5934");
        assert_eq!(part2("3,4,3,1,2\n").to_string(), "26984457539");
    }
}
