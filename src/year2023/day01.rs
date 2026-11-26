//! # Day 1: Trebuchet?!
//!
//! Take the first and last digit of each line. Part 2 first rewrites spelled-out digits in place,
//! keeping their outer letters (`"eight"` -> `"e8t"`) so overlapping words like `"eightwo"` work.

/// Part 2 reads spelled-out digits that part 1 must ignore, so each part reads the raw text.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    input.lines().map(calibration_value).sum()
}

pub fn part2(input: &str) -> u32 {
    const WORDS: [(&str, &str); 9] = [
        ("one", "o1e"),
        ("two", "t2o"),
        ("three", "t3e"),
        ("four", "f4r"),
        ("five", "f5e"),
        ("six", "s6x"),
        ("seven", "s7n"),
        ("eight", "e8t"),
        ("nine", "n9e"),
    ];
    input
        .lines()
        .map(|line| {
            let replaced = WORDS
                .iter()
                .fold(line.to_string(), |s, (word, digit)| s.replace(word, digit));
            calibration_value(&replaced)
        })
        .sum()
}

fn calibration_value(line: &str) -> u32 {
    let mut digits = line.chars().filter_map(|c| c.to_digit(10));
    let first = digits.next().unwrap_or(0);
    let last = digits.next_back().unwrap_or(first);
    first * 10 + last
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "1abc2
pqr3stu8vwx
a1b2c3d4e5f
treb7uchet";
        assert_eq!(part1(parse(input)), 142);
    }

    #[test]
    fn test_part2() {
        let input = "two1nine
eightwothree
abcone2threexyz
xtwone3four
4nineeightseven2
zoneight234
7pqrstsixteen";
        assert_eq!(part2(parse(input)), 281);
    }
}
