//! # Day 2: Rock Paper Scissors
//!
//! Map each line to (opponent, second column) in 0..3 and score with modular arithmetic.

pub fn parse(input: &str) -> Vec<(u32, u32)> {
    input
        .lines()
        .filter(|l| l.trim().len() >= 3)
        .map(|l| {
            let b = l.trim().as_bytes();
            ((b[0] - b'A') as u32, (b[2] - b'X') as u32)
        })
        .collect()
}

pub fn part1(input: &[(u32, u32)]) -> impl std::fmt::Display + use<> {
    input
        .iter()
        .map(|&(a, b)| b + 1 + 3 * ((b + 4 - a) % 3))
        .sum::<u32>()
}

pub fn part2(input: &[(u32, u32)]) -> impl std::fmt::Display + use<> {
    input
        .iter()
        .map(|&(a, r)| {
            let b = (a + r + 2) % 3;
            b + 1 + 3 * r
        })
        .sum::<u32>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "A Y\nB X\nC Z\n";

    #[test]
    fn example() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "15");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "12");
    }
}
