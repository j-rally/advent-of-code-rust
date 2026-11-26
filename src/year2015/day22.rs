//! # Day 22: Wizard Simulator 20XX
//!
//! Dijkstra over game states ordered by mana spent. Each node is the state at
//! the start of the player's turn; an edge casts one spell and plays out the
//! boss turn. Hard mode drains 1 HP at the start of every player turn.

use crate::util::parse::*;
use rustc_hash::FxHashSet;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct State {
    hp: i32,
    mana: i32,
    boss_hp: i32,
    shield: u8,
    poison: u8,
    recharge: u8,
}

impl State {
    /// Applies active effects and returns the player's armor for this turn.
    fn effects(&mut self) -> i32 {
        let mut armor = 0;
        if self.shield > 0 {
            self.shield -= 1;
            armor = 7;
        }
        if self.poison > 0 {
            self.poison -= 1;
            self.boss_hp -= 3;
        }
        if self.recharge > 0 {
            self.recharge -= 1;
            self.mana += 101;
        }
        armor
    }
}

const COSTS: [i32; 5] = [53, 73, 113, 173, 229];

fn least_mana(hp: i32, mana: i32, boss_hp: i32, boss_dmg: i32, hard: bool) -> i32 {
    let start = State {
        hp,
        mana,
        boss_hp,
        shield: 0,
        poison: 0,
        recharge: 0,
    };
    let mut heap = BinaryHeap::new();
    heap.push(Reverse((0, start)));
    let mut seen = FxHashSet::default();

    while let Some(Reverse((spent, state))) = heap.pop() {
        if state.boss_hp <= 0 {
            return spent;
        }
        if !seen.insert(state) {
            continue;
        }
        // Player turn.
        let mut s = state;
        if hard {
            s.hp -= 1;
            if s.hp <= 0 {
                continue;
            }
        }
        s.effects();
        if s.boss_hp <= 0 {
            return spent;
        }
        for (spell, &cost) in COSTS.iter().enumerate() {
            if cost > s.mana {
                continue;
            }
            let mut n = s;
            n.mana -= cost;
            match spell {
                0 => n.boss_hp -= 4,
                1 => {
                    n.boss_hp -= 2;
                    n.hp += 2;
                }
                2 if n.shield == 0 => n.shield = 6,
                3 if n.poison == 0 => n.poison = 6,
                4 if n.recharge == 0 => n.recharge = 5,
                _ => continue,
            }
            let total = spent + cost;
            if n.boss_hp <= 0 {
                heap.push(Reverse((total, State { boss_hp: 0, ..n })));
                continue;
            }
            // Boss turn.
            let armor = n.effects();
            if n.boss_hp <= 0 {
                heap.push(Reverse((total, State { boss_hp: 0, ..n })));
                continue;
            }
            n.hp -= (boss_dmg - armor).max(1);
            if n.hp > 0 {
                heap.push(Reverse((total, n)));
            }
        }
    }
    unreachable!("the boss cannot be beaten")
}

fn solve(input: &str, hard: bool) -> i32 {
    let n: Vec<i32> = input.iter_signed().collect();
    least_mana(50, 500, n[0], n[1], hard)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i32 {
    solve(input, false)
}

pub fn part2(input: &str) -> i32 {
    solve(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(least_mana(10, 250, 13, 8, false), 226);
        assert_eq!(least_mana(10, 250, 14, 8, false), 641);
    }
}
