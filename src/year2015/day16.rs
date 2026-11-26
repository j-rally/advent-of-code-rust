//! # Day 16: Aunt Sue
//!
//! Find the only Sue whose known compounds are all consistent with the MFCSAM
//! reading. Part 2 turns some equalities into greater/fewer-than comparisons.

const READING: [(&str, u32); 10] = [
    ("children", 3),
    ("cats", 7),
    ("samoyeds", 2),
    ("pomeranians", 3),
    ("akitas", 0),
    ("vizslas", 0),
    ("goldfish", 5),
    ("trees", 3),
    ("cars", 2),
    ("perfumes", 1),
];

/// What we remember about one aunt: her number and some `(compound, count)` pairs.
pub struct Sue<'a> {
    number: u32,
    compounds: Vec<(&'a str, u32)>,
}

pub fn parse(input: &str) -> Vec<Sue<'_>> {
    input
        .lines()
        .filter_map(|line| line.split_once(": "))
        .map(|(sue, rest)| Sue {
            number: sue.trim_start_matches("Sue ").parse().unwrap(),
            compounds: rest
                .split(", ")
                .map(|item| {
                    let (name, value) = item.split_once(": ").unwrap();
                    (name, value.trim().parse().unwrap())
                })
                .collect(),
        })
        .collect()
}

pub fn part1(sues: &[Sue<'_>]) -> u32 {
    find(sues, |_, v, e| v == e)
}

pub fn part2(sues: &[Sue<'_>]) -> u32 {
    find(sues, |name, v, e| match name {
        "cats" | "trees" => v > e,
        "pomeranians" | "goldfish" => v < e,
        _ => v == e,
    })
}

/// Number of the first Sue whose every compound `matches(name, value, reading)`.
fn find(sues: &[Sue<'_>], matches: fn(&str, u32, u32) -> bool) -> u32 {
    sues.iter()
        .find(|sue| {
            sue.compounds.iter().all(|&(name, value)| {
                let expected = READING.iter().find(|(n, _)| *n == name).unwrap().1;
                matches(name, value, expected)
            })
        })
        .expect("no matching Sue")
        .number
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let input =
            "Sue 1: cats: 7, trees: 1\nSue 2: children: 3, cats: 7\nSue 3: cats: 8, goldfish: 4";
        assert_eq!(part1(&parse(input)), 2);
        assert_eq!(part2(&parse(input)), 3);
    }
}
