//! # Day 7: Recursive Circus
//!
//! The bottom program is the only name never listed as a child. Part 2 computes subtree
//! weights post-order; the first (deepest) unbalanced node found has the odd child to fix.

use rustc_hash::{FxHashMap, FxHashSet};

struct Tower<'a> {
    weight: FxHashMap<&'a str, u32>,
    children: FxHashMap<&'a str, Vec<&'a str>>,
}

fn read_input(input: &str) -> Tower<'_> {
    let mut weight = FxHashMap::default();
    let mut children = FxHashMap::default();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let (left, right) = match line.split_once("->") {
            Some((l, r)) => (l, Some(r)),
            None => (line, None),
        };
        let mut parts = left.split_whitespace();
        let name = parts.next().unwrap();
        let w = parts.next().unwrap().trim_matches(|c| c == '(' || c == ')');
        weight.insert(name, w.parse().unwrap());
        let kids: Vec<&str> = right
            .map(|r| r.split(',').map(str::trim).collect())
            .unwrap_or_default();
        children.insert(name, kids);
    }
    Tower { weight, children }
}

fn bottom<'a>(tower: &Tower<'a>) -> &'a str {
    let kids: FxHashSet<&str> = tower.children.values().flatten().copied().collect();
    tower
        .weight
        .keys()
        .find(|n| !kids.contains(*n))
        .copied()
        .unwrap()
}

/// Returns the total weight of the subtree; stores the corrected weight in `fix` once found.
fn total(tower: &Tower<'_>, node: &str, fix: &mut Option<u32>) -> u32 {
    let kids = &tower.children[node];
    let totals: Vec<u32> = kids.iter().map(|k| total(tower, k, fix)).collect();
    if fix.is_none() && totals.len() >= 3 {
        let common = if totals[0] == totals[1] || totals[0] == totals[2] {
            totals[0]
        } else {
            totals[1]
        };
        if let Some(i) = totals.iter().position(|&t| t != common) {
            let w = tower.weight[kids[i]] as i64 + common as i64 - totals[i] as i64;
            *fix = Some(w as u32);
            // Pretend the subtree is balanced so parents stay consistent.
            return tower.weight[node] + common * totals.len() as u32;
        }
    }
    tower.weight[node] + totals.iter().sum::<u32>()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> String {
    bottom(&read_input(input)).to_string()
}

pub fn part2(input: &str) -> u32 {
    let tower = read_input(input);
    let mut fix = None;
    total(&tower, bottom(&tower), &mut fix);
    fix.unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "pbga (66)
xhth (57)
ebii (61)
havc (66)
ktlj (57)
fwft (72) -> ktlj, cntj, xhth
qoyq (66)
padx (45) -> pbga, havc, qoyq
tknk (41) -> ugml, padx, fwft
jptl (61)
ugml (68) -> gyxo, ebii, jptl
gyxo (61)
cntj (57)
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE), "tknk");
        assert_eq!(part2(EXAMPLE), 60);
    }
}
