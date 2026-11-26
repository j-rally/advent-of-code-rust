//! # Day 7: Internet Protocol Version 7
//!
//! Split each address into supernet (outside brackets) and hypernet
//! sequences, then scan windows of 4 (ABBA) or 3 (ABA/BAB) bytes.

/// An address split into its supernet and hypernet sequences.
pub struct Address<'a> {
    supernet: Vec<&'a [u8]>,
    hypernet: Vec<&'a [u8]>,
}

pub fn parse(input: &str) -> Vec<Address<'_>> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let (mut supernet, mut hypernet) = (Vec::new(), Vec::new());
            for (i, part) in line.split(['[', ']']).enumerate() {
                if i % 2 == 0 {
                    supernet.push(part.as_bytes());
                } else {
                    hypernet.push(part.as_bytes());
                }
            }
            Address { supernet, hypernet }
        })
        .collect()
}

pub fn part1(addresses: &[Address<'_>]) -> usize {
    addresses.iter().filter(|a| tls(a)).count()
}

pub fn part2(addresses: &[Address<'_>]) -> usize {
    addresses.iter().filter(|a| ssl(a)).count()
}

fn has_abba(s: &[u8]) -> bool {
    s.windows(4)
        .any(|w| w[0] == w[3] && w[1] == w[2] && w[0] != w[1])
}

fn tls(a: &Address<'_>) -> bool {
    a.supernet.iter().any(|s| has_abba(s)) && !a.hypernet.iter().any(|s| has_abba(s))
}

fn ssl(a: &Address<'_>) -> bool {
    a.supernet
        .iter()
        .flat_map(|s| s.windows(3))
        .filter(|w| w[0] == w[2] && w[0] != w[1])
        .any(|w| {
            let bab = [w[1], w[0], w[1]];
            a.hypernet.iter().any(|h| h.windows(3).any(|x| x == bab))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let ex1 = "abba[mnop]qrst\nabcd[bddb]xyyx\naaaa[qwer]tyui\nioxxoj[asdfgh]zxcvbn\n";
        assert_eq!(part1(&parse(ex1)), 2);
        let ex2 = "aba[bab]xyz\nxyx[xyx]xyx\naaa[kek]eke\nzazbz[bzb]cdb\n";
        assert_eq!(part2(&parse(ex2)), 3);
    }
}
