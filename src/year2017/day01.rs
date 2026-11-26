//! # Day 1: Inverse Captcha
//!
//! Compare each digit with the digit `offset` positions further around the circular list
//! and sum the digits that match. Part 1 uses offset 1, part 2 uses half the length.

pub fn parse(input: &str) -> Vec<u32> {
    input.trim().bytes().map(|b| (b - b'0') as u32).collect()
}

fn captcha(digits: &[u32], offset: usize) -> u32 {
    let n = digits.len();
    (0..n)
        .filter(|&i| digits[i] == digits[(i + offset) % n])
        .map(|i| digits[i])
        .sum()
}

pub fn part1(digits: &[u32]) -> u32 {
    captcha(digits, 1)
}

pub fn part2(digits: &[u32]) -> u32 {
    captcha(digits, digits.len() / 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(&parse("1122")), 3);
        assert_eq!(part1(&parse("1111")), 4);
        assert_eq!(part1(&parse("1234")), 0);
        assert_eq!(part1(&parse("91212129")), 9);
        assert_eq!(part2(&parse("1212")), 6);
        assert_eq!(part2(&parse("1221")), 0);
        assert_eq!(part2(&parse("123425")), 4);
        assert_eq!(part2(&parse("123123")), 12);
        assert_eq!(part2(&parse("12131415")), 4);
    }
}
