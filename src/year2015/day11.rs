//! # Day 11: Corporate Policy
//!
//! Increment the password like a base-26 number, jumping straight past any
//! forbidden letter (resetting the suffix to `a`) until all rules hold.

fn increment(p: &mut [u8]) {
    for c in p.iter_mut().rev() {
        if *c == b'z' {
            *c = b'a';
        } else {
            *c += 1;
            break;
        }
    }
    if let Some(i) = p.iter().position(|c| matches!(c, b'i' | b'o' | b'l')) {
        p[i] += 1;
        p[i + 1..].iter_mut().for_each(|c| *c = b'a');
    }
}

fn valid(p: &[u8]) -> bool {
    let straight = p.windows(3).any(|w| w[1] == w[0] + 1 && w[2] == w[1] + 1);
    let mut pairs = 0;
    let mut i = 0;
    while i + 1 < p.len() {
        if p[i] == p[i + 1] {
            pairs += 1;
            i += 2;
        } else {
            i += 1;
        }
    }
    straight && pairs >= 2 && !p.iter().any(|c| matches!(c, b'i' | b'o' | b'l'))
}

fn next(p: &str) -> String {
    let mut p = p.trim().as_bytes().to_vec();
    loop {
        increment(&mut p);
        if valid(&p) {
            return String::from_utf8(p).unwrap();
        }
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> String {
    next(input)
}

pub fn part2(input: &str) -> String {
    next(&next(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert!(!valid(b"hijklmmn"));
        assert!(!valid(b"abbceffg"));
        assert!(!valid(b"abbcegjk"));
        assert_eq!(part1("abcdefgh"), "abcdffaa");
        assert_eq!(part1("ghijklmn"), "ghjaabcc");
    }
}
