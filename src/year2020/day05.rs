//! # Day 5: Binary Boarding
//!
//! A boarding pass is a 10-bit binary number (`B`/`R` = 1), which is directly the seat ID.
//! The missing seat is found by XOR-ing the full ID range with every present ID.

/// The seat ID of every boarding pass.
pub fn parse(input: &str) -> Vec<u32> {
    input
        .split_ascii_whitespace()
        .map(|s| {
            s.bytes()
                .fold(0, |acc, c| acc * 2 + u32::from(c == b'B' || c == b'R'))
        })
        .collect()
}

pub fn part1(ids: &[u32]) -> u32 {
    *ids.iter().max().unwrap()
}

pub fn part2(ids: &[u32]) -> u32 {
    let (min, max) = (*ids.iter().min().unwrap(), *ids.iter().max().unwrap());
    let full = (min..=max).fold(0, |a, b| a ^ b);
    ids.iter().fold(full, |a, &b| a ^ b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(parse("FBFBBFFRLR"), vec![357]);
        assert_eq!(part1(&parse("BFFFBBFRRR\nFFFBBBFRRR\nBBFFBBFRLL\n")), 820);
        assert_eq!(part2(&parse("FFFFFFFRRR\nFFFFFFBLLR\n")), 8);
    }
}
