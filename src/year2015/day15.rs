//! # Day 15: Science for Hungry People
//!
//! Recursively enumerate every way to split 100 teaspoons between the
//! ingredients, scoring each recipe (optionally requiring 500 calories).

use crate::util::parse::*;

fn read_input(input: &str) -> Vec<[i64; 5]> {
    input
        .lines()
        .filter_map(|l| {
            let n: Vec<i64> = l.iter_signed().collect();
            (n.len() == 5).then(|| [n[0], n[1], n[2], n[3], n[4]])
        })
        .collect()
}

fn search(ingredients: &[[i64; 5]], left: i64, totals: [i64; 5], calories: Option<i64>) -> i64 {
    match ingredients {
        [] => 0,
        [last] => {
            let mut t = totals;
            for (t, x) in t.iter_mut().zip(last) {
                *t += left * x;
            }
            if calories.is_some_and(|c| t[4] != c) {
                0
            } else {
                t[..4].iter().map(|&v| v.max(0)).product()
            }
        }
        [first, rest @ ..] => (0..=left)
            .map(|amount| {
                let mut t = totals;
                for (t, x) in t.iter_mut().zip(first) {
                    *t += amount * x;
                }
                search(rest, left - amount, t, calories)
            })
            .max()
            .unwrap(),
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i64 {
    search(&read_input(input), 100, [0; 5], None)
}

pub fn part2(input: &str) -> i64 {
    search(&read_input(input), 100, [0; 5], Some(500))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Butterscotch: capacity -1, durability -2, flavor 6, texture 3, calories 8
Cinnamon: capacity 2, durability 3, flavor -2, texture -1, calories 3
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE), 62842880);
        assert_eq!(part2(EXAMPLE), 57600000);
    }
}
