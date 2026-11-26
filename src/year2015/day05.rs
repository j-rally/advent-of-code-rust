//! # Day 5: Doesn't He Have Intern-Elves For This?
//!
//! Direct implementation of each rule over the bytes of every string.

/// The strings to classify.
pub fn parse(input: &str) -> Vec<&[u8]> {
    input
        .lines()
        .map(|l| l.trim().as_bytes())
        .filter(|l| !l.is_empty())
        .collect()
}

pub fn part1(strings: &[&[u8]]) -> usize {
    strings.iter().filter(|s| nice1(s)).count()
}

pub fn part2(strings: &[&[u8]]) -> usize {
    strings.iter().filter(|s| nice2(s)).count()
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let ex1 = "ugknbfddgicrmopn\naaa\njchzalrnumimnmhp\nhaegwjzuvuyypxyu\ndvszwmarrgswjxmb";
        assert_eq!(part1(&parse(ex1)), 2);
        let ex2 = "qjhvhtzxzqqjkmpb\nxxyxx\nuurcxstgjtwhsrwy\nieodomkazucvgmuy\naaa";
        assert_eq!(part2(&parse(ex2)), 2);
    }
}
