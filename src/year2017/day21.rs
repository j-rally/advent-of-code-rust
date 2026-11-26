//! # Day 21: Fractal Art
//!
//! Patterns are encoded as bitmasks and every rotation/flip of each rule is expanded into
//! direct lookup tables (16 entries for 2x2, 512 for 3x3), so each block is a single lookup.

type Pattern = Vec<Vec<bool>>;

fn parse_pattern(s: &str) -> Pattern {
    s.split('/')
        .map(|row| row.bytes().map(|b| b == b'#').collect())
        .collect()
}

fn encode(p: &Pattern) -> usize {
    p.iter()
        .flatten()
        .enumerate()
        .fold(0, |acc, (i, &b)| if b { acc | 1 << i } else { acc })
}

fn rotate(p: &Pattern) -> Pattern {
    let n = p.len();
    (0..n)
        .map(|r| (0..n).map(|c| p[n - 1 - c][r]).collect())
        .collect()
}

fn flip(p: &Pattern) -> Pattern {
    p.iter()
        .map(|row| row.iter().rev().copied().collect())
        .collect()
}

fn rules(input: &str) -> (Vec<usize>, Vec<usize>) {
    let mut two = vec![0; 16];
    let mut three = vec![0; 512];
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let (from, to) = line.split_once("=>").unwrap();
        let mut p = parse_pattern(from.trim());
        let out = encode(&parse_pattern(to.trim()));
        let table = if p.len() == 2 { &mut two } else { &mut three };
        for _ in 0..4 {
            table[encode(&p)] = out;
            table[encode(&flip(&p))] = out;
            p = rotate(&p);
        }
    }
    (two, three)
}

fn run(input: &str, iterations: usize) -> usize {
    let (two, three) = rules(input);
    let mut size = 3;
    let mut grid: Vec<bool> = parse_pattern(".#./..#/###").concat();
    for _ in 0..iterations {
        let (b, table) = if size % 2 == 0 {
            (2, &two)
        } else {
            (3, &three)
        };
        let nb = b + 1;
        let blocks = size / b;
        let nsize = blocks * nb;
        let mut next = vec![false; nsize * nsize];
        for by in 0..blocks {
            for bx in 0..blocks {
                let mut key = 0;
                for r in 0..b {
                    for c in 0..b {
                        if grid[(by * b + r) * size + bx * b + c] {
                            key |= 1 << (r * b + c);
                        }
                    }
                }
                let out = table[key];
                for r in 0..nb {
                    for c in 0..nb {
                        next[(by * nb + r) * nsize + bx * nb + c] = out >> (r * nb + c) & 1 == 1;
                    }
                }
            }
        }
        grid = next;
        size = nsize;
    }
    grid.iter().filter(|&&b| b).count()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    run(input, 5)
}

pub fn part2(input: &str) -> usize {
    run(input, 18)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let example = "../.# => ##./#../...\n.#./..#/### => #..#/..../..../#..#\n";
        assert_eq!(run(example, 2), 12);
    }
}
