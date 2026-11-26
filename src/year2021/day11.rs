//! # Day 11: Dumbo Octopus
//!
//! Direct simulation on the 10x10 grid: increment all, then propagate flashes with a stack so
//! each octopus flashes at most once per step, finally resetting flashed cells to zero.

use crate::util::grid::Grid;

/// Energy levels as numbers `0..=9`.
pub fn parse(input: &str) -> Grid<u8> {
    let mut grid = Grid::parse(input);
    grid.cells.iter_mut().for_each(|b| *b -= b'0');
    grid
}

fn step(grid: &mut Grid<u8>) -> usize {
    let mut stack = Vec::new();
    for p in grid.points() {
        grid[p] += 1;
        if grid[p] == 10 {
            stack.push(p);
        }
    }
    let mut flashes = 0;
    while let Some(p) = stack.pop() {
        flashes += 1;
        for n in p.all_neighbors() {
            if let Some(v) = grid.get_mut(n) {
                *v += 1;
                if *v == 10 {
                    stack.push(n);
                }
            }
        }
    }
    for v in &mut grid.cells {
        if *v >= 10 {
            *v = 0;
        }
    }
    flashes
}

pub fn part1(input: &Grid<u8>) -> impl std::fmt::Display + use<> {
    let mut grid = input.clone();
    (0..100).map(|_| step(&mut grid)).sum::<usize>()
}

pub fn part2(input: &Grid<u8>) -> impl std::fmt::Display + use<> {
    let mut grid = input.clone();
    let size = grid.cells.len();
    (1..).find(|_| step(&mut grid) == size).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "5483143223
2745854711
5264556173
6141336146
6357385478
4167524645
2176841721
6882881134
4846848554
5283751526
";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "1656");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "195");
    }
}
