//! # Day 1: Not Quite Lisp
//!
//! Treat `(` as +1 and `)` as -1. Part 1 is the final sum, part 2 the first
//! 1-based position where the running sum drops below zero.

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i32 {
    input.trim().bytes().map(step).sum()
}

pub fn part2(input: &str) -> usize {
    let mut floor = 0;
    for (i, b) in input.trim().bytes().enumerate() {
        floor += step(b);
        if floor < 0 {
            return i + 1;
        }
    }
    unreachable!("Santa never enters the basement")
}

fn step(b: u8) -> i32 {
    match b {
        b'(' => 1,
        b')' => -1,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("(())"), 0);
        assert_eq!(part1("))((((("), 3);
        assert_eq!(part1(")())())"), -3);
        assert_eq!(part2(")"), 1);
        assert_eq!(part2("()())"), 5);
    }
}
