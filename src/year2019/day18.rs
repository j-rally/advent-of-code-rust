//! # Day 18: Many-Worlds Interpretation
//!
//! BFS from every robot and key builds a compact graph of key-to-key edges annotated with
//! the doors that block them and the keys passed on the way. Dijkstra then searches over
//! (robot positions, collected keys) states; part 2 simply has four robots.
use rustc_hash::FxHashMap;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

#[derive(Clone, Copy)]
struct Edge {
    to: usize,
    dist: u32,
    doors: u32,
    passed: u32,
}

/// Nodes 0..26 are keys a..z, nodes 26.. are robots.
fn graph(grid: &[Vec<u8>]) -> (Vec<Vec<Edge>>, Vec<usize>, u32) {
    let mut nodes = vec![None; 26];
    let mut all = 0u32;
    for (y, row) in grid.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c.is_ascii_lowercase() {
                nodes[(c - b'a') as usize] = Some((x, y));
                all |= 1 << (c - b'a');
            } else if c == b'@' {
                nodes.push(Some((x, y)));
            }
        }
    }
    let robots: Vec<usize> = (26..nodes.len()).collect();
    let width = grid[0].len();
    let mut edges = vec![Vec::new(); nodes.len()];
    for (from, start) in nodes.iter().enumerate() {
        let Some(start) = *start else { continue };
        let mut seen = vec![false; width * grid.len()];
        seen[start.1 * width + start.0] = true;
        let mut queue = VecDeque::from([(start, 0u32, 0u32, 0u32)]);
        while let Some(((x, y), dist, doors, passed)) = queue.pop_front() {
            for (nx, ny) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                let c = grid[ny][nx];
                if c == b'#' || seen[ny * width + nx] {
                    continue;
                }
                seen[ny * width + nx] = true;
                let mut doors = doors;
                let mut passed = passed;
                if c.is_ascii_uppercase() {
                    doors |= 1 << (c - b'A');
                }
                if c.is_ascii_lowercase() {
                    let k = (c - b'a') as usize;
                    edges[from].push(Edge {
                        to: k,
                        dist: dist + 1,
                        doors,
                        passed,
                    });
                    passed |= 1 << k;
                }
                queue.push_back(((nx, ny), dist + 1, doors, passed));
            }
        }
    }
    (edges, robots, all)
}

fn solve(grid: &[Vec<u8>]) -> u32 {
    let (edges, robots, all) = graph(grid);
    let mut start = [0u8; 4];
    for (i, &r) in robots.iter().enumerate() {
        start[i] = r as u8;
    }
    let n = robots.len();
    let mut best: FxHashMap<([u8; 4], u32), u32> = FxHashMap::default();
    let mut heap = BinaryHeap::new();
    best.insert((start, 0), 0);
    heap.push(Reverse((0u32, start, 0u32)));
    while let Some(Reverse((dist, pos, keys))) = heap.pop() {
        if keys == all {
            return dist;
        }
        if best.get(&(pos, keys)).is_some_and(|&d| d < dist) {
            continue;
        }
        for r in 0..n {
            for e in &edges[pos[r] as usize] {
                let bit = 1 << e.to;
                if keys & bit != 0 || e.doors & !keys != 0 || e.passed & !keys != 0 {
                    continue;
                }
                let mut next = pos;
                next[r] = e.to as u8;
                let state = (next, keys | bit);
                let d = dist + e.dist;
                if best.get(&state).is_none_or(|&b| d < b) {
                    best.insert(state, d);
                    heap.push(Reverse((d, next, keys | bit)));
                }
            }
        }
    }
    unreachable!()
}

fn read_input(input: &str) -> Vec<Vec<u8>> {
    input
        .lines()
        .map(|l| l.trim_end().as_bytes().to_vec())
        .filter(|l| !l.is_empty())
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    solve(&read_input(input))
}

pub fn part2(input: &str) -> u32 {
    let mut grid = read_input(input);
    let starts: Vec<(usize, usize)> = grid
        .iter()
        .enumerate()
        .flat_map(|(y, r)| {
            r.iter()
                .enumerate()
                .filter(|&(_, &c)| c == b'@')
                .map(move |(x, _)| (x, y))
        })
        .collect();
    if starts.len() == 1 {
        let (x, y) = starts[0];
        let patch = [b"@#@", b"###", b"@#@"];
        for dy in 0..3 {
            for dx in 0..3 {
                grid[y + dy - 1][x + dx - 1] = patch[dy][dx];
            }
        }
    }
    solve(&grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("#########\n#b.A.@.a#\n#########"), 8);
        let b = "########################
#f.D.E.e.C.b.A.@.a.B.c.#
######################.#
#d.....................#
########################";
        assert_eq!(part1(b), 86);
        let c = "#################
#i.G..c...e..H.p#
########.########
#j.A..b...f..D.o#
########@########
#k.E..a...g..B.n#
########.########
#l.F..d...h..C.m#
#################";
        assert_eq!(part1(c), 136);
        let d = "#######\n#a.#Cd#\n##...##\n##.@.##\n##...##\n#cB#Ab#\n#######";
        assert_eq!(part2(d), 8);
        let e = "#############
#g#f.D#..h#l#
#F###e#E###.#
#dCba@#@BcIJ#
#############
#nK.L@#@G...#
#M###N#H###.#
#o#m..#i#jk.#
#############";
        assert_eq!(part2(e), 72);
    }
}
