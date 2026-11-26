//! # Day 11: Radioisotope Thermoelectric Generators
//!
//! BFS over canonical states: element names are interchangeable, so a state is
//! the elevator floor plus the sorted multiset of (generator, chip) floor pairs.
//! We also never move items down into empty lower floors.

use regex::Regex;
use rustc_hash::FxHashSet;

/// The starting `(generator floor, microchip floor)` of each element.
pub fn parse(input: &str) -> Vec<(u8, u8)> {
    let r#gen = Regex::new(r"(\w+) generator").unwrap();
    let chip = Regex::new(r"(\w+)-compatible microchip").unwrap();
    let mut names: Vec<String> = Vec::new();
    let mut pairs: Vec<(u8, u8)> = Vec::new();
    let mut index = |name: &str, pairs: &mut Vec<(u8, u8)>| {
        names.iter().position(|n| n == name).unwrap_or_else(|| {
            names.push(name.to_string());
            pairs.push((0, 0));
            names.len() - 1
        })
    };
    for (floor, line) in input.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        for c in r#gen.captures_iter(line) {
            let i = index(&c[1], &mut pairs);
            pairs[i].0 = floor as u8;
        }
        for c in chip.captures_iter(line) {
            let i = index(&c[1], &mut pairs);
            pairs[i].1 = floor as u8;
        }
    }
    pairs
}

pub fn part1(pairs: &[(u8, u8)]) -> usize {
    solve(pairs.to_vec())
}

pub fn part2(pairs: &[(u8, u8)]) -> usize {
    let mut pairs = pairs.to_vec();
    pairs.extend([(0, 0), (0, 0)]);
    solve(pairs)
}

fn encode(elev: u8, pairs: &mut [(u8, u8)]) -> u32 {
    pairs.sort_unstable();
    pairs.iter().fold(elev as u32, |acc, &(g, c)| {
        (acc << 4) | ((g as u32) << 2) | c as u32
    })
}

fn valid(pairs: &[(u8, u8)]) -> bool {
    pairs
        .iter()
        .all(|&(g, c)| g == c || !pairs.iter().any(|&(g2, _)| g2 == c))
}

/// Fewest elevator moves to bring everything to the top floor.
fn solve(start: Vec<(u8, u8)>) -> usize {
    let mut pairs = start;
    let mut seen = FxHashSet::default();
    seen.insert(encode(0, &mut pairs));
    let mut frontier = vec![(0u8, pairs)];
    let mut steps = 0;
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for (elev, pairs) in frontier {
            if elev == 3 && pairs.iter().all(|&p| p == (3, 3)) {
                return steps;
            }
            // Items on the current floor: (pair index, 0 = generator / 1 = chip).
            let items: Vec<(usize, usize)> = pairs
                .iter()
                .enumerate()
                .flat_map(|(i, &(g, c))| {
                    let mut v = Vec::new();
                    if g == elev {
                        v.push((i, 0));
                    }
                    if c == elev {
                        v.push((i, 1));
                    }
                    v
                })
                .collect();
            let below_empty = pairs.iter().all(|&(g, c)| g >= elev && c >= elev);
            for dir in [1i8, -1] {
                let to = elev as i8 + dir;
                if !(0..4).contains(&to) || (dir < 0 && below_empty) {
                    continue;
                }
                let to = to as u8;
                for a in 0..items.len() {
                    for b in a..items.len() {
                        let mut p = pairs.clone();
                        for &(i, k) in [items[a], items[b]].iter().take(if a == b { 1 } else { 2 })
                        {
                            if k == 0 {
                                p[i].0 = to;
                            } else {
                                p[i].1 = to;
                            }
                        }
                        if valid(&p) && seen.insert(encode(to, &mut p)) {
                            next.push((to, p));
                        }
                    }
                }
            }
        }
        frontier = next;
        steps += 1;
    }
    unreachable!("the top floor cannot be reached")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let ex = "The first floor contains a hydrogen-compatible microchip and a lithium-compatible microchip.\n\
                  The second floor contains a hydrogen generator.\n\
                  The third floor contains a lithium generator.\n\
                  The fourth floor contains nothing relevant.\n";
        assert_eq!(part1(&parse(ex)), 11);
    }
}
