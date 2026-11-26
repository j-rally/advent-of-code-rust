//! # Day 21: Allergen Assessment
//!
//! Each allergen's candidates are the intersection of the ingredient lists of foods that
//! mention it. Part 1 counts ingredients outside every candidate set; part 2 resolves the
//! one-to-one mapping by repeatedly fixing allergens with a single candidate.
use std::collections::{BTreeMap, BTreeSet};

type Foods<'a> = Vec<(Vec<&'a str>, Vec<&'a str>)>;

/// The foods, and each allergen's candidate ingredients.
pub struct Menu<'a> {
    foods: Foods<'a>,
    candidates: BTreeMap<&'a str, BTreeSet<&'a str>>,
}

pub fn parse(input: &str) -> Menu<'_> {
    let foods: Foods = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let (ingredients, allergens) = line.split_once(" (contains ").unwrap_or((line, ")"));
            (
                ingredients.split_ascii_whitespace().collect(),
                allergens
                    .trim_end_matches(')')
                    .split(", ")
                    .filter(|s| !s.is_empty())
                    .collect(),
            )
        })
        .collect();
    let mut candidates: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (ingredients, allergens) in &foods {
        let set: BTreeSet<&str> = ingredients.iter().copied().collect();
        for &a in allergens {
            candidates
                .entry(a)
                .and_modify(|c| c.retain(|i| set.contains(i)))
                .or_insert_with(|| set.clone());
        }
    }
    Menu { foods, candidates }
}

pub fn part1(menu: &Menu<'_>) -> usize {
    let unsafe_: BTreeSet<&str> = menu.candidates.values().flatten().copied().collect();
    menu.foods
        .iter()
        .flat_map(|(i, _)| i)
        .filter(|i| !unsafe_.contains(*i))
        .count()
}

pub fn part2(menu: &Menu<'_>) -> String {
    let mut candidates = menu.candidates.clone();
    let mut resolved: BTreeMap<&str, &str> = BTreeMap::new();
    while let Some((&allergen, set)) = candidates.iter().find(|(_, s)| s.len() == 1) {
        let ingredient = *set.iter().next().unwrap();
        resolved.insert(allergen, ingredient);
        candidates.remove(allergen);
        for s in candidates.values_mut() {
            s.remove(ingredient);
        }
    }
    resolved.values().copied().collect::<Vec<_>>().join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "mxmxvkd kfcds sqjhc nhms (contains dairy, fish)
trh fvjkl sbzzf mxmxvkd (contains dairy)
sqjhc fvjkl (contains soy)
sqjhc mxmxvkd sbzzf (contains fish)
";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 5);
        assert_eq!(part2(&parse(EXAMPLE)), "mxmxvkd,sqjhc,fvjkl");
    }
}
