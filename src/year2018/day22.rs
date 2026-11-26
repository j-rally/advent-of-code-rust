//! # Day 22: Mode Maze
//!
//! Build the erosion grid with dynamic programming (with a margin past the target). Part 2
//! is Dijkstra over (position, tool) states; a tool is allowed in a region iff its index
//! differs from the region type.
use crate::util::parse::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// How far past the target the search may wander.
const MARGIN: usize = 100;

struct Cave {
    kinds: Vec<u8>,
    width: usize,
    height: usize,
    tx: usize,
    ty: usize,
}

fn build(input: &str, width: usize, height: usize) -> Cave {
    let v: Vec<usize> = input.iter_unsigned().collect();
    let (depth, tx, ty) = (v[0], v[1], v[2]);
    let (width, height) = (width.max(tx + 1), height.max(ty + 1));
    let mut erosion = vec![0usize; width * height];
    for y in 0..height {
        for x in 0..width {
            let index = if (x == 0 && y == 0) || (x == tx && y == ty) {
                0
            } else if y == 0 {
                x * 16807
            } else if x == 0 {
                y * 48271
            } else {
                erosion[y * width + x - 1] * erosion[(y - 1) * width + x]
            };
            erosion[y * width + x] = (index + depth) % 20183;
        }
    }
    let kinds = erosion.iter().map(|e| (e % 3) as u8).collect();
    Cave {
        kinds,
        width,
        height,
        tx,
        ty,
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let cave = build(input, 0, 0);
    (0..=cave.ty)
        .flat_map(|y| (0..=cave.tx).map(move |x| (x, y)))
        .map(|(x, y)| cave.kinds[y * cave.width + x] as usize)
        .sum()
}

pub fn part2(input: &str) -> u32 {
    let v: Vec<usize> = input.iter_unsigned().collect();
    let cave = build(input, v[1] + MARGIN, v[2] + MARGIN);
    let (w, h) = (cave.width, cave.height);
    // Tools: 0 = neither, 1 = torch, 2 = climbing gear.
    let mut best = vec![u32::MAX; w * h * 3];
    let mut heap = BinaryHeap::new();
    let start = 1;
    best[start] = 0;
    heap.push(Reverse((0u32, 0usize, 1usize)));
    let goal = (cave.ty * w + cave.tx) * 3 + 1;
    while let Some(Reverse((time, pos, tool))) = heap.pop() {
        let state = pos * 3 + tool;
        if state == goal {
            return time;
        }
        if time > best[state] {
            continue;
        }
        let kind = cave.kinds[pos] as usize;
        let other = 3 - kind - tool;
        let mut push = |t: u32, p: usize, tl: usize, heap: &mut BinaryHeap<_>| {
            let s = p * 3 + tl;
            if t < best[s] {
                best[s] = t;
                heap.push(Reverse((t, p, tl)));
            }
        };
        push(time + 7, pos, other, &mut heap);
        let (x, y) = (pos % w, pos / w);
        let mut neighbours = Vec::with_capacity(4);
        if x > 0 {
            neighbours.push(pos - 1);
        }
        if x + 1 < w {
            neighbours.push(pos + 1);
        }
        if y > 0 {
            neighbours.push(pos - w);
        }
        if y + 1 < h {
            neighbours.push(pos + w);
        }
        for n in neighbours {
            if cave.kinds[n] as usize != tool {
                push(time + 1, n, tool, &mut heap);
            }
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "depth: 510\ntarget: 10,10\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE), 114);
        assert_eq!(part2(EXAMPLE), 45);
    }
}
