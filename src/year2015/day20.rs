//! # Day 20: Infinite Elves and Infinite Houses
//!
//! Sieve: each elf adds its presents to every house it visits. House
//! `target / per_house` is a guaranteed upper bound, so the sieve stays small.

use crate::util::parse::*;

fn lowest(target: u32, per_house: u32, limit: Option<u32>) -> u32 {
    let n = (target / per_house) as usize + 1;
    let mut houses = vec![0u32; n];
    for elf in 1..n {
        let max_visits = limit.map_or(usize::MAX, |l| l as usize);
        for house in (elf..n).step_by(elf).take(max_visits) {
            houses[house] += elf as u32 * per_house;
        }
    }
    houses.iter().position(|&p| p >= target).unwrap() as u32
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    lowest(input.trim().unsigned(), 10, None)
}

pub fn part2(input: &str) -> u32 {
    lowest(input.trim().unsigned(), 11, Some(50))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("70"), 4);
        assert_eq!(part1("120"), 6);
        assert_eq!(part1("130"), 8);
    }
}
