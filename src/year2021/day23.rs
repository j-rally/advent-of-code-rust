//! # Day 23: Amphipod
//!
//! Dijkstra over burrow states packed into a byte array (11 hallway cells + 4 rooms of up to 4
//! slots). Amphipods only move room -> hallway or hallway -> own room (once it holds no
//! strangers); room-to-room moves are equivalent to two such moves via an intermediate cell.

use rustc_hash::FxHashMap;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

type State = [u8; 27];

const ENERGY: [u32; 5] = [0, 1, 10, 100, 1000];
const DOORS: [usize; 4] = [2, 4, 6, 8];
const STOPS: [usize; 7] = [0, 1, 3, 5, 7, 9, 10];

fn slot(room: usize, k: usize) -> usize {
    11 + room * 4 + k
}

/// The amphipods in each room row, top to bottom, as `1..=4` for `A..=D`.
pub fn parse(input: &str) -> Vec<Vec<u8>> {
    input
        .lines()
        .filter_map(|l| {
            let letters: Vec<u8> = l
                .bytes()
                .filter(|b| (b'A'..=b'D').contains(b))
                .map(|b| b - b'A' + 1)
                .collect();
            (letters.len() == 4).then_some(letters)
        })
        .collect()
}

fn start_state(rows: &[Vec<u8>], unfold: bool) -> (State, usize) {
    let mut rows = rows.to_vec();
    if unfold {
        rows.insert(1, vec![4, 3, 2, 1]);
        rows.insert(2, vec![4, 2, 1, 3]);
    }
    let mut state = [0; 27];
    for (k, row) in rows.iter().enumerate() {
        for (r, &a) in row.iter().enumerate() {
            state[slot(r, k)] = a;
        }
    }
    (state, rows.len())
}

fn hall_clear(s: &State, from: usize, to: usize) -> bool {
    let (lo, hi) = if from < to { (from, to) } else { (to, from) };
    (lo..=hi).all(|h| s[h] == 0)
}

fn organise(rows: &[Vec<u8>], unfold: bool) -> u32 {
    let (start, depth) = start_state(rows, unfold);
    let mut goal = [0; 27];
    for r in 0..4 {
        for k in 0..depth {
            goal[slot(r, k)] = r as u8 + 1;
        }
    }

    let mut dist: FxHashMap<State, u32> = FxHashMap::default();
    let mut heap = BinaryHeap::new();
    dist.insert(start, 0);
    heap.push(Reverse((0, start)));

    while let Some(Reverse((cost, s))) = heap.pop() {
        if s == goal {
            return cost;
        }
        if dist.get(&s).is_some_and(|&d| d < cost) {
            continue;
        }
        let mut push = |next: State, c: u32| {
            let e = dist.entry(next).or_insert(u32::MAX);
            if c < *e {
                *e = c;
                heap.push(Reverse((c, next)));
            }
        };

        // Hallway -> own room.
        for h in STOPS {
            let a = s[h];
            if a == 0 {
                continue;
            }
            let r = a as usize - 1;
            let door = DOORS[r];
            if (0..depth).any(|k| s[slot(r, k)] != 0 && s[slot(r, k)] != a) {
                continue;
            }
            let path_clear = if h < door {
                hall_clear(&s, h + 1, door)
            } else {
                hall_clear(&s, door, h - 1)
            };
            if !path_clear {
                continue;
            }
            let k = (0..depth).rev().find(|&k| s[slot(r, k)] == 0).unwrap();
            let mut next = s;
            next[h] = 0;
            next[slot(r, k)] = a;
            let steps = h.abs_diff(door) + k + 1;
            push(next, cost + steps as u32 * ENERGY[a as usize]);
        }

        // Room -> hallway.
        for r in 0..4 {
            let Some(k) = (0..depth).find(|&k| s[slot(r, k)] != 0) else {
                continue;
            };
            if (k..depth).all(|j| s[slot(r, j)] == r as u8 + 1) {
                continue;
            }
            let a = s[slot(r, k)];
            let door = DOORS[r];
            for h in STOPS {
                if !hall_clear(&s, door, h) {
                    continue;
                }
                let mut next = s;
                next[slot(r, k)] = 0;
                next[h] = a;
                let steps = h.abs_diff(door) + k + 1;
                push(next, cost + steps as u32 * ENERGY[a as usize]);
            }
        }
    }
    unreachable!()
}

pub fn part1(input: &[Vec<u8>]) -> impl std::fmt::Display + use<> {
    organise(input, false)
}

pub fn part2(input: &[Vec<u8>]) -> impl std::fmt::Display + use<> {
    organise(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "#############
#...........#
###B#C#B#D###
  #A#D#C#A#
  #########
";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "12521");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "44169");
    }
}
