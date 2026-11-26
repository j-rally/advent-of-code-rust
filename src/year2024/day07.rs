//! # Day 7: Bridge Repair
//!
//! Breadth-first expansion of every possible left-to-right result, pruning values that already
//! exceed the target. Part 2 adds the concatenation operator.

pub fn parse(input: &str) -> Vec<Calibration> {
    input.lines().map(Calibration::from).collect()
}

pub fn part1(calibrations: &[Calibration]) -> u64 {
    calibrations
        .iter()
        .filter(|c| c.is_valid(false))
        .map(|c| c.test_value)
        .sum()
}

pub fn part2(calibrations: &[Calibration]) -> u64 {
    calibrations
        .iter()
        .filter(|c| c.is_valid(true))
        .map(|c| c.test_value)
        .sum()
}

/// One equation: the test value and its operands.
pub struct Calibration {
    test_value: u64,
    operands: Vec<u64>,
}

impl From<&str> for Calibration {
    fn from(s: &str) -> Self {
        let (left, right) = s.split_once(": ").unwrap();
        let test_value = left.parse().unwrap();
        let operands = right
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();

        Self {
            test_value,
            operands,
        }
    }
}

impl Calibration {
    fn is_valid(&self, use_concat_operator: bool) -> bool {
        let mut iter = self.operands.iter();
        let mut calculated_results = vec![*iter.next().unwrap()];
        for o in iter {
            let results = std::mem::take(&mut calculated_results);
            for r in results {
                if r > self.test_value {
                    continue;
                }
                calculated_results.push(o + r);
                calculated_results.push(o * r);
                if use_concat_operator {
                    calculated_results.push(concat(r, *o));
                }
            }
        }
        calculated_results.contains(&self.test_value)
    }
}

/// `r || o` in decimal, e.g. `concat(12, 345) == 12345`.
fn concat(r: u64, o: u64) -> u64 {
    let mut shift = 10;
    while shift <= o {
        shift *= 10;
    }
    r * shift + o
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
190: 10 19
3267: 81 40 27
83: 17 5
156: 15 6
7290: 6 8 6 15
161011: 16 10 13
192: 17 8 14
21037: 9 7 18 13
292: 11 6 16 20";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 3749);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 11387);
    }
}
