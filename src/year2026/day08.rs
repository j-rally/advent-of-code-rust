//! # Day 8: Word Pass
//!
//! Extends the seed step by step until it's long enough to hold the password, then reads it.

/// The puzzle input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Params {
    pub seed: Vec<u8>,
    /// 1-based: the password starts at the `start`th letter.
    pub start: usize,
    pub length: usize,
}

pub fn parse(input: &str) -> Params {
    let value = |label: &str| {
        input
            .lines()
            .find_map(|l| l.strip_prefix(label))
            .unwrap()
            .trim()
    };
    Params {
        seed: value("Seed:").as_bytes().to_vec(),
        start: value("Password start:").parse().unwrap(),
        length: value("Password length:").parse().unwrap(),
    }
}

pub fn part1(params: &Params) -> String {
    let first = params.start - 1;
    let text = extend(&params.seed, first + params.length);
    String::from_utf8(text[first..first + params.length].to_vec()).unwrap()
}

/// The same, but the start is 10¹⁴ letters further on: far too long to build, so each letter is
/// traced back to the seed instead.
pub fn part2(params: &Params) -> String {
    let first = params.start as u64 - 1 + 100_000_000_000_000;
    (first..first + params.length as u64)
        .map(|i| letter_at(&params.seed, i) as char)
        .collect()
}

/// The letter at index `i` (0-based) of the fully extended string, without building it.
///
/// Every letter past the seed is a copy of an earlier one. Before step `n` the string has
/// `seed + n(n-1)/2` letters, and step `n` appends the `n` letters from index `n - 1` reversed,
/// so offset `k` in that block came from index `(n - 1) + (n - 1 - k)`. Following that back
/// lands in the seed after a few jumps: an index around `n²/2` jumps to around `2n`.
fn letter_at(seed: &[u8], mut i: u64) -> u8 {
    let s = seed.len() as u64;
    // Length of the string before step `n`.
    let before = |n: u64| s + n * (n - 1) / 2;
    while i >= s {
        // The step whose block holds `i`: the largest `n` with `before(n) <= i`. Solving
        // n(n-1)/2 = i - s gives about this; the loops fix any rounding.
        let mut n = (8 * (i - s) + 1).isqrt().div_ceil(2);
        while before(n) > i {
            n -= 1;
        }
        while before(n + 1) <= i {
            n += 1;
        }
        let k = i - before(n);
        i = (n - 1) + (n - 1 - k);
    }
    seed[i as usize]
}

/// Runs steps 1, 2, 3, … on `seed` until the string is at least `len` letters long. Step `n`
/// copies the `n` letters starting at the `n`th (index `n - 1`) to the end, reversed.
fn extend(seed: &[u8], len: usize) -> Vec<u8> {
    let mut text = seed.to_vec();
    let mut n = 1;
    while text.len() < len {
        let copied: Vec<u8> = text[n - 1..2 * n - 1].iter().rev().copied().collect();
        text.extend(copied);
        n += 1;
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"Seed: abcde
Password start: 60
Password length: 8
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), "dceacbed");
    }

    /// The string after each of the example's first 11 steps.
    #[test]
    fn example_steps() {
        let steps = [
            "abcdea",
            "abcdeacb",
            "abcdeacbedc",
            "abcdeacbedccaed",
            "abcdeacbedccaedebcae",
            "abcdeacbedccaedebcaecdebca",
            "abcdeacbedccaedebcaecdebcaaccdebc",
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb",
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde",
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd",
            "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc",
        ];
        for expected in steps {
            // Each step's string is the shortest that reaches its own length.
            let text = extend(b"abcde", expected.len());
            assert_eq!(String::from_utf8(text).unwrap(), expected);
        }
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), "edebcaac");
    }

    /// Tracing back gives the same letter as building the string, at every position.
    #[test]
    fn letter_at_matches_extend() {
        let text = extend(b"abcde", 5_000);
        for (i, &letter) in text.iter().enumerate() {
            assert_eq!(letter_at(b"abcde", i as u64), letter, "index {i}");
        }
    }

    #[test]
    fn parses_params() {
        let params = parse(EXAMPLE);
        assert_eq!(params.seed, b"abcde");
        assert_eq!((params.start, params.length), (60, 8));
    }
}
