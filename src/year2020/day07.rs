//! # Day 7: Handy Haversacks
//!
//! Bag colours are interned to indices. Part 1 does a BFS over the reversed "contained by"
//! graph; part 2 is a memoised DFS counting nested bags.
use rustc_hash::FxHashMap;

struct Rules {
    gold: usize,
    contains: Vec<Vec<(usize, usize)>>,
}

fn read_input(input: &str) -> Rules {
    let mut ids: FxHashMap<&str, usize> = FxHashMap::default();
    let mut contains: Vec<Vec<(usize, usize)>> = Vec::new();
    let mut intern = |name, contains: &mut Vec<Vec<(usize, usize)>>| {
        let len = ids.len();
        let id = *ids.entry(name).or_insert(len);
        if id == contains.len() {
            contains.push(Vec::new());
        }
        id
    };
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (outer, rest) = line.split_once(" bags contain ").unwrap();
        let outer = intern(outer, &mut contains);
        if rest.starts_with("no other") {
            continue;
        }
        for item in rest.trim_end_matches('.').split(", ") {
            let item = item.trim_end_matches(" bags").trim_end_matches(" bag");
            let (n, name) = item.split_once(' ').unwrap();
            let inner = intern(name, &mut contains);
            contains[outer].push((n.parse().unwrap(), inner));
        }
    }
    let gold = intern("shiny gold", &mut contains);
    Rules { gold, contains }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let rules = read_input(input);
    let n = rules.contains.len();
    let mut parents = vec![Vec::new(); n];
    for (outer, inner) in rules.contains.iter().enumerate() {
        for &(_, i) in inner {
            parents[i].push(outer);
        }
    }
    let mut seen = vec![false; n];
    let mut stack = vec![rules.gold];
    let mut count = 0;
    while let Some(bag) = stack.pop() {
        for &p in &parents[bag] {
            if !seen[p] {
                seen[p] = true;
                count += 1;
                stack.push(p);
            }
        }
    }
    count
}

fn total(bag: usize, rules: &Rules, memo: &mut [Option<u64>]) -> u64 {
    if let Some(v) = memo[bag] {
        return v;
    }
    let v = rules.contains[bag]
        .iter()
        .map(|&(n, i)| n as u64 * (1 + total(i, rules, memo)))
        .sum();
    memo[bag] = Some(v);
    v
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let rules = read_input(input);
    let mut memo = vec![None; rules.contains.len()];
    total(rules.gold, &rules, &mut memo)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "light red bags contain 1 bright white bag, 2 muted yellow bags.
dark orange bags contain 3 bright white bags, 4 muted yellow bags.
bright white bags contain 1 shiny gold bag.
muted yellow bags contain 2 shiny gold bags, 9 faded blue bags.
shiny gold bags contain 1 dark olive bag, 2 vibrant plum bags.
dark olive bags contain 3 faded blue bags, 4 dotted black bags.
vibrant plum bags contain 5 faded blue bags, 6 dotted black bags.
faded blue bags contain no other bags.
dotted black bags contain no other bags.
";

    const EXAMPLE2: &str = "shiny gold bags contain 2 dark red bags.
dark red bags contain 2 dark orange bags.
dark orange bags contain 2 dark yellow bags.
dark yellow bags contain 2 dark green bags.
dark green bags contain 2 dark blue bags.
dark blue bags contain 2 dark violet bags.
dark violet bags contain no other bags.
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "4");
        assert_eq!(part2(EXAMPLE).to_string(), "32");
        assert_eq!(part2(EXAMPLE2).to_string(), "126");
    }
}
