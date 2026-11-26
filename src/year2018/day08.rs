//! # Day 8: Memory Maneuver
//!
//! Recursive descent over the flat number list, computing the metadata sum and node value
//! in the same traversal.
use crate::util::parse::*;

/// Returns (metadata sum, node value).
fn node(nums: &mut impl Iterator<Item = usize>) -> (usize, usize) {
    let children = nums.next().unwrap();
    let meta = nums.next().unwrap();
    let mut sum = 0;
    let mut values = Vec::with_capacity(children);
    for _ in 0..children {
        let (s, v) = node(nums);
        sum += s;
        values.push(v);
    }
    let entries: Vec<usize> = nums.take(meta).collect();
    sum += entries.iter().sum::<usize>();
    let value = if children == 0 {
        entries.iter().sum()
    } else {
        entries
            .iter()
            .filter_map(|&e| e.checked_sub(1).and_then(|i| values.get(i)))
            .sum()
    };
    (sum, value)
}

/// Walks the tree once, returning the metadata sum and the root node value.
pub fn parse(input: &str) -> (usize, usize) {
    node(&mut input.iter_unsigned())
}

pub fn part1(&(sum, _): &(usize, usize)) -> usize {
    sum
}

pub fn part2(&(_, value): &(usize, usize)) -> usize {
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "2 3 0 3 10 11 12 1 1 0 1 99 2 1 1 2\n";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 138);
        assert_eq!(part2(&parse(EXAMPLE)), 66);
    }
}
