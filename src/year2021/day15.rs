//! # Day 15: Chiton
//!
//! Dijkstra over the grid with a binary heap. Part 2 tiles the grid 5x5 virtually, computing the
//! risk of a tiled cell as `(base + tx + ty - 1) % 9 + 1`.

use crate::util::grid::Grid;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Risk levels as numbers `1..=9`.
pub fn parse(input: &str) -> Grid<u8> {
    let mut grid = Grid::parse(input);
    grid.cells.iter_mut().for_each(|b| *b -= b'0');
    grid
}

/// Dijkstra over the flat cell array, which is faster than going through `Point`s here.
fn lowest_risk(grid: &Grid<u8>, scale: usize) -> u32 {
    let (base, bw, bh) = (&grid.cells, grid.width as usize, grid.height as usize);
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

pub fn part1(input: &Grid<u8>) -> impl std::fmt::Display + use<> {
    lowest_risk(input, 1)
}

pub fn part2(input: &Grid<u8>) -> impl std::fmt::Display + use<> {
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
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "40");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "315");
    }
}
