//! # Day 9: Marble Mania
//!
//! The circle is a doubly linked list stored in flat arrays indexed by marble number, so
//! every move is O(1) even for the 100x larger part 2 game.
use crate::util::parse::*;

fn play(players: usize, last: usize) -> u64 {
    let mut next = vec![0u32; last + 1];
    let mut prev = vec![0u32; last + 1];
    let mut scores = vec![0u64; players];
    let mut current = 0usize;
    for marble in 1..=last {
        if marble % 23 == 0 {
            for _ in 0..7 {
                current = prev[current] as usize;
            }
            let (p, n) = (prev[current], next[current]);
            next[p as usize] = n;
            prev[n as usize] = p;
            scores[marble % players] += (marble + current) as u64;
            current = n as usize;
        } else {
            let a = next[current] as usize;
            let b = next[a] as usize;
            next[a] = marble as u32;
            prev[marble] = a as u32;
            next[marble] = b as u32;
            prev[b] = marble as u32;
            current = marble;
        }
    }
    scores.into_iter().max().unwrap()
}

/// Returns the number of players and the value of the last marble.
pub fn parse(input: &str) -> (usize, usize) {
    let v: Vec<usize> = input.iter_unsigned().collect();
    (v[0], v[1])
}

pub fn part1(&(players, last): &(usize, usize)) -> u64 {
    play(players, last)
}

pub fn part2(&(players, last): &(usize, usize)) -> u64 {
    play(players, last * 100)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(
            part1(&parse("9 players; last marble is worth 25 points")),
            32
        );
        assert_eq!(
            part1(&parse("10 players; last marble is worth 1618 points")),
            8317
        );
        assert_eq!(
            part1(&parse("13 players; last marble is worth 7999 points")),
            146373
        );
        assert_eq!(
            part1(&parse("17 players; last marble is worth 1104 points")),
            2764
        );
        assert_eq!(
            part1(&parse("21 players; last marble is worth 6111 points")),
            54718
        );
        assert_eq!(
            part1(&parse("30 players; last marble is worth 5807 points")),
            37305
        );
    }
}
