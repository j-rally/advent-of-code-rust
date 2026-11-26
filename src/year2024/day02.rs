//! # Day 2: Red-Nosed Reports
//!
//! A report is safe if it is strictly monotonic with steps of 1 to 3. Part 2 brute-forces the
//! "problem dampener" by retrying with each level removed in turn.

/// One report (a list of levels) per line.
pub fn parse(input: &str) -> Vec<Vec<i32>> {
    input
        .lines()
        .map(|l| l.split(' ').map(|i| i.parse().unwrap()).collect())
        .collect()
}

pub fn part1(reports: &[Vec<i32>]) -> usize {
    reports.iter().filter(|levels| is_safe(levels)).count()
}

pub fn part2(reports: &[Vec<i32>]) -> usize {
    reports
        .iter()
        .filter(|levels| problem_retrier(levels))
        .count()
}

fn is_safe(levels: &[i32]) -> bool {
    let mut prev: Option<i32> = None;
    let mut is_asc = None;
    for &curr in levels {
        if let Some(prev) = prev {
            let is_curr_asc = curr - prev > 0;
            if is_asc.is_some_and(|asc| asc != is_curr_asc) {
                return false;
            }

            let diff = curr.abs_diff(prev);
            if !(1..=3).contains(&diff) {
                return false;
            }

            is_asc = Some(is_curr_asc);
        }

        prev = Some(curr);
    }
    true
}

fn problem_retrier(levels: &[i32]) -> bool {
    if is_safe(levels) {
        return true;
    }
    // iterate is_safe attempts with each position removed
    (0..levels.len()).any(|i| {
        let mut new_levels = levels.to_vec();
        new_levels.remove(i);
        is_safe(&new_levels)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7 6 4 2 1
1 2 7 8 9
9 7 6 2 1
1 3 2 4 5
8 6 4 4 1
1 3 6 7 9";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 2);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 4);
    }
}
