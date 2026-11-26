//! # Day 5: How About a Nice Game of Chess?
//!
//! Hash `door id + index` in parallel batches with rayon, keeping the hits
//! (five leading zero nibbles) in index order and feeding them to each part.

use md5::{Digest, Md5};
use rayon::prelude::*;

/// Calls `f(sixth nibble, seventh nibble)` for every interesting hash in order
/// until it returns `true`.
fn search(door: &str, mut f: impl FnMut(u8, u8) -> bool) {
    const BATCH: u64 = 250_000;
    let door = door.trim().as_bytes();
    let mut start = 0;
    loop {
        let hits: Vec<(u8, u8)> = (start..start + BATCH)
            .into_par_iter()
            .filter_map(|i| {
                let mut buf = [0u8; 20];
                let mut n = i;
                let mut pos = buf.len();
                loop {
                    pos -= 1;
                    buf[pos] = b'0' + (n % 10) as u8;
                    n /= 10;
                    if n == 0 {
                        break;
                    }
                }
                let mut h = Md5::new();
                h.update(door);
                h.update(&buf[pos..]);
                let d = h.finalize();
                (d[0] == 0 && d[1] == 0 && d[2] & 0xf0 == 0).then_some((d[2] & 0xf, d[3] >> 4))
            })
            .collect();
        for (a, b) in hits {
            if f(a, b) {
                return;
            }
        }
        start += BATCH;
    }
}

fn hex(n: u8) -> char {
    char::from_digit(n as u32, 16).unwrap()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> String {
    let mut out = String::new();
    search(input, |a, _| {
        out.push(hex(a));
        out.len() == 8
    });
    out
}

pub fn part2(input: &str) -> String {
    let mut out = [None; 8];
    search(input, |a, b| {
        if (a as usize) < 8 && out[a as usize].is_none() {
            out[a as usize] = Some(hex(b));
        }
        out.iter().all(Option::is_some)
    });
    out.iter().map(|c| c.unwrap()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("abc"), "18f47a30");
        assert_eq!(part2("abc"), "05ace8e3");
    }
}
