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

fn find(input: &str, matches: fn(&str, u32, u32) -> bool) -> u32 {
    for line in input.lines() {
        let Some((sue, rest)) = line.split_once(": ") else {
            continue;
        };
        let ok = rest.split(", ").all(|item| {
            let (name, value) = item.split_once(": ").unwrap();
            let value: u32 = value.trim().parse().unwrap();
            let expected = READING.iter().find(|(n, _)| *n == name).unwrap().1;
            matches(name, value, expected)
        });
        if ok {
            return sue.trim_start_matches("Sue ").parse().unwrap();
        }
    }
    unreachable!("no matching Sue")
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    find(input, |_, v, e| v == e)
}

pub fn part2(input: &str) -> u32 {
    find(input, |name, v, e| match name {
        "cats" | "trees" => v > e,
        "pomeranians" | "goldfish" => v < e,
        _ => v == e,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let input =
            "Sue 1: cats: 7, trees: 1\nSue 2: children: 3, cats: 7\nSue 3: cats: 8, goldfish: 4";
        assert_eq!(part1(input), 2);
        assert_eq!(part2(input), 3);
    }
}
