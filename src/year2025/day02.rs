//! # Day 2: Gift Shop
//!
//! Brute force over every ID in every range. Part 1 rejects IDs made of one half repeated twice;
//! part 2 rejects IDs made of any pattern repeated at least twice.

/// The inclusive ID ranges.
pub fn parse(input: &str) -> Vec<(usize, usize)> {
    input
        .split(',')
        .map(|range| {
            let (first, last) = range.trim().split_once('-').unwrap();
            (first.parse().unwrap(), last.parse().unwrap())
        })
        .collect()
}

pub fn part1(ranges: &[(usize, usize)]) -> usize {
    sum_invalid(ranges, is_valid)
}

pub fn part2(ranges: &[(usize, usize)]) -> usize {
    sum_invalid(ranges, is_valid_2)
}

fn sum_invalid(ranges: &[(usize, usize)], is_valid: fn(usize) -> bool) -> usize {
    ranges
        .iter()
        .flat_map(|&(first, last)| first..=last)
        .filter(|&id| !is_valid(id))
        .sum()
}

fn is_valid(id: usize) -> bool {
    // If the first half equals the second half when split down the middle, it's invalid
    let s = id.to_string();
    let len = s.len();

    // Odd-length numbers are always valid
    if len % 2 == 1 {
        return true;
    }

    let (first_half, second_half) = s.split_at(len / 2);
    first_half != second_half
}

fn is_valid_2(id: usize) -> bool {
    // Return false (invalid) if it's a repeating pattern entirely, with at least 1 repeat
    let s = id.to_string();
    let len = s.len();

    // Try all possible pattern lengths from 1 to len/2
    for pattern_len in 1..=len / 2 {
        // Check if the length is divisible by the pattern length
        if len % pattern_len == 0 {
            let pattern = &s[0..pattern_len];
            let repeats = len / pattern_len;

            // Check if repeating the pattern gives us the original string
            if pattern.repeat(repeats) == s {
                // It's a repeating pattern, so invalid
                return false;
            }
        }
    }

    // No repeating pattern found, so valid
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,
1698522-1698528,446443-446449,38593856-38593862,565653-565659,
824824821-824824827,2121212118-2121212124";

    #[test]
    fn test_is_valid() {
        // Even-length numbers
        assert!(!is_valid(11)); // "1" == "1", invalid
        assert!(is_valid(12)); // "1" != "2", valid
        assert!(!is_valid(22)); // "2" == "2", invalid
        assert!(!is_valid(99)); // "9" == "9", invalid
        assert!(!is_valid(1212)); // "12" == "12", invalid
        assert!(is_valid(1211)); // "12" != "11", valid
        assert!(!is_valid(1010)); // "10" == "10", invalid

        // Odd-length numbers are always valid
        assert!(is_valid(101));
        assert!(is_valid(111));
        assert!(is_valid(123));
    }

    #[test]
    fn test_is_valid_2() {
        // Repeating patterns are invalid
        assert!(!is_valid_2(11)); // "1" repeated 2 times
        assert!(!is_valid_2(111)); // "1" repeated 3 times
        assert!(!is_valid_2(1212)); // "12" repeated 2 times
        assert!(!is_valid_2(121212)); // "12" repeated 3 times
        assert!(!is_valid_2(123123)); // "123" repeated 2 times
        assert!(!is_valid_2(9999)); // "9" repeated 4 times

        // Non-repeating patterns are valid
        assert!(is_valid_2(12)); // no repeat
        assert!(is_valid_2(123)); // no repeat
        assert!(is_valid_2(1234)); // no repeat
        assert!(is_valid_2(1211)); // not a repeating pattern
    }

    #[test]
    fn test_small_range() {
        assert_eq!(part1(&parse("11-22")), 33); // 11 + 22
        assert_eq!(part1(&parse("95-115")), 99); // just 99
        assert_eq!(part1(&parse("998-1012")), 1010); // just 1010
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 1227775554);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 4174379265);
    }
}
