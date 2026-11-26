//! # Day 11: Reactor
//!
//! Memoised depth-first path counting over the device graph (a DAG). Part 2 adds two flags to
//! the memo key recording whether `dac` and `fft` have been visited.
use std::collections::HashMap;

/// One device and the indices of the devices its outputs lead to.
#[derive(Debug, Clone)]
pub struct Node {
    name: String,
    outputs: Vec<usize>,
}

pub fn parse(input: &str) -> Vec<Node> {
    let mut name_to_index: HashMap<String, usize> = HashMap::new();
    let mut connections: Vec<(String, Vec<String>)> = Vec::new();

    // First pass: collect all node names and their connections
    for line in input.lines() {
        let Some((source, targets)) = line.split_once(": ") else {
            continue;
        };
        let targets = targets.split_whitespace().map(str::to_string).collect();
        connections.push((source.to_string(), targets));
    }

    // Build name_to_index map
    let mut node_names: Vec<String> = Vec::new();
    for (source, targets) in &connections {
        for name in std::iter::once(source).chain(targets) {
            name_to_index.entry(name.clone()).or_insert_with(|| {
                node_names.push(name.clone());
                node_names.len() - 1
            });
        }
    }

    // Create nodes with empty outputs
    let mut nodes: Vec<Node> = node_names
        .into_iter()
        .map(|name| Node {
            name,
            outputs: Vec::new(),
        })
        .collect();

    // Fill in the connections
    for (source, targets) in connections {
        let source_idx = name_to_index[&source];
        for target in targets {
            nodes[source_idx].outputs.push(name_to_index[&target]);
        }
    }

    nodes
}

pub fn part1(nodes: &[Node]) -> usize {
    let you_idx = find(nodes, "you");
    let out_idx = find(nodes, "out");

    let mut memo = HashMap::new();
    count_paths(nodes, you_idx, out_idx, &mut memo)
}

pub fn part2(nodes: &[Node]) -> usize {
    let svr_idx = find(nodes, "svr");
    let out_idx = find(nodes, "out");
    let required = (find(nodes, "dac"), find(nodes, "fft"));

    let mut memo = HashMap::new();
    count_paths_with_required(nodes, svr_idx, out_idx, required, (false, false), &mut memo)
}

fn find(nodes: &[Node], name: &str) -> usize {
    nodes.iter().position(|n| n.name == name).unwrap()
}

fn count_paths(
    nodes: &[Node],
    current: usize,
    target: usize,
    memo: &mut HashMap<usize, usize>,
) -> usize {
    // If we've already computed paths from this node, return cached result
    if let Some(&count) = memo.get(&current) {
        return count;
    }

    // Base case: we've reached the target
    if current == target {
        return 1;
    }

    // Recursive case: sum paths from all outputs
    let mut total_paths = 0;
    for &output in &nodes[current].outputs {
        total_paths += count_paths(nodes, output, target, memo);
    }

    // Cache the result
    memo.insert(current, total_paths);
    total_paths
}

/// Counts paths from `current` to `target` that pass through both `required` nodes; `visited`
/// says which of them the path so far has already passed through.
fn count_paths_with_required(
    nodes: &[Node],
    current: usize,
    target: usize,
    required: (usize, usize),
    visited: (bool, bool),
    memo: &mut HashMap<(usize, bool, bool), usize>,
) -> usize {
    // Check memoization
    let state = (current, visited.0, visited.1);
    if let Some(&count) = memo.get(&state) {
        return count;
    }

    // Update visited status for required nodes
    let visited = (
        visited.0 || current == required.0,
        visited.1 || current == required.1,
    );

    // Base case: we've reached the target
    if current == target {
        // Only count if we've visited both required nodes
        return usize::from(visited.0 && visited.1);
    }

    // Recursive case: sum paths from all outputs
    let mut total_paths = 0;
    for &output in &nodes[current].outputs {
        total_paths += count_paths_with_required(nodes, output, target, required, visited, memo);
    }

    // Cache the result
    memo.insert(state, total_paths);
    total_paths
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out";

    const EXAMPLE2: &str = "\
svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 5);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE2)), 2);
    }
}
