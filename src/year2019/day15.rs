//! # Day 15: Oxygen System
//!
//! Parsing maps the whole maze by depth-first exploration with the repair droid (backtracking
//! after each step); the parts then run BFS from the start (part 1) and from the oxygen system
//! (part 2).
use crate::util::point::{DOWN, LEFT, ORIGIN, Point, RIGHT, UP};
use crate::year2019::intcode::{self, IntCode, State};
use rustc_hash::FxHashMap;
use std::collections::VecDeque;

/// Movement commands and the direction each one moves the droid.
const DIRS: [(i64, Point); 4] = [(1, UP), (2, DOWN), (3, LEFT), (4, RIGHT)];

/// Every explored cell (`true` if open) and the oxygen system's location.
pub struct Maze {
    cells: FxHashMap<Point, bool>,
    oxygen: Point,
}

fn reverse(cmd: i64) -> i64 {
    [0, 2, 1, 4, 3][cmd as usize]
}

/// Runs the droid program to explore every reachable cell.
pub fn parse(input: &str) -> Maze {
    let mut vm = IntCode::from_code(&intcode::parse(input));
    let mut cells = FxHashMap::default();
    cells.insert(ORIGIN, true);
    let mut oxygen = ORIGIN;
    // Stack of (position, next direction index, command that led here).
    let mut stack: Vec<(Point, usize, i64)> = vec![(ORIGIN, 0, 0)];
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
        let (cmd, dir) = DIRS[i];
        let next = pos + dir;
        if cells.contains_key(&next) {
            continue;
        }
        let status = step(&mut vm, cmd);
        cells.insert(next, status != 0);
        if status != 0 {
            if status == 2 {
                oxygen = next;
            }
            stack.push((next, 0, cmd));
        }
    }
    Maze { cells, oxygen }
}

fn bfs(maze: &Maze, start: Point) -> FxHashMap<Point, usize> {
    let mut dist = FxHashMap::default();
    dist.insert(start, 0);
    let mut queue = VecDeque::from([start]);
    while let Some(p) = queue.pop_front() {
        let d = dist[&p];
        for n in p.neighbors() {
            if maze.cells.get(&n) == Some(&true) && !dist.contains_key(&n) {
                dist.insert(n, d + 1);
                queue.push_back(n);
            }
        }
    }
    dist
}

pub fn part1(maze: &Maze) -> usize {
    bfs(maze, ORIGIN)[&maze.oxygen]
}

pub fn part2(maze: &Maze) -> usize {
    *bfs(maze, maze.oxygen).values().max().unwrap()
}
