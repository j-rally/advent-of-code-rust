//! # Day 5: Alchemical Reduction
//!
//! A stack reduces the polymer in one pass. Part 2 reuses the already reduced polymer as the
//! starting point for each of the 26 candidate removals.

fn react(polymer: impl Iterator<Item = u8>) -> Vec<u8> {
    let mut stack: Vec<u8> = Vec::new();
    for b in polymer {
        if stack.last().is_some_and(|&t| t ^ b == 0x20) {
            stack.pop();
        } else {
            stack.push(b);
        }
    }
    stack
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    react(input.trim().bytes()).len()
}

pub fn part2(input: &str) -> usize {
    let base = react(input.trim().bytes());
    (b'a'..=b'z')
        .map(|c| react(base.iter().copied().filter(|&b| b | 0x20 != c)).len())
        .min()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("dabAcCaCBAcCcaDA\n"), 10);
        assert_eq!(part2("dabAcCaCBAcCcaDA\n"), 4);
    }
}
