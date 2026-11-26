//! # Day 13: Distress Signal
//!
//! Parse packets into a small tree and compare recursively. Part 2 counts packets
//! smaller than each divider instead of sorting.

use std::cmp::Ordering;

#[derive(PartialEq, Eq)]
pub enum Packet {
    Int(u32),
    List(Vec<Packet>),
}

fn parse_packet(s: &[u8], i: &mut usize) -> Packet {
    if s[*i] == b'[' {
        *i += 1;
        let mut v = Vec::new();
        while s[*i] != b']' {
            v.push(parse_packet(s, i));
            if s[*i] == b',' {
                *i += 1;
            }
        }
        *i += 1;
        Packet::List(v)
    } else {
        let mut n = 0;
        while s[*i].is_ascii_digit() {
            n = n * 10 + (s[*i] - b'0') as u32;
            *i += 1;
        }
        Packet::Int(n)
    }
}

impl Ord for Packet {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Packet::Int(a), Packet::Int(b)) => a.cmp(b),
            (Packet::List(a), Packet::List(b)) => a.cmp(b),
            (Packet::Int(a), Packet::List(b)) => [Packet::Int(*a)][..].cmp(&b[..]),
            (Packet::List(a), Packet::Int(b)) => a[..].cmp(&[Packet::Int(*b)][..]),
        }
    }
}

impl PartialOrd for Packet {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub fn parse(input: &str) -> Vec<Packet> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| parse_packet(l.as_bytes(), &mut 0))
        .collect()
}

pub fn part1(input: &[Packet]) -> impl std::fmt::Display + use<> {
    input
        .chunks(2)
        .enumerate()
        .filter(|(_, p)| p[0] < p[1])
        .map(|(i, _)| i + 1)
        .sum::<usize>()
}

pub fn part2(p: &[Packet]) -> impl std::fmt::Display + use<> {
    let d1 = parse_packet(b"[[2]]", &mut 0);
    let d2 = parse_packet(b"[[6]]", &mut 0);
    let a = p.iter().filter(|x| **x < d1).count() + 1;
    let b = p.iter().filter(|x| **x < d2).count() + 2;
    a * b
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[1,1,3,1,1]
[1,1,5,1,1]

[[1],[2,3,4]]
[[1],4]

[9]
[[8,7,6]]

[[4,4],4,4]
[[4,4],4,4,4]

[7,7,7,7]
[7,7,7]

[]
[3]

[[[]]]
[[]]

[1,[2,[3,[4,[5,6,7]]]],8,9]
[1,[2,[3,[4,[5,6,0]]]],8,9]
";

    #[test]
    fn example() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "13");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "140");
    }
}
