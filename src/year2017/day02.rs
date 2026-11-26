//! # Day 2: Corruption Checksum
//!
//! Part 1 sums each row's max minus min. Part 2 checks every ordered pair in a row
//! for the single pair where one value evenly divides the other.

fn rows(input: &str) -> Vec<Vec<u32>> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split_whitespace().map(|n| n.parse().unwrap()).collect())
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    rows(input)
        .iter()
        .map(|r| r.iter().max().unwrap() - r.iter().min().unwrap())
        .sum()
}

pub fn part2(input: &str) -> u32 {
    rows(input)
        .iter()
        .map(|r| {
            for &a in r {
                for &b in r {
                    if a != b && a % b == 0 {
                        return a / b;
                    }
                }
            }
            0
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("5 1 9 5\n7 5 3\n2 4 6 8\n"), 18);
        assert_eq!(part2("5 9 2 8\n9 4 7 3\n3 8 6 5\n"), 9);
    }
}
