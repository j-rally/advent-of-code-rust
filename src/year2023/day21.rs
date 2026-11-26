//! # Day 21: Step Counter
//!
//! Step the whole frontier at once on an infinitely tiled map. Part 2 samples the reachable count
//! at 65, 65 + 131 and 65 + 262 steps and extrapolates the quadratic they lie on.
use crate::util::grid::Grid;
use crate::util::point::Point;
use rustc_hash::FxHashSet;

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

pub fn part1(grid: &Grid<u8>) -> usize {
    reachable(grid, 64)
}

pub fn part2(grid: &Grid<u8>) -> usize {
    let mut sol = Solution::new(grid);
    let grid_size = 131;
    let target = 26501365;

    // Sample points: at 65, 196, 327 steps (which is 65 + 131*n for n=0,1,2)
    let sample_points = [65, 65 + grid_size, 65 + grid_size * 2];
    let mut values = vec![];

    let mut steps = 0;
    for target_steps in sample_points {
        while steps < target_steps {
            sol.simulate();
            steps += 1;
        }
        values.push(sol.positions.len() as i64);
    }

    // Fit f(n) = an² + bn + c through (0, values[0]), (1, values[1]), (2, values[2])
    let (y0, y1, y2) = (values[0], values[1], values[2]);
    let a = (y2 - 2 * y1 + y0) / 2;
    let b = y1 - y0 - a;
    let c = y0;

    // target = 65 + 131*n
    let n = (target - 65) / grid_size;
    (a * n * n + b * n + c) as usize
}

fn reachable(grid: &Grid<u8>, steps: usize) -> usize {
    let mut sol = Solution::new(grid);
    for _ in 0..steps {
        sol.simulate();
    }
    sol.positions.len()
}

struct Solution<'a> {
    grid: &'a Grid<u8>,
    positions: FxHashSet<Point>,
    next_positions: FxHashSet<Point>,
}

impl<'a> Solution<'a> {
    fn new(grid: &'a Grid<u8>) -> Self {
        let start = grid.find(b'S').unwrap();
        Self {
            grid,
            positions: FxHashSet::from_iter([start]),
            next_positions: FxHashSet::default(),
        }
    }

    fn simulate(&mut self) {
        self.next_positions.clear();
        let (width, height) = (self.grid.width, self.grid.height);
        for &p in &self.positions {
            for next in p.neighbors() {
                let wrapped = Point::new(next.x.rem_euclid(width), next.y.rem_euclid(height));
                if self.grid[wrapped] != b'#' {
                    self.next_positions.insert(next);
                }
            }
        }
        std::mem::swap(&mut self.positions, &mut self.next_positions);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "...........
.....###.#.
.###.##..#.
..#.#...#..
....#.#....
.##..S####.
.##..#...#.
.......##..
.##.#.####.
.##..##.##.
...........";

    #[test]
    fn test_part1() {
        assert_eq!(reachable(&parse(EXAMPLE), 6), 16);
    }

    #[test]
    fn test_infinite_map() {
        let grid = parse(EXAMPLE);
        assert_eq!(reachable(&grid, 10), 50);
        assert_eq!(reachable(&grid, 50), 1594);
    }
}
