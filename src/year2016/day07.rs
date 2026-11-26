//! # Day 7: Internet Protocol Version 7
//!
//! Split each address into supernet (outside brackets) and hypernet
//! sequences, then scan windows of 4 (ABBA) or 3 (ABA/BAB) bytes.

fn split(line: &str) -> (Vec<&[u8]>, Vec<&[u8]>) {
    let (mut sup, mut hyp) = (Vec::new(), Vec::new());
    for (i, part) in line.split(['[', ']']).enumerate() {
        if i % 2 == 0 {
            sup.push(part.as_bytes());
        } else {
            hyp.push(part.as_bytes());
        }
    }
    (sup, hyp)
}

fn has_abba(s: &[u8]) -> bool {
    s.windows(4)
        .any(|w| w[0] == w[3] && w[1] == w[2] && w[0] != w[1])
}

fn tls(line: &str) -> bool {
    let (sup, hyp) = split(line);
    sup.iter().any(|s| has_abba(s)) && !hyp.iter().any(|s| has_abba(s))
}

fn ssl(line: &str) -> bool {
    let (sup, hyp) = split(line);
    sup.iter()
        .flat_map(|s| s.windows(3))
        .filter(|w| w[0] == w[2] && w[0] != w[1])
        .any(|w| {
            let bab = [w[1], w[0], w[1]];
            hyp.iter().any(|h| h.windows(3).any(|x| x == bab))
        })
}

fn lines(input: &str) -> impl Iterator<Item = &str> {
    input.lines().map(str::trim).filter(|l| !l.is_empty())
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    lines(input).filter(|l| tls(l)).count()
}

pub fn part2(input: &str) -> usize {
    lines(input).filter(|l| ssl(l)).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(
            part1("abba[mnop]qrst\nabcd[bddb]xyyx\naaaa[qwer]tyui\nioxxoj[asdfgh]zxcvbn\n"),
            2
        );
        assert_eq!(
            part2("aba[bab]xyz\nxyx[xyx]xyx\naaa[kek]eke\nzazbz[bzb]cdb\n"),
            3
        );
    }
}
