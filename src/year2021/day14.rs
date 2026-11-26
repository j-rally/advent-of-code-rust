//! # Day 14: Extended Polymerization
//!
//! Only adjacent pair counts matter, so each step maps pair `AB` with insertion `C` to `AC` and
//! `CB`. Element counts are the first letter of every pair plus the final template letter.

pub struct Polymer {
    template: Vec<usize>,
    /// Element inserted between each pair, or `usize::MAX` for none.
    rules: [[usize; 26]; 26],
}

pub fn parse(input: &str) -> Polymer {
    let mut lines = input.lines().map(str::trim).filter(|l| !l.is_empty());
    let template: Vec<usize> = lines
        .next()
        .unwrap()
        .bytes()
        .map(|b| (b - b'A') as usize)
        .collect();
    let mut rules = [[usize::MAX; 26]; 26];
    for line in lines {
        let b = line.as_bytes();
        rules[(b[0] - b'A') as usize][(b[1] - b'A') as usize] = (b[line.len() - 1] - b'A') as usize;
    }
    Polymer { template, rules }
}

fn solve(polymer: &Polymer, steps: usize) -> u64 {
    let Polymer { template, rules } = polymer;

    let mut pairs = [[0u64; 26]; 26];
    for w in template.windows(2) {
        pairs[w[0]][w[1]] += 1;
    }
    for _ in 0..steps {
        let mut next = [[0u64; 26]; 26];
        for a in 0..26 {
            for b in 0..26 {
                let n = pairs[a][b];
                if n == 0 {
                    continue;
                }
                let c = rules[a][b];
                if c == usize::MAX {
                    next[a][b] += n;
                } else {
                    next[a][c] += n;
                    next[c][b] += n;
                }
            }
        }
        pairs = next;
    }

    let mut counts = [0u64; 26];
    for a in 0..26 {
        counts[a] += pairs[a].iter().sum::<u64>();
    }
    counts[*template.last().unwrap()] += 1;
    let present = counts.iter().filter(|&&c| c > 0);
    present.clone().max().unwrap() - present.min().unwrap()
}

pub fn part1(input: &Polymer) -> impl std::fmt::Display + use<> {
    solve(input, 10)
}

pub fn part2(input: &Polymer) -> impl std::fmt::Display + use<> {
    solve(input, 40)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "NNCB

CH -> B
HH -> N
CB -> H
NH -> C
HB -> C
HC -> B
HN -> C
NN -> C
BH -> H
NC -> B
NB -> B
BN -> B
BB -> N
BC -> B
CC -> N
CN -> C
";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "1588");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "2188189693529");
    }
}
