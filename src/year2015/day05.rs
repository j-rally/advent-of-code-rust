//! # Day 5: Doesn't He Have Intern-Elves For This?
//!
//! Direct implementation of each rule over the bytes of every string.

fn nice1(s: &[u8]) -> bool {
    let vowels = s.iter().filter(|b| b"aeiou".contains(b)).count();
    let double = s.windows(2).any(|w| w[0] == w[1]);
    let bad = s
        .windows(2)
        .any(|w| matches!(w, b"ab" | b"cd" | b"pq" | b"xy"));
    vowels >= 3 && double && !bad
}

fn nice2(s: &[u8]) -> bool {
    let pair =
        (0..s.len().saturating_sub(3)).any(|i| s[i + 2..].windows(2).any(|w| w == &s[i..i + 2]));
    let repeat = s.windows(3).any(|w| w[0] == w[2]);
    pair && repeat
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    input.lines().filter(|l| nice1(l.trim().as_bytes())).count()
}

pub fn part2(input: &str) -> usize {
    input.lines().filter(|l| nice2(l.trim().as_bytes())).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(
            part1("ugknbfddgicrmopn\naaa\njchzalrnumimnmhp\nhaegwjzuvuyypxyu\ndvszwmarrgswjxmb"),
            2
        );
        assert_eq!(
            part2("qjhvhtzxzqqjkmpb\nxxyxx\nuurcxstgjtwhsrwy\nieodomkazucvgmuy\naaa"),
            2
        );
    }
}
