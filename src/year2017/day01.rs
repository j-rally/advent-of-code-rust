//! # Day 1: Inverse Captcha
//!
//! Compare each digit with the digit `offset` positions further around the circular list
//! and sum the digits that match. Part 1 uses offset 1, part 2 uses half the length.

fn digits(input: &str) -> Vec<u32> {
    input.trim().bytes().map(|b| (b - b'0') as u32).collect()
}

fn captcha(digits: &[u32], offset: usize) -> u32 {
    let n = digits.len();
    (0..n)
        .filter(|&i| digits[i] == digits[(i + offset) % n])
        .map(|i| digits[i])
        .sum()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    captcha(&digits(input), 1)
}

pub fn part2(input: &str) -> u32 {
    let d = digits(input);
    captcha(&d, d.len() / 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("1122"), 3);
        assert_eq!(part1("1111"), 4);
        assert_eq!(part1("1234"), 0);
        assert_eq!(part1("91212129"), 9);
        assert_eq!(part2("1212"), 6);
        assert_eq!(part2("1221"), 0);
        assert_eq!(part2("123425"), 4);
        assert_eq!(part2("123123"), 12);
        assert_eq!(part2("12131415"), 4);
    }
}
