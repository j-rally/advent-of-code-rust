//! # Day 4: High-Entropy Passphrases
//!
//! A passphrase is valid when all its words are distinct. For part 2 each word's letters
//! are sorted first so that anagrams collapse to the same key.

use rustc_hash::FxHashSet;

pub fn parse(input: &str) -> Vec<Vec<&str>> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.split_whitespace().collect())
        .collect()
}

fn count_valid(phrases: &[Vec<&str>], key: fn(&str) -> String) -> usize {
    phrases
        .iter()
        .filter(|words| {
            let mut seen = FxHashSet::default();
            words.iter().all(|w| seen.insert(key(w)))
        })
        .count()
}

pub fn part1(phrases: &[Vec<&str>]) -> usize {
    count_valid(phrases, |w| w.to_string())
}

pub fn part2(phrases: &[Vec<&str>]) -> usize {
    count_valid(phrases, |w| {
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
        let p1 = "aa bb cc dd ee\naa bb cc dd aa\naa bb cc dd aaa\n";
        assert_eq!(part1(&parse(p1)), 2);
        let p2 = "abcde fghij\nabcde xyz ecdab\na ab abc abd abf abj\niiii oiii ooii oooi oooo\noiii ioii iioi iiio\n";
        assert_eq!(part2(&parse(p2)), 3);
    }
}
