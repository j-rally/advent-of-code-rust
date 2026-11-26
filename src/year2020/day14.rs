//! # Day 14: Docked Docking
//!
//! Masks are parsed into `ones`, `zeros` and `floating` bitsets. Part 2 enumerates every
//! subset of the floating bits with the `(sub - 1) & mask` trick.
use rustc_hash::FxHashMap;

enum Line {
    Mask { ones: u64, floating: u64 },
    Mem { addr: u64, value: u64 },
}

fn read_input(input: &str) -> Vec<Line> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let (lhs, rhs) = line.split_once(" = ").unwrap();
            if lhs == "mask" {
                let (mut ones, mut floating) = (0, 0);
                for c in rhs.bytes() {
                    ones = ones << 1 | u64::from(c == b'1');
                    floating = floating << 1 | u64::from(c == b'X');
                }
                Line::Mask { ones, floating }
            } else {
                let addr = lhs
                    .trim_start_matches("mem[")
                    .trim_end_matches(']')
                    .parse()
                    .unwrap();
                Line::Mem {
                    addr,
                    value: rhs.parse().unwrap(),
                }
            }
        })
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let mut mem = FxHashMap::default();
    let (mut ones, mut floating) = (0, 0);
    for line in read_input(input) {
        match line {
            Line::Mask {
                ones: o,
                floating: f,
            } => (ones, floating) = (o, f),
            Line::Mem { addr, value } => {
                mem.insert(addr, (value & floating) | ones);
            }
        }
    }
    mem.values().sum::<u64>()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let mut mem = FxHashMap::default();
    let (mut ones, mut floating) = (0, 0);
    for line in read_input(input) {
        match line {
            Line::Mask {
                ones: o,
                floating: f,
            } => (ones, floating) = (o, f),
            Line::Mem { addr, value } => {
                let base = (addr | ones) & !floating;
                let mut sub = floating;
                loop {
                    mem.insert(base | sub, value);
                    if sub == 0 {
                        break;
                    }
                    sub = (sub - 1) & floating;
                }
            }
        }
    }
    mem.values().sum::<u64>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "mask = XXXXXXXXXXXXXXXXXXXXXXXXXXXXX1XXXX0X
mem[8] = 11
mem[7] = 101
mem[8] = 0
";

    const EXAMPLE2: &str = "mask = 000000000000000000000000000000X1001X
mem[42] = 100
mask = 00000000000000000000000000000000X0XX
mem[26] = 1
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE1).to_string(), "165");
        assert_eq!(part2(EXAMPLE2).to_string(), "208");
    }
}
