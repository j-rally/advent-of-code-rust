//! # Day 14: Disk Defragmentation
//!
//! Each of the 128 rows is the knot hash (from day 10) of `key-row`, read as bits.
//! Part 2 counts connected regions of used squares with a flood fill.

use crate::util::grid::Grid;
use crate::util::point::Point;
use crate::year2017::day10::knot_hash;

pub fn parse(input: &str) -> Grid<bool> {
    let key = input.trim();
    let mut grid = Grid::new(128, 128, false);
    for y in 0..128 {
        let hash = knot_hash(&format!("{key}-{y}"));
        for x in 0..128 {
            grid[Point::new(x, y)] = hash[x as usize / 8] >> (7 - x % 8) & 1 == 1;
        }
    }
    grid
}

pub fn part1(grid: &Grid<bool>) -> usize {
    grid.cells.iter().filter(|&&b| b).count()
}

pub fn part2(grid: &Grid<bool>) -> usize {
    let mut used = grid.clone();
    let mut regions = 0;
    for start in grid.points() {
        if !used[start] {
            continue;
        }
        regions += 1;
        used[start] = false;
        let mut stack = vec![start];
        while let Some(p) = stack.pop() {
            for n in p.neighbors() {
                if used.get(n) == Some(&true) {
                    used[n] = false;
                    stack.push(n);
                }
            }
        }
    }
    regions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(&parse("flqrgnkx")), 8108);
        assert_eq!(part2(&parse("flqrgnkx")), 1242);
    }
}
