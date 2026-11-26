//! # Day 3: Lobby
//!
//! Part 1 tracks the best tens digit seen so far while scanning for the units digit. Part 2
//! greedily keeps a monotonic stack of 12 digits, popping smaller digits while enough remain.

/// The digits of each battery bank.
pub fn parse(input: &str) -> Vec<Vec<u32>> {
    input
        .lines()
        .map(|line| line.chars().filter_map(|c| c.to_digit(10)).collect())
        .collect()
}

pub fn part1(banks: &[Vec<u32>]) -> usize {
    let mut sum = 0;

    for digits in banks {
        if digits.len() < 2 {
            continue;
        }

        let mut max_number = 0;
        // left_max tracks the highest digit seen so far
        let mut left_max = digits[0];

        // Iterate right pointer through remaining digits
        for &right in &digits[1..] {
            // Form a two-digit number with left_max and current right digit
            let number = left_max * 10 + right;
            max_number = max_number.max(number);

            // Update left_max for next iteration
            left_max = left_max.max(right);
        }

        sum += max_number;
    }

    sum as usize
}

pub fn part2(banks: &[Vec<u32>]) -> usize {
    let target_len = 12;
    let mut sum = 0;

    for digits in banks {
        if digits.len() < target_len {
            continue;
        }

        // Greedy approach: select 12 digits that form the maximum number
        let mut selected: Vec<u32> = Vec::new();

        for (i, &digit) in digits.iter().enumerate() {
            // While we can still remove digits from selected and current digit is larger
            // and we have enough remaining digits to reach target_len
            while selected.last().is_some_and(|&last| last < digit)
                && selected.len() + (digits.len() - i) > target_len
            {
                selected.pop();
            }

            if selected.len() < target_len {
                selected.push(digit);
            }
        }

        // Convert selected digits to a number
        let number = selected
            .iter()
            .fold(0u64, |number, &digit| number * 10 + digit as u64);

        sum += number;
    }

    sum as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
987654321111111
811111111111119
234234234234278
818181911112111";

    #[test]
    fn test_simple() {
        assert_eq!(part1(&parse("91112")), 92);
    }

    #[test]
    fn test_simple_part2() {
        // From "987654321111111" we should select the 12 largest digits
        // Greedy: 9,8,7,6,5,4,3,2,1,1,1,1 = 987654321111
        assert_eq!(part2(&parse("987654321111111")), 987654321111);
    }

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 357);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 3121910778619);
    }
}
