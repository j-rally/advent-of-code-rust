//! # Day 1: Report Repair
//!
//! A presence table indexed by value makes pairs a single lookup; triples loop over
//! pairs and look up the third entry.
fn read_input(input: &str) -> Vec<usize> {
    input
        .split_ascii_whitespace()
        .map(|s| s.parse().unwrap())
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let nums = read_input(input);
    let mut seen = [false; 2021];
    for &n in &nums {
        if n <= 2020 {
            if seen[2020 - n] {
                return n * (2020 - n);
            }
            seen[n] = true;
        }
    }
    unreachable!()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let nums = read_input(input);
    let mut count = [0u8; 2021];
    for &n in &nums {
        if n <= 2020 {
            count[n] += 1;
        }
    }
    for (i, &a) in nums.iter().enumerate() {
        for &b in &nums[i + 1..] {
            if a + b >= 2020 {
                continue;
            }
            let c = 2020 - a - b;
            let needed = 1 + u8::from(c == a) + u8::from(c == b);
            if count[c] >= needed {
                return a * b * c;
            }
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "1721\n979\n366\n299\n675\n1456\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "514579");
        assert_eq!(part2(EXAMPLE).to_string(), "241861950");
    }
}
