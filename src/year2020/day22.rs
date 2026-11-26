//! # Day 22: Crab Combat
//!
//! Decks are `VecDeque<u8>`. Recursive games remember previous states in a hash set, and a
//! sub-game is short-circuited when player 1 holds the highest card (they can never lose it).
use rustc_hash::FxHashSet;
use std::collections::VecDeque;

type Deck = VecDeque<u8>;

fn read_input(input: &str) -> (Deck, Deck) {
    let input = input.replace("\r\n", "\n");
    let mut decks = input.trim().split("\n\n").map(|block| {
        block
            .lines()
            .skip(1)
            .map(|l| l.trim().parse().unwrap())
            .collect::<Deck>()
    });
    (decks.next().unwrap(), decks.next().unwrap())
}

fn score(deck: &Deck) -> usize {
    deck.iter()
        .rev()
        .enumerate()
        .map(|(i, &c)| (i + 1) * c as usize)
        .sum()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let (mut a, mut b) = read_input(input);
    while !a.is_empty() && !b.is_empty() {
        let (x, y) = (a.pop_front().unwrap(), b.pop_front().unwrap());
        if x > y {
            a.extend([x, y]);
        } else {
            b.extend([y, x]);
        }
    }
    score(if a.is_empty() { &b } else { &a })
}

/// Returns true if player 1 wins.
fn recursive(a: &mut Deck, b: &mut Deck, sub: bool) -> bool {
    if sub {
        let max_a = a.iter().max().copied().unwrap_or(0);
        let max_b = b.iter().max().copied().unwrap_or(0);
        if max_a > max_b {
            return true;
        }
    }
    let mut seen: FxHashSet<(Deck, Deck)> = FxHashSet::default();
    while !a.is_empty() && !b.is_empty() {
        if !seen.insert((a.clone(), b.clone())) {
            return true;
        }
        let (x, y) = (a.pop_front().unwrap(), b.pop_front().unwrap());
        let p1 = if a.len() >= x as usize && b.len() >= y as usize {
            let mut sa: Deck = a.iter().take(x as usize).copied().collect();
            let mut sb: Deck = b.iter().take(y as usize).copied().collect();
            recursive(&mut sa, &mut sb, true)
        } else {
            x > y
        };
        if p1 {
            a.extend([x, y]);
        } else {
            b.extend([y, x]);
        }
    }
    b.is_empty()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let (mut a, mut b) = read_input(input);
    let p1 = recursive(&mut a, &mut b, false);
    score(if p1 { &a } else { &b })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Player 1:\n9\n2\n6\n3\n1\n\nPlayer 2:\n5\n8\n4\n7\n10\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "306");
        assert_eq!(part2(EXAMPLE).to_string(), "291");
        // Infinite-loop guard example from the puzzle.
        assert_eq!(
            part2("Player 1:\n43\n19\n\nPlayer 2:\n2\n29\n14\n").to_string(),
            "105"
        );
    }
}
