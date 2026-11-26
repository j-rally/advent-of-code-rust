//! # Day 4: High-Entropy Passphrases
//!
//! A passphrase is valid when all its words are distinct. For part 2 each word's letters
//! are sorted first so that anagrams collapse to the same key.

use rustc_hash::FxHashSet;

fn count_valid(input: &str, key: fn(&str) -> String) -> usize {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter(|l| {
            let mut seen = FxHashSet::default();
            l.split_whitespace().all(|w| seen.insert(key(w)))
        })
        .count()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    count_valid(input, |w| w.to_string())
}

pub fn part2(input: &str) -> usize {
    count_valid(input, |w| {
        let mut b: Vec<u8> = w.bytes().collect();
        b.sort_unstable();
        String::from_utf8(b).unwrap()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(
            part1("aa bb cc dd ee\naa bb cc dd aa\naa bb cc dd aaa\n"),
            2
        );
        let p2 = "abcde fghij\nabcde xyz ecdab\na ab abc abd abf abj\niiii oiii ooii oooi oooo\noiii ioii iioi iiio\n";
        assert_eq!(part2(p2), 3);
    }
}
