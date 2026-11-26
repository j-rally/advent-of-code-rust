//! # Day 21: RPG Simulator 20XX
//!
//! Enumerate every legal loadout (1 weapon, 0-1 armor, 0-2 rings). A fight is
//! won if the player needs no more turns to kill the boss than vice versa.

use crate::util::parse::*;

/// `(cost or hit points, damage, armor)`.
type Stats = (u32, u32, u32);

const WEAPONS: [Stats; 5] = [(8, 4, 0), (10, 5, 0), (25, 6, 0), (40, 7, 0), (74, 8, 0)];
const ARMOR: [Stats; 6] = [
    (0, 0, 0),
    (13, 0, 1),
    (31, 0, 2),
    (53, 0, 3),
    (75, 0, 4),
    (102, 0, 5),
];
const RINGS: [Stats; 6] = [
    (25, 1, 0),
    (50, 2, 0),
    (100, 3, 0),
    (20, 0, 1),
    (40, 0, 2),
    (80, 0, 3),
];

/// The boss's `(hit points, damage, armor)`.
pub fn parse(input: &str) -> Stats {
    let n: Vec<u32> = input.iter_unsigned().collect();
    (n[0], n[1], n[2])
}

pub fn part1(&boss: &Stats) -> u32 {
    outcomes(boss)
        .filter(|&(_, w)| w)
        .map(|(c, _)| c)
        .min()
        .unwrap()
}

pub fn part2(&boss: &Stats) -> u32 {
    outcomes(boss)
        .filter(|&(_, w)| !w)
        .map(|(c, _)| c)
        .max()
        .unwrap()
}

/// Returns whether a player with `(hp, damage, armor)` beats the boss.
fn wins(player: Stats, boss: Stats) -> bool {
    let turns = |hp: u32, dmg: u32, armor: u32| hp.div_ceil(dmg.saturating_sub(armor).max(1));
    turns(boss.0, player.1, boss.2) <= turns(player.0, boss.1, player.2)
}

/// Every legal `(cost, damage, armor)` combination of equipment.
fn loadouts() -> Vec<Stats> {
    let mut rings = vec![(0, 0, 0)];
    for (i, a) in RINGS.iter().enumerate() {
        rings.push(*a);
        for b in &RINGS[i + 1..] {
            rings.push((a.0 + b.0, a.1 + b.1, a.2 + b.2));
        }
    }
    let mut out = Vec::new();
    for w in WEAPONS {
        for a in ARMOR {
            for r in &rings {
                out.push((w.0 + a.0 + r.0, w.1 + a.1 + r.1, w.2 + a.2 + r.2));
            }
        }
    }
    out
}

/// `(cost, player wins)` for every loadout.
fn outcomes(boss: Stats) -> impl Iterator<Item = (u32, bool)> {
    loadouts()
        .into_iter()
        .map(move |(cost, dmg, armor)| (cost, wins((100, dmg, armor), boss)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert!(wins((8, 5, 5), (12, 7, 2)));
        assert!(!wins((8, 5, 5), (13, 7, 2)));
    }
}
