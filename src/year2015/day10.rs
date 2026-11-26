//! # Day 10: Elves Look, Elves Say
//!
//! Straightforward run-length re-encoding on byte vectors, 40 and 50 times.

/// The starting sequence as digit values.
pub fn parse(input: &str) -> Vec<u8> {
    input.trim().bytes().map(|b| b - b'0').collect()
}

pub fn part1(digits: &[u8]) -> usize {
    expand(digits, 40)
}

pub fn part2(digits: &[u8]) -> usize {
    expand(digits, 50)
}

/// Length of the sequence after `times` rounds of look-and-say.
fn expand(digits: &[u8], times: usize) -> usize {
    let mut s = digits.to_vec();
    for _ in 0..times {
        s = look_say(&s);
    }
    s.len()
}

fn look_say(s: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() * 2);
    let mut i = 0;
    while i < s.len() {
        let mut j = i;
        while j < s.len() && s[j] == s[i] {
            j += 1;
        }
        out.push((j - i) as u8);
        out.push(s[i]);
        i = j;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(look_say(&[1]), vec![1, 1]);
        assert_eq!(look_say(&[1, 1, 1, 2, 2, 1]), vec![3, 1, 2, 2, 1, 1]);
        assert_eq!(expand(&parse("1"), 5), 6);
    }
}
