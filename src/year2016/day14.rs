//! # Day 14: One-Time Pad
//!
//! Hashes are computed in parallel batches with rayon and reduced to just the
//! first triple character and a bitmask of five-in-a-row characters, which is
//! all the key search needs. Part 2 stretches each hash 2016 extra times.

use md5::{Digest, Md5};
use rayon::prelude::*;

#[derive(Clone, Copy)]
struct Info {
    triple: Option<u8>,
    fives: u16,
}

fn hex(digest: &[u8], out: &mut [u8; 32]) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for (i, &b) in digest.iter().enumerate() {
        out[2 * i] = HEX[(b >> 4) as usize];
        out[2 * i + 1] = HEX[(b & 0xf) as usize];
    }
}

fn info(salt: &str, index: usize, stretch: usize) -> Info {
    let mut buf = [0u8; 32];
    hex(&Md5::digest(format!("{salt}{index}").as_bytes()), &mut buf);
    for _ in 0..stretch {
        let d = Md5::digest(buf);
        hex(&d, &mut buf);
    }
    // Work on nibble values so the bitmask indexing is trivial.
    let nib: Vec<u8> = buf
        .iter()
        .map(|&c| if c <= b'9' { c - b'0' } else { c - b'a' + 10 })
        .collect();
    let triple = nib
        .windows(3)
        .find(|w| w[0] == w[1] && w[1] == w[2])
        .map(|w| w[0]);
    let fives = nib
        .windows(5)
        .filter(|w| w.iter().all(|&c| c == w[0]))
        .fold(0u16, |m, w| m | (1 << w[0]));
    Info { triple, fives }
}

fn solve(salt: &str, stretch: usize) -> usize {
    let salt = salt.trim();
    let mut infos: Vec<Info> = Vec::new();
    let mut found = 0;
    let mut i = 0;
    loop {
        while infos.len() <= i + 1000 {
            let start = infos.len();
            let batch: Vec<Info> = (start..start + 4000)
                .into_par_iter()
                .map(|j| info(salt, j, stretch))
                .collect();
            infos.extend(batch);
        }
        if let Some(c) = infos[i].triple {
            if infos[i + 1..=i + 1000]
                .iter()
                .any(|n| n.fives & (1 << c) != 0)
            {
                found += 1;
                if found == 64 {
                    return i;
                }
            }
        }
        i += 1;
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    solve(input, 0)
}

pub fn part2(input: &str) -> usize {
    solve(input, 2016)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("abc"), 22728);
        assert_eq!(part2("abc"), 22551);
    }
}
