//! # Day 16: Dragon Checksum
//!
//! Grow the data with the dragon curve, then compute the checksum in one pass:
//! each checksum digit covers a chunk whose size is the largest power of two
//! dividing the disk length, and is `1` exactly when that chunk has even parity.

fn checksum(seed: &str, len: usize) -> String {
    let mut data: Vec<bool> = seed.trim().bytes().map(|b| b == b'1').collect();
    while data.len() < len {
        let tail: Vec<bool> = data.iter().rev().map(|&b| !b).collect();
        data.push(false);
        data.extend(tail);
    }
    data.truncate(len);
    let chunk = 1 << len.trailing_zeros();
    data.chunks(chunk)
        .map(|c| {
            if c.iter().filter(|&&b| b).count() % 2 == 0 {
                '1'
            } else {
                '0'
            }
        })
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> String {
    checksum(input, 272)
}

pub fn part2(input: &str) -> String {
    checksum(input, 35651584)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(checksum("110010110100", 12), "100");
        assert_eq!(checksum("10000", 20), "01100");
    }
}
