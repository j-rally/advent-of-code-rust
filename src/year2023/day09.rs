//! # Day 9: Mirage Maintenance
//!
//! Repeatedly take differences until a row is all zeros. Part 1 sums the last value of every row;
//! part 2 works back through the first values, alternately subtracting.

pub fn parse(input: &str) -> Vec<Vec<i32>> {
    input
        .lines()
        .map(|l| l.split_whitespace().map(|x| x.parse().unwrap()).collect())
        .collect()
}

pub fn part1(histories: &[Vec<i32>]) -> i32 {
    histories
        .iter()
        .map(|h| {
            differences(h)
                .iter()
                .map(|row| row.last().unwrap())
                .sum::<i32>()
        })
        .sum()
}

pub fn part2(histories: &[Vec<i32>]) -> i32 {
    histories
        .iter()
        .map(|h| {
            differences(h)
                .iter()
                .rev()
                .fold(0, |prev, row| row.first().unwrap() - prev)
        })
        .sum()
}

/// The history followed by each row of differences, ending with the first all-zero row.
fn differences(history: &[i32]) -> Vec<Vec<i32>> {
    let mut rows = vec![history.to_vec()];
    while rows.last().unwrap().iter().any(|&x| x != 0) {
        let next = rows
            .last()
            .unwrap()
            .windows(2)
            .map(|w| w[1] - w[0])
            .collect();
        rows.push(next);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "0 3 6 9 12 15
1 3 6 10 15 21
10 13 16 21 30 45";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 114);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 2);
    }
}
