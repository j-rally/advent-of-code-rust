//! # Day 19: Medicine for Rudolph
//!
//! Part 1 applies every replacement at every position and counts distinct
//! results. Part 2 uses the grammar's structure: every rule adds one element,
//! except `Rn`/`Ar` (free) and `Y` (adds a free element too), giving
//! `elements - Rn - Ar - 2*Y - 1` steps.

use rustc_hash::FxHashSet;

fn read_input(input: &str) -> (Vec<(&str, &str)>, &str) {
    let mut rules = Vec::new();
    let mut molecule = "";
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        match line.split_once(" => ") {
            Some(rule) => rules.push(rule),
            None => molecule = line,
        }
    }
    (rules, molecule)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let (rules, molecule) = read_input(input);
    let mut seen = FxHashSet::default();
    for (from, to) in rules {
        for (i, _) in molecule.match_indices(from) {
            seen.insert(format!(
                "{}{}{}",
                &molecule[..i],
                to,
                &molecule[i + from.len()..]
            ));
        }
    }
    seen.len()
}

pub fn part2(input: &str) -> usize {
    let (_, molecule) = read_input(input);
    let elements = molecule.bytes().filter(u8::is_ascii_uppercase).count();
    let rn = molecule.matches("Rn").count();
    let ar = molecule.matches("Ar").count();
    let y = molecule.matches('Y').count();
    elements - rn - ar - 2 * y - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let rules = "H => HO\nH => OH\nO => HH\n\n";
        assert_eq!(part1(&format!("{rules}HOH")), 4);
        assert_eq!(part1(&format!("{rules}HOHOHO")), 7);
    }
}
