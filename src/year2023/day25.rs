//! # Day 25: Snowverload
//!
//! The graph splits into two halves joined by exactly three wires. Fix a source node and try
//! sinks until a unit-capacity max flow between them equals 3: the sink is then on the other
//! side, and the nodes still reachable from the source in the residual graph form one half.
use std::collections::{HashMap, VecDeque};

fn read_input(input: &str) -> Vec<Vec<usize>> {
    let mut ids: HashMap<&str, usize> = HashMap::new();
    let mut adj: Vec<Vec<usize>> = Vec::new();
    let mut id = |name, adj: &mut Vec<Vec<usize>>| {
        *ids.entry(name).or_insert_with(|| {
            adj.push(Vec::new());
            adj.len() - 1
        })
    };

    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let (from, rest) = line.split_once(':').unwrap();
        let a = id(from.trim(), &mut adj);
        for to in rest.split_whitespace() {
            let b = id(to, &mut adj);
            adj[a].push(b);
            adj[b].push(a);
        }
    }
    adj
}

/// Returns the size of the source side if the min cut between `s` and `t` is exactly 3.
fn cut_side(adj: &[Vec<usize>], s: usize, t: usize) -> Option<usize> {
    let mut flow: HashMap<(usize, usize), i32> = HashMap::new();
    let residual = |flow: &HashMap<(usize, usize), i32>, u: usize, v: usize| {
        1 - flow.get(&(u, v)).copied().unwrap_or(0)
    };

    for paths in 0.. {
        let mut prev = vec![usize::MAX; adj.len()];
        prev[s] = s;
        let mut queue = VecDeque::from([s]);
        while let Some(u) = queue.pop_front() {
            for &v in &adj[u] {
                if prev[v] == usize::MAX && residual(&flow, u, v) > 0 {
                    prev[v] = u;
                    queue.push_back(v);
                }
            }
        }

        if prev[t] == usize::MAX {
            let reached = prev.iter().filter(|&&p| p != usize::MAX).count();
            return (paths == 3).then_some(reached);
        }
        if paths == 3 {
            return None;
        }

        let mut v = t;
        while v != s {
            let u = prev[v];
            *flow.entry((u, v)).or_insert(0) += 1;
            *flow.entry((v, u)).or_insert(0) -= 1;
            v = u;
        }
    }
    unreachable!()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let adj = read_input(input);
    let n = adj.len();
    (1..n)
        .find_map(|t| cut_side(&adj, 0, t))
        .map(|side| side * (n - side))
        .unwrap()
}

pub fn part2(_input: &str) -> &'static str {
    "Merry Christmas!"
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "jqt: rhn xhk nvd
rsh: frs pzl lsr
xhk: hfx
cmg: qnr nvd lhk bvb
rhn: xhk bvb hfx
bvb: xhk hfx
pzl: lsr hfx nvd
qnr: nvd
ntq: jqt hfx bvb xhk
nvd: lhk
lsr: lhk
rzs: qnr cmg lsr rsh
frs: qnr lhk lsr
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 54);
    }
}
