//! # Day 25: Full of Hot Air
//!
//! Convert each SNAFU number (balanced base 5) to an integer, sum, and convert back
//! by taking digits with remainders shifted into -2..=2.

fn from_snafu(s: &str) -> i64 {
    s.bytes().fold(0, |n, c| {
        5 * n
            + match c {
                b'=' => -2,
                b'-' => -1,
                c => (c - b'0') as i64,
            }
    })
}

fn to_snafu(mut n: i64) -> String {
    let mut digits = Vec::new();
    while n != 0 {
        let d = (n + 2).rem_euclid(5) - 2;
        digits.push(b"=-012"[(d + 2) as usize]);
        n = (n - d) / 5;
    }
    if digits.is_empty() {
        digits.push(b'0');
    }
    digits.reverse();
    String::from_utf8(digits).unwrap()
}

pub fn parse(input: &str) -> Vec<i64> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(from_snafu)
        .collect()
}

pub fn part1(input: &[i64]) -> impl std::fmt::Display + use<> {
    to_snafu(input.iter().sum())
}

pub fn part2(_input: &[i64]) -> impl std::fmt::Display + use<> {
    "Merry Christmas!"
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str =
        "1=-0-2\n12111\n2=0=\n21\n2=01\n111\n20012\n112\n1=-1=\n1-12\n12\n1=\n122\n";

    #[test]
    fn example() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "2=-1=0");
        assert_eq!(from_snafu("1121-1110-1=0"), 314159265);
        assert_eq!(to_snafu(2022), "1=11-2");
    }
}
