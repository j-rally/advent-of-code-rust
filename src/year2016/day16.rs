//! # Day 16: Dragon Checksum
//!
//! Grow the data with the dragon curve, then compute the checksum in one pass:
//! each checksum digit covers a chunk whose size is the largest power of two
//! dividing the disk length, and is `1` exactly when that chunk has even parity.

/// The initial state as bits.
pub fn parse(input: &str) -> Vec<bool> {
    input.trim().bytes().map(|b| b == b'1').collect()
}

pub fn part1(seed: &[bool]) -> String {
    checksum(seed, 272)
}

pub fn part2(seed: &[bool]) -> String {
    checksum(seed, 35651584)
}

fn checksum(seed: &[bool], len: usize) -> String {
    let mut data = seed.to_vec();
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(checksum(&parse("110010110100"), 12), "100");
        assert_eq!(checksum(&parse("10000"), 20), "01100");
    }
}
