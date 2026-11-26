//! # Day 16: Permutation Promenade
//!
//! Moves are parsed once and applied to the line of programs. For a billion dances we
//! detect when the arrangement repeats and skip all whole cycles.

use rustc_hash::FxHashMap;

enum Move {
    Spin(usize),
    Exchange(usize, usize),
    Partner(u8, u8),
}

fn read_input(input: &str) -> Vec<Move> {
    input
        .trim()
        .split(',')
        .map(|m| {
            let m = m.trim();
            let rest = &m[1..];
            match m.as_bytes()[0] {
                b's' => Move::Spin(rest.parse().unwrap()),
                b'x' => {
                    let (a, b) = rest.split_once('/').unwrap();
                    Move::Exchange(a.parse().unwrap(), b.parse().unwrap())
                }
                b'p' => {
                    let b = rest.as_bytes();
                    Move::Partner(b[0], b[2])
                }
                other => panic!("unknown move {}", other as char),
            }
        })
        .collect()
}

fn dance(line: &mut [u8], moves: &[Move]) {
    for m in moves {
        match *m {
            Move::Spin(n) => line.rotate_right(n),
            Move::Exchange(a, b) => line.swap(a, b),
            Move::Partner(a, b) => {
                let i = line.iter().position(|&c| c == a).unwrap();
                let j = line.iter().position(|&c| c == b).unwrap();
                line.swap(i, j);
            }
        }
    }
}

fn run(input: &str, programs: u8, times: usize) -> String {
    let moves = read_input(input);
    let mut line: Vec<u8> = (b'a'..b'a' + programs).collect();
    let mut seen: FxHashMap<Vec<u8>, usize> = FxHashMap::default();
    let mut history: Vec<Vec<u8>> = Vec::new();
    for i in 0..times {
        if let Some(&start) = seen.get(&line) {
            let cycle = i - start;
            let idx = start + (times - start) % cycle;
            return String::from_utf8(history[idx].clone()).unwrap();
        }
        seen.insert(line.clone(), i);
        history.push(line.clone());
        dance(&mut line, &moves);
    }
    String::from_utf8(line).unwrap()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> String {
    run(input, 16, 1)
}

pub fn part2(input: &str) -> String {
    run(input, 16, 1_000_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(run("s1,x3/4,pe/b", 5, 1), "baedc");
        assert_eq!(run("s1,x3/4,pe/b", 5, 2), "ceadb");
        assert_eq!(
            run("s1,x3/4,pe/b", 5, 1_000_000_000),
            run("s1,x3/4,pe/b", 5, 4)
        );
    }
}
