//! # Day 2: Password Philosophy
//!
//! Each line is split on `-`, space and `:` into the policy numbers, letter and password.
fn read_input(input: &str) -> impl Iterator<Item = (usize, usize, u8, &[u8])> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let mut it = line.split(['-', ' ', ':']).filter(|s| !s.is_empty());
            let lo = it.next().unwrap().parse().unwrap();
            let hi = it.next().unwrap().parse().unwrap();
            let ch = it.next().unwrap().as_bytes()[0];
            let pw = it.next().unwrap().as_bytes();
            (lo, hi, ch, pw)
        })
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    read_input(input)
        .filter(|&(lo, hi, ch, pw)| {
            let n = pw.iter().filter(|&&c| c == ch).count();
            (lo..=hi).contains(&n)
        })
        .count()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    read_input(input)
        .filter(|&(lo, hi, ch, pw)| (pw.get(lo - 1) == Some(&ch)) != (pw.get(hi - 1) == Some(&ch)))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "1-3 a: abcde\n1-3 b: cdefg\n2-9 c: ccccccccc\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "2");
        assert_eq!(part2(EXAMPLE).to_string(), "1");
    }
}
