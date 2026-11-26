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

/// Returns the fully reacted polymer.
pub fn parse(input: &str) -> Vec<u8> {
    react(input.trim().bytes())
}

pub fn part1(polymer: &[u8]) -> usize {
    polymer.len()
}

pub fn part2(base: &[u8]) -> usize {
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
        assert_eq!(part1(&parse("dabAcCaCBAcCcaDA\n")), 10);
        assert_eq!(part2(&parse("dabAcCaCBAcCcaDA\n")), 4);
    }
}
