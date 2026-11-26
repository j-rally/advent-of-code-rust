//! # Day 16: Ticket Translation
//!
//! Part 1 sums values that fit no rule. Part 2 keeps valid tickets, builds a bitmask of
//! candidate rules per column, then repeatedly fixes columns with a single candidate.
struct Notes {
    rules: Vec<(String, [(u32, u32); 2])>,
    mine: Vec<u32>,
    nearby: Vec<Vec<u32>>,
}

fn read_input(input: &str) -> Notes {
    let input = input.replace("\r\n", "\n");
    let mut sections = input.trim().split("\n\n");
    let rules = sections
        .next()
        .unwrap()
        .lines()
        .map(|line| {
            let (name, ranges) = line.split_once(": ").unwrap();
            let mut it = ranges.split(" or ").map(|r| {
                let (a, b) = r.split_once('-').unwrap();
                (a.trim().parse().unwrap(), b.trim().parse().unwrap())
            });
            (name.to_string(), [it.next().unwrap(), it.next().unwrap()])
        })
        .collect();
    let ticket = |line: &str| line.trim().split(',').map(|n| n.parse().unwrap()).collect();
    let mine = ticket(sections.next().unwrap().lines().nth(1).unwrap());
    let nearby = sections
        .next()
        .unwrap()
        .lines()
        .skip(1)
        .map(ticket)
        .collect();
    Notes {
        rules,
        mine,
        nearby,
    }
}

fn matches(ranges: &[(u32, u32); 2], v: u32) -> bool {
    ranges.iter().any(|&(lo, hi)| (lo..=hi).contains(&v))
}

fn valid_any(notes: &Notes, v: u32) -> bool {
    notes.rules.iter().any(|(_, r)| matches(r, v))
}

/// For each ticket column, the index of the rule it corresponds to.
fn resolve(notes: &Notes) -> Vec<usize> {
    let n = notes.rules.len();
    let valid: Vec<&Vec<u32>> = notes
        .nearby
        .iter()
        .filter(|t| t.iter().all(|&v| valid_any(notes, v)))
        .collect();
    let mut candidates: Vec<u32> = (0..notes.mine.len())
        .map(|col| {
            (0..n)
                .filter(|&r| valid.iter().all(|t| matches(&notes.rules[r].1, t[col])))
                .fold(0, |m, r| m | 1 << r)
        })
        .collect();
    let mut result = vec![usize::MAX; candidates.len()];
    let mut assigned = 0;
    while assigned < candidates.len() {
        let col = candidates.iter().position(|c| c.count_ones() == 1).unwrap();
        let rule = candidates[col].trailing_zeros();
        result[col] = rule as usize;
        assigned += 1;
        for c in &mut candidates {
            *c &= !(1 << rule);
        }
    }
    result
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let notes = read_input(input);
    notes
        .nearby
        .iter()
        .flatten()
        .filter(|&&v| !valid_any(&notes, v))
        .sum::<u32>()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let notes = read_input(input);
    resolve(&notes)
        .iter()
        .zip(&notes.mine)
        .filter(|&(&r, _)| notes.rules[r].0.starts_with("departure"))
        .map(|(_, &v)| v as u64)
        .product::<u64>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "class: 1-3 or 5-7
row: 6-11 or 33-44
seat: 13-40 or 45-50

your ticket:
7,1,14

nearby tickets:
7,3,47
40,4,50
55,2,20
38,6,12
";

    const EXAMPLE2: &str = "class: 0-1 or 4-19
row: 0-5 or 8-19
seat: 0-13 or 16-19

your ticket:
11,12,13

nearby tickets:
3,9,18
15,1,5
5,14,9
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE1).to_string(), "71");
        let notes = read_input(EXAMPLE2);
        let names: Vec<&str> = resolve(&notes)
            .iter()
            .map(|&r| notes.rules[r].0.as_str())
            .collect();
        assert_eq!(names, ["row", "class", "seat"]);
    }
}
