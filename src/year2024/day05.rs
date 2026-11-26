//! # Day 5: Print Queue
//!
//! An update is in order if no applicable rule is violated. Out-of-order updates are fixed by
//! topologically sorting the rules that apply to their pages.
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

pub fn parse(input: &str) -> Printer {
    Printer::new(input)
}

pub fn part1(printer: &Printer) -> u32 {
    let (ordered_pages, _) = printer.get_ordered_pages();
    ordered_pages.iter().map(|p| p.get_middle_page()).sum()
}

pub fn part2(printer: &Printer) -> u32 {
    let (_, unordered_pages) = printer.get_ordered_pages();
    let mut sum = 0;

    for page_producer in unordered_pages {
        let rules = printer.filter_rules(&page_producer.pages);
        let graph = build_graph(&rules);
        let sorted_pages = topological_sort(&graph);
        sum += sorted_pages[sorted_pages.len() / 2];
    }

    sum
}

fn build_graph(rules: &[&PageOrderingRule]) -> HashMap<u32, Vec<u32>> {
    let mut graph = HashMap::new();
    for rule in rules {
        graph
            .entry(rule.first)
            .or_insert_with(Vec::new)
            .push(rule.second);
    }
    graph
}

/// The page-ordering rules and the updates to print.
pub struct Printer {
    page_ordering_rules: Vec<PageOrderingRule>,
    pages_to_produce: Vec<PageProducer>,
}

impl Printer {
    fn new(input: &str) -> Self {
        let (rules, pages) = input.split_once("\n\n").unwrap();
        let page_ordering_rules = rules.lines().map(PageOrderingRule::from).collect();
        let pages_to_produce = pages.lines().map(PageProducer::from).collect();
        Self {
            page_ordering_rules,
            pages_to_produce,
        }
    }

    fn get_ordered_pages(&self) -> (Vec<&PageProducer>, Vec<&PageProducer>) {
        self.pages_to_produce
            .iter()
            .partition(|&p| p.is_ordered(&self.page_ordering_rules))
    }

    fn filter_rules(&self, pages: &[u32]) -> Vec<&PageOrderingRule> {
        self.page_ordering_rules
            .iter()
            .filter(|rule| pages.contains(&rule.first) && pages.contains(&rule.second))
            .collect()
    }
}

struct PageOrderingRule {
    first: u32,
    second: u32,
}

impl From<&str> for PageOrderingRule {
    fn from(line: &str) -> Self {
        let (first, second) = line.split_once('|').unwrap();
        Self {
            first: first.parse().unwrap(),
            second: second.parse().unwrap(),
        }
    }
}

struct PageProducer {
    pages: Vec<u32>,
}

impl From<&str> for PageProducer {
    fn from(line: &str) -> Self {
        Self {
            pages: line.split(',').map(|p| p.parse().unwrap()).collect(),
        }
    }
}

impl PageProducer {
    fn get_middle_page(&self) -> u32 {
        self.pages[self.pages.len() / 2]
    }

    fn is_ordered(&self, rules: &[PageOrderingRule]) -> bool {
        rules.iter().all(|rule| {
            let first_pos = self.pages.iter().position(|&p| p == rule.first);
            let second_pos = self.pages.iter().position(|&p| p == rule.second);
            match (first_pos, second_pos) {
                (Some(f), Some(s)) => f < s,
                _ => true,
            }
        })
    }
}

/// Depth-first topological sort; panics on a cycle.
fn topological_sort<T: Eq + Hash + Copy>(graph: &HashMap<T, Vec<T>>) -> Vec<T> {
    let mut sorted = Vec::new();
    let mut visited = HashSet::new();
    let mut temp_mark = HashSet::new();

    for &node in graph.keys() {
        if !visited.contains(&node) {
            visit(node, graph, &mut visited, &mut temp_mark, &mut sorted);
        }
    }

    sorted.reverse();
    sorted
}

fn visit<T: Eq + Hash + Copy>(
    node: T,
    graph: &HashMap<T, Vec<T>>,
    visited: &mut HashSet<T>,
    temp_mark: &mut HashSet<T>,
    sorted: &mut Vec<T>,
) {
    assert!(!temp_mark.contains(&node), "Graph has a cycle");

    if !visited.contains(&node) {
        temp_mark.insert(node);
        if let Some(neighbors) = graph.get(&node) {
            for &neighbor in neighbors {
                visit(neighbor, graph, visited, temp_mark, sorted);
            }
        }
        temp_mark.remove(&node);
        visited.insert(node);
        sorted.push(node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
47|53
97|13
97|61
97|47
75|29
61|13
75|53
29|13
97|29
53|29
61|53
97|53
61|29
47|13
75|47
97|75
47|61
75|61
47|29
75|13
53|13

75,47,61,53,29
97,61,53,29,13
75,29,13
75,97,47,61,53
61,13,29
97,13,75,29,47";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 143);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 123);
    }
}
