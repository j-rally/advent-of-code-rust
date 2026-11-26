//! # Day 23: LAN Party
//!
//! Part 1 finds triangles by walking every path of three edges that returns to its start. Part 2
//! finds the largest clique with the Bron–Kerbosch algorithm.
use std::collections::{HashMap, HashSet, VecDeque};

pub fn parse(input: &str) -> Graph {
    let mut graph = Graph {
        nodes: HashMap::new(),
    };
    for line in input.lines() {
        if let Some((left, right)) = line.split_once('-') {
            graph.add_node(left.to_string(), right.to_string());
            graph.add_node(right.to_string(), left.to_string());
        }
    }
    graph
}

pub fn part1(graph: &Graph) -> usize {
    let mut cycles = HashSet::new();

    for node in graph.nodes.values() {
        let mut queue = VecDeque::new();
        queue.push_back((node.id.clone(), vec![node.id.clone()]));

        while let Some((current, path)) = queue.pop_front() {
            if path.len() == 4 {
                if path[0] == current {
                    let mut cycle = path.clone();
                    cycle.sort();
                    // get distinct ids
                    cycle.dedup();
                    cycles.insert(cycle);
                }
                continue;
            }

            if let Some(next_node) = graph.nodes.get(&current) {
                for edge in &next_node.edges {
                    let mut new_path = path.clone();
                    new_path.push(edge.clone());
                    queue.push_back((edge.clone(), new_path));
                }
            }
        }
    }

    cycles
        .iter()
        .filter(|x| x.iter().any(|s| s.starts_with('t')))
        .count()
}

pub fn part2(graph: &Graph) -> String {
    let mut maximal_clique = Vec::new();
    let mut current_clique = HashSet::new();
    let mut potential_clique: HashSet<String> = graph.nodes.keys().cloned().collect();
    let mut excluded_nodes = HashSet::new();

    bron_kerbosch(
        graph,
        &mut current_clique,
        &mut potential_clique,
        &mut excluded_nodes,
        &mut maximal_clique,
    );

    maximal_clique.sort();
    maximal_clique.join(",")
}

fn bron_kerbosch(
    graph: &Graph,
    current_clique: &mut HashSet<String>,
    potential_clique: &mut HashSet<String>,
    excluded_nodes: &mut HashSet<String>,
    maximal_clique: &mut Vec<String>,
) {
    if potential_clique.is_empty() && excluded_nodes.is_empty() {
        if current_clique.len() > maximal_clique.len() {
            *maximal_clique = current_clique.iter().cloned().collect();
        }
        return;
    }

    let potential_clique_clone = potential_clique.clone();
    for node in potential_clique_clone {
        let mut new_clique = current_clique.clone();
        new_clique.insert(node.clone());

        let neighbors = &graph.nodes[&node].edges;
        let mut new_potential_clique: HashSet<String> =
            potential_clique.intersection(neighbors).cloned().collect();
        let mut new_excluded_nodes: HashSet<String> =
            excluded_nodes.intersection(neighbors).cloned().collect();

        bron_kerbosch(
            graph,
            &mut new_clique,
            &mut new_potential_clique,
            &mut new_excluded_nodes,
            maximal_clique,
        );

        potential_clique.remove(&node);
        excluded_nodes.insert(node);
    }
}

/// The network: each computer and the computers it is connected to.
pub struct Graph {
    nodes: HashMap<String, Node>,
}

impl Graph {
    fn add_node(&mut self, id: String, edge: String) {
        self.nodes
            .entry(id.clone())
            .or_insert_with(|| Node {
                edges: HashSet::new(),
                id,
            })
            .edges
            .insert(edge);
    }
}

struct Node {
    edges: HashSet<String>,
    id: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
kh-tc
qp-kh
de-cg
ka-co
yn-aq
qp-ub
cg-tb
vc-aq
tb-ka
wh-tc
yn-cg
kh-ub
ta-co
de-co
tc-td
tb-wq
wh-td
ta-ka
td-qp
aq-cg
wq-ub
ub-vc
de-ta
wq-aq
wq-vc
wh-yn
ka-de
kh-ta
co-tc
wh-qp
tb-vc
td-yn";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 7);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), "co,de,ka,ta");
    }
}
