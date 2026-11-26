//! # Day 21: Scrambled Letters and Hash
//!
//! Apply the operations directly to a byte vector. Part 2 unscrambles by brute
//! force: try all 8! permutations of the letters and keep the one that
//! scrambles to the target (the "rotate based on" step is not always invertible
//! in general, so this avoids special cases).

use itertools::Itertools;

enum Op {
    SwapPos(usize, usize),
    SwapLetter(u8, u8),
    RotLeft(usize),
    RotRight(usize),
    RotLetter(u8),
    Reverse(usize, usize),
    Move(usize, usize),
}

fn read_input(input: &str) -> Vec<Op> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let w: Vec<&str> = line.split_whitespace().collect();
            let n = |i: usize| w[i].parse::<usize>().unwrap();
            let c = |i: usize| w[i].as_bytes()[0];
            match (w[0], w[1]) {
                ("swap", "position") => Op::SwapPos(n(2), n(5)),
                ("swap", "letter") => Op::SwapLetter(c(2), c(5)),
                ("rotate", "left") => Op::RotLeft(n(2)),
                ("rotate", "right") => Op::RotRight(n(2)),
                ("rotate", "based") => Op::RotLetter(c(6)),
                ("reverse", _) => Op::Reverse(n(2), n(4)),
                ("move", _) => Op::Move(n(2), n(5)),
                _ => panic!("unknown op {line}"),
            }
        })
        .collect()
}

fn scramble(ops: &[Op], start: &[u8]) -> Vec<u8> {
    let mut s = start.to_vec();
    let len = s.len();
    for op in ops {
        match *op {
            Op::SwapPos(a, b) => s.swap(a, b),
            Op::SwapLetter(a, b) => {
                let i = s.iter().position(|&x| x == a).unwrap();
                let j = s.iter().position(|&x| x == b).unwrap();
                s.swap(i, j);
            }
            Op::RotLeft(n) => s.rotate_left(n % len),
            Op::RotRight(n) => s.rotate_right(n % len),
            Op::RotLetter(a) => {
                let i = s.iter().position(|&x| x == a).unwrap();
                s.rotate_right((1 + i + usize::from(i >= 4)) % len);
            }
            Op::Reverse(a, b) => s[a..=b].reverse(),
            Op::Move(a, b) => {
                let x = s.remove(a);
                s.insert(b, x);
            }
        }
    }
    s
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> String {
    String::from_utf8(scramble(&read_input(input), b"abcdefgh")).unwrap()
}

pub fn part2(input: &str) -> String {
    let ops = read_input(input);
    let target = b"fbgdceah";
    b"abcdefgh"
        .iter()
        .copied()
        .permutations(8)
        .find(|p| scramble(&ops, p) == target)
        .map(|p| String::from_utf8(p).unwrap())
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "swap position 4 with position 0\nswap letter d with letter b\nreverse positions 0 through 4\nrotate left 1 step\nmove position 1 to position 4\nmove position 3 to position 0\nrotate based on position of letter b\nrotate based on position of letter d\n";

    #[test]
    fn examples() {
        assert_eq!(scramble(&read_input(EX), b"abcde"), b"decab");
    }

    #[test]
    fn roundtrip() {
        let input = std::fs::read_to_string("input/year2016/day21.txt").unwrap_or_default();
        if !input.is_empty() {
            let ops = read_input(&input);
            let un = part2(&input);
            assert_eq!(scramble(&ops, un.as_bytes()), b"fbgdceah");
        }
    }
}
