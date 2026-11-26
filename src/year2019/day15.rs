//! # Day 15: Oxygen System
//!
//! Maps the whole maze by depth-first exploration with the repair droid (backtracking
//! after each step), then runs BFS from the start (part 1) and from the oxygen system (part 2).
use crate::year2019::intcode::{IntCode, State};
use rustc_hash::FxHashMap;
use std::collections::VecDeque;

type Point = (i64, i64);
const DIRS: [(i64, Point); 4] = [(1, (0, -1)), (2, (0, 1)), (3, (-1, 0)), (4, (1, 0))];

fn reverse(cmd: i64) -> i64 {
    [0, 2, 1, 4, 3][cmd as usize]
}

/// Returns open cells and the oxygen system location.
fn explore(input: &str) -> (FxHashMap<Point, bool>, Point) {
    let mut vm = IntCode::new(input);
    let mut map = FxHashMap::default();
    map.insert((0, 0), true);
    let mut oxygen = (0, 0);
    // Stack of (position, next direction index, command that led here).
    let mut stack: Vec<(Point, usize, i64)> = vec![((0, 0), 0, 0)];
    let step = |vm: &mut IntCode, cmd: i64| -> i64 {
        vm.input(cmd);
        match vm.run() {
            State::Output(v) => v,
            other => panic!("Unexpected {other:?}"),
        }
    };
    while let Some(top) = stack.last_mut() {
        let (pos, i, back) = *top;
        if i == DIRS.len() {
            stack.pop();
            if back != 0 {
                step(&mut vm, reverse(back));
            }
            continue;
        }
        top.1 += 1;
        let (cmd, (dx, dy)) = DIRS[i];
        let next = (pos.0 + dx, pos.1 + dy);
        if map.contains_key(&next) {
            continue;
        }
        let status = step(&mut vm, cmd);
        map.insert(next, status != 0);
        if status != 0 {
            if status == 2 {
                oxygen = next;
            }
            stack.push((next, 0, cmd));
        }
    }
    (map, oxygen)
}

fn bfs(map: &FxHashMap<Point, bool>, start: Point) -> FxHashMap<Point, usize> {
    let mut dist = FxHashMap::default();
    dist.insert(start, 0);
    let mut queue = VecDeque::from([start]);
    while let Some(p) = queue.pop_front() {
        let d = dist[&p];
        for (_, (dx, dy)) in DIRS {
            let n = (p.0 + dx, p.1 + dy);
            if map.get(&n) == Some(&true) && !dist.contains_key(&n) {
                dist.insert(n, d + 1);
                queue.push_back(n);
            }
        }
    }
    dist
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let (map, oxygen) = explore(input);
    bfs(&map, (0, 0))[&oxygen]
}

pub fn part2(input: &str) -> usize {
    let (map, oxygen) = explore(input);
    *bfs(&map, oxygen).values().max().unwrap()
}
