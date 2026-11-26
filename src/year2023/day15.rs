//! # Day 15: Lens Library
//!
//! Part 1 sums the HASH of every step. Part 2 follows the steps to fill 256 boxes of labelled
//! lenses, replacing or removing by label, then sums each lens's focusing power.
use std::collections::HashMap;

pub fn parse(input: &str) -> Vec<&str> {
    input.trim().split(',').collect()
}

pub fn part1(steps: &[&str]) -> usize {
    steps.iter().map(|s| holiday_hash(s)).sum()
}

pub fn part2(steps: &[&str]) -> usize {
    let mut map = HashMap::<usize, Vec<Lens>>::new();
    for s in steps {
        if let Some(label) = s.strip_suffix('-') {
            // Remove the lens if we find it
            if let Some(lenses) = map.get_mut(&holiday_hash(label)) {
                lenses.retain(|l| l.label != label);
            }
        } else {
            let (label, focal_length) = s.split_once('=').unwrap();
            let lens = Lens {
                label,
                focal_length: focal_length.parse().unwrap(),
            };
            let lenses = map.entry(holiday_hash(label)).or_default();
            match lenses.iter().position(|l| l.label == label) {
                // Lens already found, replace at pos
                Some(pos) => lenses[pos] = lens,
                // Lens label not already found, add to end
                None => lenses.push(lens),
            }
        }
    }
    get_focusing_power(&map)
}

fn holiday_hash(s: &str) -> usize {
    s.bytes()
        .fold(0, |current, c| (current + c as usize) * 17 % 256)
}

struct Lens<'a> {
    label: &'a str,
    focal_length: usize,
}

fn get_focusing_power(map: &HashMap<usize, Vec<Lens>>) -> usize {
    map.iter()
        .map(|(box_num, lenses)| {
            lenses
                .iter()
                .enumerate()
                .map(|(index, lens)| (box_num + 1) * (index + 1) * lens.focal_length)
                .sum::<usize>()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "rn=1,cm-,qp=3,cm=2,qp-,pc=4,ot=9,ab=5,pc-,pc=6,ot=7";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 1320);
    }

    #[test]
    fn example_hasher() {
        assert_eq!(holiday_hash("HASH"), 52);
    }

    #[test]
    fn example_hasher_pt_2() {
        assert_eq!(holiday_hash("rn"), 0);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 145);
    }
}
