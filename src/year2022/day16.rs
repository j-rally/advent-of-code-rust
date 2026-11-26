//! # Day 16: Proboscidea Volcanium
//!
//! Compress the graph to the valves with non-zero flow (BFS distances), then DFS over
//! open-valve bitmasks recording the best pressure for each set. Part 2 pairs two
//! disjoint sets using a subset-maximum table.

use rustc_hash::FxHashMap;
use std::collections::VecDeque;

struct Graph {
    flow: Vec<u32>,
    dist: Vec<Vec<u32>>,
    start: usize,
}

fn read_input(input: &str) -> Graph {
    let mut names: FxHashMap<&str, usize> = FxHashMap::default();
    let mut rows = Vec::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let words: Vec<&str> = line
            .split([' ', ',', ';', '='])
            .filter(|w| !w.is_empty())
            .collect();
        let rate: u32 = words[5].parse().unwrap();
        names.insert(words[1], rows.len());
        rows.push((rate, words[10..].to_vec()));
    }
    let n = rows.len();
    let adj: Vec<Vec<usize>> = rows
        .iter()
        .map(|(_, t)| t.iter().map(|x| names[x]).collect())
        .collect();
    // Important nodes: positive-flow valves, then AA last.
    let mut important: Vec<usize> = (0..n).filter(|&i| rows[i].0 > 0).collect();
    important.push(names["AA"]);
    let dist = important
        .iter()
        .map(|&s| {
            let mut d = vec![u32::MAX; n];
            d[s] = 0;
            let mut q = VecDeque::from([s]);
            while let Some(u) = q.pop_front() {
                for &v in &adj[u] {
                    if d[v] == u32::MAX {
                        d[v] = d[u] + 1;
                        q.push_back(v);
                    }
                }
            }
            important.iter().map(|&j| d[j]).collect()
        })
        .collect();
    let flow = important.iter().map(|&i| rows[i].0).collect();
    Graph {
        flow,
        dist,
        start: important.len() - 1,
    }
}

fn explore(g: &Graph, pos: usize, time: u32, mask: usize, pressure: u32, best: &mut [u32]) {
    best[mask] = best[mask].max(pressure);
    for next in 0..g.start {
        if mask & (1 << next) != 0 {
            continue;
        }
        let cost = g.dist[pos][next] + 1;
        if cost >= time {
            continue;
        }
        let remaining = time - cost;
        explore(
            g,
            next,
            remaining,
            mask | (1 << next),
            pressure + remaining * g.flow[next],
            best,
        );
    }
}

fn best_by_mask(g: &Graph, time: u32) -> Vec<u32> {
    let mut best = vec![0; 1 << g.start];
    explore(g, g.start, time, 0, 0, &mut best);
    best
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let g = read_input(input);
    *best_by_mask(&g, 30).iter().max().unwrap()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let g = read_input(input);
    let mut best = best_by_mask(&g, 26);
    let k = g.start;
    // best[mask] becomes the max over all subsets of mask.
    for bit in 0..k {
        for mask in 0..best.len() {
            if mask & (1 << bit) != 0 {
                best[mask] = best[mask].max(best[mask ^ (1 << bit)]);
            }
        }
    }
    let full = (1 << k) - 1;
    (0..best.len())
        .map(|m| best[m] + best[full ^ m])
        .max()
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Valve AA has flow rate=0; tunnels lead to valves DD, II, BB
Valve BB has flow rate=13; tunnels lead to valves CC, AA
Valve CC has flow rate=2; tunnels lead to valves DD, BB
Valve DD has flow rate=20; tunnels lead to valves CC, AA, EE
Valve EE has flow rate=3; tunnels lead to valves FF, DD
Valve FF has flow rate=0; tunnels lead to valves EE, GG
Valve GG has flow rate=0; tunnels lead to valves FF, HH
Valve HH has flow rate=22; tunnel leads to valve GG
Valve II has flow rate=0; tunnels lead to valves AA, JJ
Valve JJ has flow rate=21; tunnel leads to valve II
";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE).to_string(), "1651");
        assert_eq!(part2(EXAMPLE).to_string(), "1707");
    }
}
