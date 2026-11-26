//! # Day 5: Binary Boarding
//!
//! A boarding pass is a 10-bit binary number (`B`/`R` = 1), which is directly the seat ID.
//! The missing seat is found by XOR-ing the full ID range with every present ID.
fn ids(input: &str) -> Vec<u32> {
    input
        .split_ascii_whitespace()
        .map(|s| {
            s.bytes()
                .fold(0, |acc, c| acc * 2 + u32::from(c == b'B' || c == b'R'))
        })
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    ids(input).into_iter().max().unwrap()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let ids = ids(input);
    let (min, max) = (*ids.iter().min().unwrap(), *ids.iter().max().unwrap());
    let full = (min..=max).fold(0, |a, b| a ^ b);
    ids.iter().fold(full, |a, &b| a ^ b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(ids("FBFBBFFRLR"), vec![357]);
        assert_eq!(
            part1("BFFFBBFRRR\nFFFBBBFRRR\nBBFFBBFRLL\n").to_string(),
            "820"
        );
        assert_eq!(part2("FFFFFFFRRR\nFFFFFFBLLR\n").to_string(), "8");
    }
}
