//! # Day 8: Resonant Collinearity
//!
//! Groups antennas by frequency and, for every pair, steps the pair's offset outwards: once for
//! part 1, until leaving the map for part 2 (where the antennas themselves also count).
use crate::util::grid::Grid;
use crate::util::point::Point;
use std::collections::{HashMap, HashSet};

/// The map, and antenna positions grouped by frequency.
pub struct City {
    grid: Grid<u8>,
    positions_by_char: HashMap<u8, Vec<Point>>,
}

pub fn parse(input: &str) -> City {
    let grid = Grid::parse(input);
    let mut positions_by_char: HashMap<u8, Vec<Point>> = HashMap::new();
    for p in grid.points() {
        if grid[p] != b'.' {
            positions_by_char.entry(grid[p]).or_default().push(p);
        }
    }
    City {
        grid,
        positions_by_char,
    }
}

pub fn part1(city: &City) -> usize {
    let mut antinodes = HashSet::new();
    for positions in city.positions_by_char.values() {
        for (i, &a) in positions.iter().enumerate() {
            for &b in &positions[i + 1..] {
                let delta = b - a;
                for p in [a - delta, b + delta] {
                    if city.grid.contains(p) {
                        antinodes.insert(p);
                    }
                }
            }
        }
    }
    antinodes.len()
}

pub fn part2(city: &City) -> usize {
    let mut antinodes = HashSet::new();
    for positions in city.positions_by_char.values() {
        for (i, &a) in positions.iter().enumerate() {
            for &b in &positions[i + 1..] {
                let delta = b - a;
                let mut p = a - delta;
                while city.grid.contains(p) {
                    antinodes.insert(p);
                    p -= delta;
                }
                let mut p = b + delta;
                while city.grid.contains(p) {
                    antinodes.insert(p);
                    p += delta;
                }
            }
        }
        antinodes.extend(positions.iter().copied());
    }
    antinodes.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
............
........0...
.....0......
.......0....
....0.......
......A.....
............
............
........A...
.........A..
............
............";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 14);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 34);
    }
}
