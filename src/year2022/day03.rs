//! # Day 3: Rucksack Reorganization
//!
//! Represent each item set as a 64-bit mask of priorities and intersect with bitwise AND.

fn mask(s: &str) -> u64 {
    s.bytes().fold(0, |m, c| {
        let p = match c {
            b'a'..=b'z' => c - b'a' + 1,
            b'A'..=b'Z' => c - b'A' + 27,
            _ => return m,
        };
        m | (1 << p)
    })
}

pub fn parse(input: &str) -> Vec<&str> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect()
}

pub fn part1(input: &[&str]) -> impl std::fmt::Display + use<> {
    input
        .iter()
        .map(|l| {
            let (a, b) = l.split_at(l.len() / 2);
            (mask(a) & mask(b)).trailing_zeros()
        })
        .sum::<u32>()
}

pub fn part2(input: &[&str]) -> impl std::fmt::Display + use<> {
    input
        .chunks(3)
        .map(|c| (mask(c[0]) & mask(c[1]) & mask(c[2])).trailing_zeros())
        .sum::<u32>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "vJrwpWtwJgWrhcsFMMfFFhFp
jqHRNqRjqzjGDLGLrsFMfFZSrLrFZsSL
PmmdzqPrVvPwwTWBwg
wMqvLMZHhHMvwLHjbvcjnnSBnvTQFn
ttgJtRGJQctTZtZT
CrZsJsPPZsGzwwsLwLmpwMDw
";

    #[test]
    fn example() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "157");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "70");
    }
}
