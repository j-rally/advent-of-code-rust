//! # Day 4: The Ideal Stocking Stuffer
//!
//! Brute-force MD5 mining. Candidates are checked in parallel batches with
//! rayon; `find_first` keeps the lowest match within each batch.

use md5::{Digest, Md5};
use rayon::prelude::*;

/// The secret key.
pub fn parse(input: &str) -> &str {
    input.trim()
}

pub fn part1(key: &str) -> u32 {
    mine(key, |d| d[0] == 0 && d[1] == 0 && d[2] & 0xf0 == 0)
}

pub fn part2(key: &str) -> u32 {
    mine(key, |d| d[0] == 0 && d[1] == 0 && d[2] == 0)
}

/// Lowest positive number whose decimal form, appended to `key`, gives a digest passing `check`.
fn mine(key: &str, check: fn(&[u8]) -> bool) -> u32 {
    const BATCH: u32 = 1 << 16;
    let prefix = Md5::new_with_prefix(key.as_bytes());
    let mut start = 1;
    loop {
        let found = (start..start + BATCH).into_par_iter().find_first(|&n| {
            let mut hasher = prefix.clone();
            hasher.update(n.to_string().as_bytes());
            check(&hasher.finalize())
        });
        if let Some(n) = found {
            return n;
        }
        start += BATCH;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(parse("abcdef")), 609043);
        assert_eq!(part1(parse("pqrstuv")), 1048970);
    }
}
