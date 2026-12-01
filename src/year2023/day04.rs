//! # Day 4: Scratchcards
//!
//! Count each card's winning numbers once. Part 1 doubles per match; part 2 walks the cards in
//! order, adding the current card's copies to each of the following `matches` cards.
use std::collections::HashSet;

/// The number of winning numbers on each card, in card order.
pub fn parse(input: &str) -> Vec<usize> {
    input
        .lines()
        .map(|l| {
            let (left, right) = l.split_once('|').unwrap();
            let (_, winning) = left.split_once(':').unwrap();
            let win_hash: HashSet<u64> = parse_numbers(winning).collect();
            parse_numbers(right)
                .filter(|n| win_hash.contains(n))
                .count()
        })
        .collect()
}

fn parse_numbers(input: &str) -> impl Iterator<Item = u64> + '_ {
    input.split_whitespace().map(|w| w.parse().unwrap())
}

pub fn part1(cards: &[usize]) -> u64 {
    cards
        .iter()
        .map(|&matches| if matches == 0 { 0 } else { 1 << (matches - 1) })
        .sum()
}

pub fn part2(cards: &[usize]) -> u64 {
    let mut totals = vec![1; cards.len()];
    for (location, &matches) in cards.iter().enumerate() {
        for index in location..location + matches {
            totals[index + 1] += totals[location];
        }
    }
    totals.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Card 1: 41 48 83 86 17 | 83 86  6 31 17  9 48 53
Card 2: 13 32 20 16 61 | 61 30 68 82 17 32 24 19
Card 3:  1 21 53 59 44 | 69 82 63 72 16 21 14  1
Card 4: 41 92 73 84 69 | 59 84 76 51 58  5 54 83
Card 5: 87 83 26 28 32 | 88 30 70 12 93 22 82 36
Card 6: 31 18 13 56 72 | 74 77 10 23 35 67 36 11";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 13);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 30);
    }
}
