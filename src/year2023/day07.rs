//! # Day 7: Camel Cards
//!
//! Classify each hand by counting its cards, then sort by type and card strength. In part 2 jokers
//! are the weakest card but join whichever group makes the strongest type.
use HandType::{FiveOfKind, FourOfKind, FullHouse, HighCard, OnePair, ThreeOfKind, TwoPair};
use std::collections::HashMap;

/// Each hand's cards and bid; the parts rank the cards differently.
pub fn parse(input: &str) -> Vec<(&str, u32)> {
    input
        .lines()
        .map(|l| {
            let (cards, bid) = l.split_once(' ').unwrap();
            (cards, bid.parse().unwrap())
        })
        .collect()
}

pub fn part1(hands: &[(&str, u32)]) -> u32 {
    winnings(hands, true)
}

pub fn part2(hands: &[(&str, u32)]) -> u32 {
    winnings(hands, false)
}

fn winnings(hands: &[(&str, u32)], is_part_one: bool) -> u32 {
    let mut hands: Vec<_> = hands
        .iter()
        .map(|&(cards, bid)| Hand::new(cards, bid, is_part_one))
        .collect();
    sort(&mut hands);
    hands
        .iter()
        .enumerate()
        .map(|(rank, h)| (rank as u32 + 1) * h.bid)
        .sum()
}

fn sort(hands: &mut [Hand]) {
    hands.sort_by(|a, b| {
        a.strongest_type
            .relative_value()
            .cmp(&b.strongest_type.relative_value())
            .then_with(|| a.cards_strength.cmp(&b.cards_strength))
    });
}

struct Hand {
    cards_strength: Vec<u16>,
    bid: u32,
    strongest_type: HandType,
}

impl Hand {
    fn new(cards: &str, bid: u32, is_part_one: bool) -> Self {
        let order = if is_part_one {
            "23456789TJQKA"
        } else {
            "J23456789TQKA"
        };
        Self {
            cards_strength: cards
                .chars()
                .map(|c| order.find(c).unwrap() as u16)
                .collect(),
            bid,
            strongest_type: Hand::strongest_type(cards, is_part_one),
        }
    }

    fn strongest_type(s: &str, is_part_one: bool) -> HandType {
        let mut map = HashMap::<char, u32>::new();
        for c in s.chars() {
            *map.entry(c).or_default() += 1;
        }
        let joker_count = if is_part_one {
            0
        } else {
            map.remove(&'J').unwrap_or(0)
        };
        if joker_count == 5 {
            return FiveOfKind;
        }

        let has_other_pair = |c: &char| {
            map.iter()
                .any(|(other_c, &other)| other_c != c && other == 2)
        };

        if map.values().any(|val| val + joker_count == 5) {
            return FiveOfKind;
        }
        if map.values().any(|val| val + joker_count == 4) {
            return FourOfKind;
        }
        if map
            .iter()
            .any(|(c, val)| val + joker_count == 3 && has_other_pair(c))
        {
            return FullHouse;
        }
        if map.values().any(|val| val + joker_count == 3) {
            return ThreeOfKind;
        }
        if map
            .iter()
            .any(|(c, val)| val + joker_count == 2 && has_other_pair(c))
        {
            return TwoPair;
        }
        if map.values().any(|val| val + joker_count == 2) {
            return OnePair;
        }
        HighCard
    }
}

#[derive(Debug, PartialEq)]
enum HandType {
    FiveOfKind,
    FourOfKind,
    FullHouse,
    ThreeOfKind,
    TwoPair,
    OnePair,
    HighCard,
}

impl HandType {
    fn relative_value(&self) -> u32 {
        match self {
            FiveOfKind => 100,
            FourOfKind => 90,
            FullHouse => 80,
            ThreeOfKind => 70,
            TwoPair => 60,
            OnePair => 50,
            HighCard => 40,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "32T3K 765
T55J5 684
KK677 28
KTJJT 220
QQQJA 483";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 6440);
    }

    #[test]
    fn type_checker() {
        assert_eq!(Hand::strongest_type("33332", true), FourOfKind);
        assert_eq!(Hand::strongest_type("33333", true), FiveOfKind);
        assert_eq!(Hand::strongest_type("23332", true), FullHouse);
        assert_eq!(Hand::strongest_type("2333A", true), ThreeOfKind);
        assert_eq!(Hand::strongest_type("23432", true), TwoPair);
        assert_eq!(Hand::strongest_type("A23A4", true), OnePair);
        assert_eq!(Hand::strongest_type("23456", true), HighCard);
    }

    #[test]
    fn sorts() {
        assert_eq!(Hand::strongest_type("33332", true), FourOfKind);
        assert_eq!(Hand::strongest_type("2AAAA", true), FourOfKind);

        let mut hands = vec![Hand::new("33332", 1, true), Hand::new("2AAAA", 2, true)];
        sort(&mut hands);
        assert_eq!(hands[0].bid, 2)
    }

    #[test]
    fn part_two_jokers() {
        assert_eq!(Hand::strongest_type("JJJJJ", false), FiveOfKind);
    }

    #[test]
    fn part_two_expected() {
        assert_eq!(Hand::strongest_type("QJJQ2", false), FourOfKind);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 5905);
    }
}
