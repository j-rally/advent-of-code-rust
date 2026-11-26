//! # Day 6: Lanternfish
//!
//! Track only the number of fish per timer value (0..=8) and rotate the counts each day.

/// Number of fish with each timer value.
pub fn parse(input: &str) -> [u64; 9] {
    let mut counts = [0u64; 9];
    for s in input.trim().split(',') {
        counts[s.trim().parse::<usize>().unwrap()] += 1;
    }
    counts
}

fn simulate(counts: &[u64; 9], days: usize) -> u64 {
    let mut counts = *counts;
    for _ in 0..days {
        counts.rotate_left(1);
        counts[6] += counts[8];
    }
    counts.iter().sum()
}

pub fn part1(input: &[u64; 9]) -> impl std::fmt::Display + use<> {
    simulate(input, 80)
}

pub fn part2(input: &[u64; 9]) -> impl std::fmt::Display + use<> {
    simulate(input, 256)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(simulate(&parse("3,4,3,1,2"), 18), 26);
        assert_eq!(part1(&parse("3,4,3,1,2\n")).to_string(), "5934");
        assert_eq!(part2(&parse("3,4,3,1,2\n")).to_string(), "26984457539");
    }
}
