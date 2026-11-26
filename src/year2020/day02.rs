//! # Day 2: Password Philosophy
//!
//! Each line is split on `-`, space and `:` into the policy numbers, letter and password.

pub struct Entry<'a> {
    lo: usize,
    hi: usize,
    letter: u8,
    password: &'a [u8],
}

pub fn parse(input: &str) -> Vec<Entry<'_>> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let mut it = line.split(['-', ' ', ':']).filter(|s| !s.is_empty());
            Entry {
                lo: it.next().unwrap().parse().unwrap(),
                hi: it.next().unwrap().parse().unwrap(),
                letter: it.next().unwrap().as_bytes()[0],
                password: it.next().unwrap().as_bytes(),
            }
        })
        .collect()
}

pub fn part1(entries: &[Entry<'_>]) -> usize {
    entries
        .iter()
        .filter(|e| {
            let n = e.password.iter().filter(|&&c| c == e.letter).count();
            (e.lo..=e.hi).contains(&n)
        })
        .count()
}

pub fn part2(entries: &[Entry<'_>]) -> usize {
    entries
        .iter()
        .filter(|e| {
            let at = |i: usize| e.password.get(i - 1) == Some(&e.letter);
            at(e.lo) != at(e.hi)
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "1-3 a: abcde\n1-3 b: cdefg\n2-9 c: ccccccccc\n";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 2);
        assert_eq!(part2(&parse(EXAMPLE)), 1);
    }
}
