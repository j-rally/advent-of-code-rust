//! # Day 5: Cafeteria
//!
//! Part 1 checks each ingredient against every fresh range. Part 2 sorts the ranges and merges
//! overlapping or adjacent ones before summing their sizes.

/// The fresh ingredient ID ranges and the available ingredient IDs.
pub struct Inventory {
    ranges: Vec<(usize, usize)>,
    ingredient_ids: Vec<usize>,
}

pub fn parse(input: &str) -> Inventory {
    let (ranges, ids) = input.split_once("\n\n").unwrap_or((input, ""));

    let ranges = ranges
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (start, end) = line.split_once('-').unwrap();
            (start.parse().unwrap(), end.parse().unwrap())
        })
        .collect();

    let ingredient_ids = ids
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.parse().unwrap())
        .collect();

    Inventory {
        ranges,
        ingredient_ids,
    }
}

pub fn part1(inventory: &Inventory) -> usize {
    // Count fresh ingredients (those in at least one range)
    inventory
        .ingredient_ids
        .iter()
        .filter(|&&id| {
            inventory
                .ranges
                .iter()
                .any(|&(start, end)| (start..=end).contains(&id))
        })
        .count()
}

pub fn part2(inventory: &Inventory) -> usize {
    let mut ranges = inventory.ranges.clone();
    if ranges.is_empty() {
        return 0;
    }

    // Sort ranges by start position
    ranges.sort_by_key(|r| r.0);

    // Merge overlapping ranges and count total size
    let mut merged: Vec<(usize, usize)> = vec![ranges[0]];

    for &(curr_start, curr_end) in &ranges[1..] {
        let last = merged.last_mut().unwrap();

        // If current range overlaps or is adjacent to last merged range
        if curr_start <= last.1 + 1 {
            // Merge by extending the end
            last.1 = last.1.max(curr_end);
        } else {
            // No overlap, add as new range
            merged.push((curr_start, curr_end));
        }
    }

    // Calculate total size of merged ranges
    merged.iter().map(|(start, end)| end - start + 1).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
3-5
10-14
16-20
12-18

1
5
8
11
17
32";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 3);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 14);
    }
}
