//! # Day 15: Science for Hungry People
//!
//! Recursively enumerate every way to split 100 teaspoons between the
//! ingredients, scoring each recipe (optionally requiring 500 calories).

use crate::util::parse::*;

/// Each ingredient's capacity, durability, flavor, texture and calories.
pub fn parse(input: &str) -> Vec<[i64; 5]> {
    input
        .lines()
        .filter_map(|l| {
            let n: Vec<i64> = l.iter_signed().collect();
            (n.len() == 5).then(|| [n[0], n[1], n[2], n[3], n[4]])
        })
        .collect()
}

pub fn part1(ingredients: &[[i64; 5]]) -> i64 {
    search(ingredients, 100, [0; 5], None)
}

pub fn part2(ingredients: &[[i64; 5]]) -> i64 {
    search(ingredients, 100, [0; 5], Some(500))
}

/// Best score splitting `left` teaspoons between `ingredients`, on top of `totals`.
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

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Butterscotch: capacity -1, durability -2, flavor 6, texture 3, calories 8
Cinnamon: capacity 2, durability 3, flavor -2, texture -1, calories 3
";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 62842880);
        assert_eq!(part2(&parse(EXAMPLE)), 57600000);
    }
}
