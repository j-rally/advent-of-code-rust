//! # Day 8: Matchsticks
//!
//! Part 1 walks each literal counting escape sequences; part 2 only needs to
//! count characters that require escaping plus the two new quotes.

/// The quoted string literals, one per line.
pub fn parse(input: &str) -> Vec<&[u8]> {
    input
        .lines()
        .map(|l| l.trim().as_bytes())
        .filter(|l| !l.is_empty())
        .collect()
}

pub fn part1(literals: &[&[u8]]) -> usize {
    literals.iter().map(|s| s.len() - decoded_len(s)).sum()
}

pub fn part2(literals: &[&[u8]]) -> usize {
    literals
        .iter()
        .map(|s| 2 + s.iter().filter(|&&b| b == b'"' || b == b'\\').count())
        .sum()
}

/// Number of characters the literal `s` represents in memory.
fn decoded_len(s: &[u8]) -> usize {
    let inner = &s[1..s.len() - 1];
    let (mut i, mut n) = (0, 0);
    while i < inner.len() {
        i += match (inner[i], inner.get(i + 1)) {
            (b'\\', Some(b'x')) => 4,
            (b'\\', _) => 2,
            _ => 1,
        };
        n += 1;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\"\"\n\"abc\"\n\"aaa\\\"aaa\"\n\"\\x27\"\n";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 12);
        assert_eq!(part2(&parse(EXAMPLE)), 19);
    }
}
