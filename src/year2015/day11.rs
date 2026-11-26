//! # Day 11: Corporate Policy
//!
//! Increment the password like a base-26 number, jumping straight past any
//! forbidden letter (resetting the suffix to `a`) until all rules hold.

/// The current password's letters.
pub fn parse(input: &str) -> Vec<u8> {
    input.trim().as_bytes().to_vec()
}

pub fn part1(password: &[u8]) -> String {
    String::from_utf8(next(password)).unwrap()
}

pub fn part2(password: &[u8]) -> String {
    String::from_utf8(next(&next(password))).unwrap()
}

/// The next valid password after `p`.
fn next(p: &[u8]) -> Vec<u8> {
    let mut p = p.to_vec();
    loop {
        increment(&mut p);
        if valid(&p) {
            return p;
        }
    }
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert!(!valid(b"hijklmmn"));
        assert!(!valid(b"abbceffg"));
        assert!(!valid(b"abbcegjk"));
        assert_eq!(part1(&parse("abcdefgh")), "abcdffaa");
        assert_eq!(part1(&parse("ghijklmn")), "ghjaabcc");
    }
}
