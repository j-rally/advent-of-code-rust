//! # Day 1: Not Quite Lisp
//!
//! Treat `(` as +1 and `)` as -1. Part 1 is the final sum, part 2 the first
//! 1-based position where the running sum drops below zero.

/// One floor change per instruction: `(` is up, `)` is down.
pub fn parse(input: &str) -> Vec<i32> {
    input
        .bytes()
        .filter_map(|b| match b {
            b'(' => Some(1),
            b')' => Some(-1),
            _ => None,
        })
        .collect()
}

pub fn part1(steps: &[i32]) -> i32 {
    steps.iter().sum()
}

pub fn part2(steps: &[i32]) -> usize {
    let mut floor = 0;
    for (i, step) in steps.iter().enumerate() {
        floor += step;
        if floor < 0 {
            return i + 1;
        }
    }
    unreachable!("Santa never enters the basement")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(&parse("(())")), 0);
        assert_eq!(part1(&parse("))(((((")), 3);
        assert_eq!(part1(&parse(")())())")), -3);
        assert_eq!(part2(&parse(")")), 1);
        assert_eq!(part2(&parse("()())")), 5);
    }
}
