//! # Day 12: Passage Pathing
//!
//! Caves become indices with an adjacency list. Depth-first search counts paths, tracking visited
//! small caves as a bitmask and memoising on (cave, visited, revisit-still-available).

use rustc_hash::FxHashMap;

struct Graph {
    adj: Vec<Vec<usize>>,
    small: Vec<bool>,
    start: usize,
    end: usize,
}

fn read_input(input: &str) -> Graph {
    let mut ids: FxHashMap<&str, usize> = FxHashMap::default();
    let mut adj: Vec<Vec<usize>> = Vec::new();
    let mut small = Vec::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (a, b) = line.split_once('-').unwrap();
        let mut get = |name| {
            *ids.entry(name).or_insert_with(|| {
                adj.push(Vec::new());
                small.push(name.chars().all(|c: char| c.is_ascii_lowercase()));
                adj.len() - 1
            })
        };
        let (a, b) = (get(a), get(b));
        adj[a].push(b);
        adj[b].push(a);
    }
    Graph {
        adj,
        small,
        start: ids["start"],
        end: ids["end"],
    }
}

fn paths(
    g: &Graph,
    cave: usize,
    visited: u64,
    twice: bool,
    memo: &mut FxHashMap<(usize, u64, bool), u64>,
) -> u64 {
    if cave == g.end {
        return 1;
    }
    if let Some(&v) = memo.get(&(cave, visited, twice)) {
        return v;
    }
    let mut total = 0;
    for &next in &g.adj[cave] {
        if next == g.start {
            continue;
        }
        if g.small[next] {
            if visited & (1 << next) == 0 {
                total += paths(g, next, visited | 1 << next, twice, memo);
            } else if twice {
                total += paths(g, next, visited, false, memo);
            }
        } else {
            total += paths(g, next, visited, twice, memo);
        }
    }
    memo.insert((cave, visited, twice), total);
    total
}

fn count(input: &str, twice: bool) -> u64 {
    let g = read_input(input);
    paths(&g, g.start, 1 << g.start, twice, &mut FxHashMap::default())
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    count(input, false)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    count(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: &str = "start-A\nstart-b\nA-c\nA-b\nb-d\nA-end\nb-end\n";
    const MEDIUM: &str =
        "dc-end\nHN-start\nstart-kj\ndc-start\ndc-HN\nLN-dc\nHN-end\nkj-sa\nkj-HN\nkj-dc\n";

    #[test]
    fn examples() {
        assert_eq!(part1(SMALL).to_string(), "10");
        assert_eq!(part2(SMALL).to_string(), "36");
        assert_eq!(part1(MEDIUM).to_string(), "19");
        assert_eq!(part2(MEDIUM).to_string(), "103");
    }
}
