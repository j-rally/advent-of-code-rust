//! # Day 15: Chiton
//!
//! Dijkstra over the grid with a binary heap. Part 2 tiles the grid 5x5 virtually, computing the
//! risk of a tiled cell as `(base + tx + ty - 1) % 9 + 1`.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

fn read_input(input: &str) -> (Vec<u8>, usize, usize) {
    let lines: Vec<&[u8]> = input
        .lines()
        .map(|l| l.trim().as_bytes())
        .filter(|l| !l.is_empty())
        .collect();
    let (h, w) = (lines.len(), lines[0].len());
    (
        lines
            .iter()
            .flat_map(|l| l.iter().map(|b| b - b'0'))
            .collect(),
        w,
        h,
    )
}

fn lowest_risk(input: &str, scale: usize) -> u32 {
    let (base, bw, bh) = read_input(input);
    let (w, h) = (bw * scale, bh * scale);
    let risk = |x: usize, y: usize| -> u32 {
        let v = base[(y % bh) * bw + x % bw] as usize + x / bw + y / bh;
        ((v - 1) % 9 + 1) as u32
    };
    let mut dist = vec![u32::MAX; w * h];
    let mut heap = BinaryHeap::new();
    dist[0] = 0;
    heap.push(Reverse((0u32, 0usize)));
    while let Some(Reverse((d, i))) = heap.pop() {
        if i == w * h - 1 {
            return d;
        }
        if d > dist[i] {
            continue;
        }
        let (x, y) = (i % w, i / w);
        let candidates = [
            (x > 0).then(|| (x - 1, y)),
            (x + 1 < w).then(|| (x + 1, y)),
            (y > 0).then(|| (x, y - 1)),
            (y + 1 < h).then(|| (x, y + 1)),
        ];
        for (nx, ny) in candidates.into_iter().flatten() {
            let j = ny * w + nx;
            let nd = d + risk(nx, ny);
            if nd < dist[j] {
                dist[j] = nd;
                heap.push(Reverse((nd, j)));
            }
        }
    }
    unreachable!()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    lowest_risk(input, 1)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    lowest_risk(input, 5)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "1163751742
1381373672
2136511328
3694931569
7463417111
1319128137
1359912421
3125421639
1293138521
2311944581
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "40");
        assert_eq!(part2(EXAMPLE).to_string(), "315");
    }
}
