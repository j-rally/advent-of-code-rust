//! # Day 10: Elves Look, Elves Say
//!
//! Straightforward run-length re-encoding on byte vectors, 40 and 50 times.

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

fn run(input: &str, times: usize) -> usize {
    let mut s: Vec<u8> = input.trim().bytes().map(|b| b - b'0').collect();
    for _ in 0..times {
        s = look_say(&s);
    }
    s.len()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    run(input, 40)
}

pub fn part2(input: &str) -> usize {
    run(input, 50)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(look_say(&[1]), vec![1, 1]);
        assert_eq!(look_say(&[1, 1, 1, 2, 2, 1]), vec![3, 1, 2, 2, 1, 1]);
        assert_eq!(run("1", 5), 6);
    }
}
