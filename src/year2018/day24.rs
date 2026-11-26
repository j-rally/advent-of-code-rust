//! # Day 24: Immune System Simulator 20XX
//!
//! Direct simulation of target selection and attack phases. A round in which no unit dies is
//! a stalemate. Part 2 tries increasing boosts until the immune system wins.
use std::cmp::Reverse;

#[derive(Clone)]
struct Group {
    units: u32,
    hp: u32,
    damage: u32,
    kind: u32,
    initiative: u32,
    weak: u32,
    immune: u32,
    infection: bool,
}

impl Group {
    fn power(&self) -> u32 {
        self.units * self.damage
    }

    fn damage_to(&self, other: &Group) -> u32 {
        if other.immune & self.kind != 0 {
            0
        } else if other.weak & self.kind != 0 {
            2 * self.power()
        } else {
            self.power()
        }
    }
}

fn read_input(input: &str) -> Vec<Group> {
    let mut kinds: Vec<String> = Vec::new();
    let mut bit = |name: &str| {
        let name = name.trim().trim_end_matches([',', ';', ')']).to_string();
        let index = kinds.iter().position(|k| *k == name).unwrap_or_else(|| {
            kinds.push(name);
            kinds.len() - 1
        });
        1u32 << index
    };
    let mut groups = Vec::new();
    let mut infection = false;
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if line.starts_with("Immune") {
            infection = false;
            continue;
        }
        if line.starts_with("Infection") {
            infection = true;
            continue;
        }
        let words: Vec<&str> = line.split_whitespace().collect();
        let num = |i: usize| words[i].parse::<u32>().unwrap();
        let does = words.iter().position(|&w| w == "does").unwrap();
        let (mut weak, mut immune) = (0, 0);
        if let (Some(open), Some(close)) = (line.find('('), line.find(')')) {
            for clause in line[open + 1..close].split(';') {
                let clause = clause.trim();
                if let Some(list) = clause.strip_prefix("weak to ") {
                    weak = list.split(',').fold(0, |acc, n| acc | bit(n));
                } else if let Some(list) = clause.strip_prefix("immune to ") {
                    immune = list.split(',').fold(0, |acc, n| acc | bit(n));
                }
            }
        }
        groups.push(Group {
            units: num(0),
            hp: num(4),
            damage: num(does + 1),
            kind: bit(words[does + 2]),
            initiative: num(words.len() - 1),
            weak,
            immune,
            infection,
        });
    }
    groups
}

/// Fights to the end. Returns the winning side (`Some(true)` = infection) and units left,
/// or `None` on a stalemate.
fn fight(mut groups: Vec<Group>, boost: u32) -> Option<(bool, u32)> {
    for g in groups.iter_mut().filter(|g| !g.infection) {
        g.damage += boost;
    }
    loop {
        groups.retain(|g| g.units > 0);
        let infection = groups.iter().filter(|g| g.infection).count();
        if infection == 0 || infection == groups.len() {
            return Some((infection > 0, groups.iter().map(|g| g.units).sum()));
        }

        // Target selection.
        let mut order: Vec<usize> = (0..groups.len()).collect();
        order.sort_unstable_by_key(|&i| Reverse((groups[i].power(), groups[i].initiative)));
        let mut targets = vec![None; groups.len()];
        let mut taken = vec![false; groups.len()];
        for &i in &order {
            let attacker = &groups[i];
            let choice = (0..groups.len())
                .filter(|&j| !taken[j] && groups[j].infection != attacker.infection)
                .map(|j| {
                    (
                        attacker.damage_to(&groups[j]),
                        groups[j].power(),
                        groups[j].initiative,
                        j,
                    )
                })
                .filter(|t| t.0 > 0)
                .max();
            if let Some((_, _, _, j)) = choice {
                taken[j] = true;
                targets[i] = Some(j);
            }
        }

        // Attack.
        order.sort_unstable_by_key(|&i| Reverse(groups[i].initiative));
        let mut killed_any = false;
        for &i in &order {
            if groups[i].units == 0 {
                continue;
            }
            if let Some(j) = targets[i] {
                let killed = (groups[i].damage_to(&groups[j]) / groups[j].hp).min(groups[j].units);
                groups[j].units -= killed;
                killed_any |= killed > 0;
            }
        }
        if !killed_any {
            return None;
        }
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    fight(read_input(input), 0).unwrap().1
}

pub fn part2(input: &str) -> u32 {
    let groups = read_input(input);
    (1..)
        .find_map(|boost| match fight(groups.clone(), boost) {
            Some((false, units)) => Some(units),
            _ => None,
        })
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Immune System:
17 units each with 5390 hit points (weak to radiation, bludgeoning) with an attack that does 4507 fire damage at initiative 2
989 units each with 1274 hit points (immune to fire; weak to bludgeoning, slashing) with an attack that does 25 slashing damage at initiative 3

Infection:
801 units each with 4706 hit points (weak to radiation) with an attack that does 116 bludgeoning damage at initiative 1
4485 units each with 2961 hit points (immune to radiation; weak to fire, cold) with an attack that does 12 slashing damage at initiative 4
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE), 5216);
        assert_eq!(fight(read_input(EXAMPLE), 1570), Some((false, 51)));
        assert_eq!(part2(EXAMPLE), 51);
    }
}
