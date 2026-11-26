//! # Day 23: Experimental Emergency Teleportation
//!
//! Part 2 is a best-first octree search: boxes are prioritised by how many bots can reach
//! them (an upper bound), then by distance to the origin. The first unit box popped is
//! optimal because no other box can contain a point in range of more bots.
use crate::util::parse::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

struct Bot {
    pos: [i64; 3],
    r: i64,
}

fn read_input(input: &str) -> Vec<Bot> {
    let nums: Vec<i64> = input.iter_signed().collect();
    nums.chunks_exact(4)
        .map(|c| Bot {
            pos: [c[0], c[1], c[2]],
            r: c[3],
        })
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let bots = read_input(input);
    let strongest = bots.iter().max_by_key(|b| b.r).unwrap();
    bots.iter()
        .filter(|b| {
            (0..3)
                .map(|i| (b.pos[i] - strongest.pos[i]).abs())
                .sum::<i64>()
                <= strongest.r
        })
        .count()
}

/// Manhattan distance from a point to the box `[lo, lo + size)` on every axis.
fn distance(point: &[i64; 3], lo: &[i64; 3], size: i64) -> i64 {
    (0..3)
        .map(|i| (lo[i] - point[i]).max(0) + (point[i] - (lo[i] + size - 1)).max(0))
        .sum()
}

pub fn part2(input: &str) -> i64 {
    let bots = read_input(input);
    let extent = bots
        .iter()
        .flat_map(|b| b.pos.iter().map(move |p| p.abs() + b.r))
        .max()
        .unwrap();
    let mut size = 1;
    while size < 2 * extent + 2 {
        size *= 2;
    }
    let origin = [0, 0, 0];
    let count = |lo: &[i64; 3], size: i64| {
        bots.iter()
            .filter(|b| distance(&b.pos, lo, size) <= b.r)
            .count()
    };
    let start = [-size / 2; 3];
    let mut heap = BinaryHeap::new();
    heap.push((
        count(&start, size),
        Reverse(distance(&origin, &start, size)),
        Reverse(size),
        start,
    ));
    while let Some((_, Reverse(dist), Reverse(size), lo)) = heap.pop() {
        if size == 1 {
            return dist;
        }
        let half = size / 2;
        for i in 0..8 {
            let child = [
                lo[0] + if i & 1 != 0 { half } else { 0 },
                lo[1] + if i & 2 != 0 { half } else { 0 },
                lo[2] + if i & 4 != 0 { half } else { 0 },
            ];
            let n = count(&child, half);
            if n > 0 {
                heap.push((
                    n,
                    Reverse(distance(&origin, &child, half)),
                    Reverse(half),
                    child,
                ));
            }
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "\
pos=<0,0,0>, r=4
pos=<1,0,0>, r=1
pos=<4,0,0>, r=3
pos=<0,2,0>, r=1
pos=<0,5,0>, r=3
pos=<0,0,3>, r=1
pos=<1,1,1>, r=1
pos=<1,1,2>, r=1
pos=<1,3,1>, r=1
";

    const EXAMPLE2: &str = "\
pos=<10,12,12>, r=2
pos=<12,14,12>, r=2
pos=<16,12,12>, r=4
pos=<14,14,14>, r=6
pos=<50,50,50>, r=200
pos=<10,10,10>, r=5
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE1), 7);
        assert_eq!(part2(EXAMPLE2), 36);
    }
}
