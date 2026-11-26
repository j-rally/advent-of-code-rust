//! # Day 14: Space Stoichiometry
//!
//! Processes chemicals in topological order (FUEL first) to compute the ORE needed for a
//! given amount of FUEL. Part 2 binary searches the largest FUEL affordable with 10^12 ORE.
use rustc_hash::FxHashMap;

struct Recipe {
    amount: u64,
    inputs: Vec<(usize, u64)>,
}

struct Factory {
    recipes: Vec<Option<Recipe>>,
    order: Vec<usize>,
    ore: usize,
    fuel: usize,
}

fn read_input(input: &str) -> Factory {
    fn id(name: &str, ids: &mut FxHashMap<String, usize>) -> usize {
        let n = ids.len();
        *ids.entry(name.to_owned()).or_insert(n)
    }
    let mut names: FxHashMap<String, usize> = FxHashMap::default();
    let mut raw = Vec::new();
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let (lhs, rhs) = line.split_once("=>").unwrap();
        let term = |s: &str| {
            let (n, name) = s.trim().split_once(' ').unwrap();
            (n.parse::<u64>().unwrap(), name.trim().to_owned())
        };
        let (amount, out) = term(rhs);
        let inputs: Vec<_> = lhs.split(',').map(term).collect();
        raw.push((out, amount, inputs));
    }
    for (out, _, inputs) in &raw {
        id(out, &mut names);
        for (_, name) in inputs {
            id(name, &mut names);
        }
    }
    let ore = id("ORE", &mut names);
    let fuel = id("FUEL", &mut names);
    let mut recipes: Vec<Option<Recipe>> = (0..names.len()).map(|_| None).collect();
    for (out, amount, inputs) in raw {
        let inputs = inputs
            .into_iter()
            .map(|(n, name)| (names[&name], n))
            .collect();
        recipes[names[&out]] = Some(Recipe { amount, inputs });
    }
    // Topological order via DFS post-order, reversed so that consumers come first.
    let mut order = Vec::new();
    let mut seen = vec![false; names.len()];
    fn visit(i: usize, recipes: &[Option<Recipe>], seen: &mut [bool], order: &mut Vec<usize>) {
        if seen[i] {
            return;
        }
        seen[i] = true;
        if let Some(r) = &recipes[i] {
            for &(j, _) in &r.inputs {
                visit(j, recipes, seen, order);
            }
        }
        order.push(i);
    }
    visit(fuel, &recipes, &mut seen, &mut order);
    order.reverse();
    Factory {
        recipes,
        order,
        ore,
        fuel,
    }
}

fn ore_for(f: &Factory, fuel: u64) -> u64 {
    let mut need = vec![0u64; f.recipes.len()];
    need[f.fuel] = fuel;
    for &i in &f.order {
        if let Some(r) = &f.recipes[i] {
            let batches = need[i].div_ceil(r.amount);
            for &(j, n) in &r.inputs {
                need[j] += batches * n;
            }
        }
    }
    need[f.ore]
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u64 {
    ore_for(&read_input(input), 1)
}

pub fn part2(input: &str) -> u64 {
    let f = read_input(input);
    let budget = 1_000_000_000_000u64;
    let (mut lo, mut hi) = (1u64, 2 * budget / ore_for(&f, 1) + 1);
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if ore_for(&f, mid) <= budget {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: &str = "10 ORE => 10 A
1 ORE => 1 B
7 A, 1 B => 1 C
7 A, 1 C => 1 D
7 A, 1 D => 1 E
7 A, 1 E => 1 FUEL";

    const BIG: &str = "157 ORE => 5 NZVS
165 ORE => 6 DCFZ
44 XJWVT, 5 KHKGT, 1 QDVJ, 29 NZVS, 9 GPVTF, 48 HKGWZ => 1 FUEL
12 HKGWZ, 1 GPVTF, 8 PSHF => 9 QDVJ
179 ORE => 7 PSHF
177 ORE => 5 HKGWZ
7 DCFZ, 7 PSHF => 2 XJWVT
165 ORE => 2 GPVTF
3 DCFZ, 7 NZVS, 5 HKGWZ, 10 PSHF => 8 KHKGT";

    #[test]
    fn examples() {
        assert_eq!(part1(SMALL), 31);
        assert_eq!(part1(BIG), 13312);
        assert_eq!(part2(BIG), 82892753);
    }
}
