//! # Day 25: Code Chronicle
//!
//! Converts each schematic to its column heights and counts lock/key pairs whose heights never
//! add up to more than the available space.
use crate::util::grid::Grid;
use crate::util::point::Point;

/// The lock and key schematics.
pub fn parse(input: &str) -> Vec<Schematic> {
    input
        .split("\n\n")
        .map(|group| Schematic {
            grid: Grid::parse(group),
        })
        .collect()
}

pub fn part1(schematics: &[Schematic]) -> usize {
    let needed = schematics[0].grid.height as u32 - 2;
    let locks: Vec<_> = schematics
        .iter()
        .filter(|x| x.get_type() == SchematicType::Lock)
        .map(Schematic::total_per_column)
        .collect();
    let keys: Vec<_> = schematics
        .iter()
        .filter(|x| x.get_type() == SchematicType::Key)
        .map(Schematic::total_per_column)
        .collect();

    locks
        .iter()
        .flat_map(|lock| keys.iter().map(move |key| (lock, key)))
        .filter(|(lock, key)| lock.iter().zip(key.iter()).all(|(a, b)| a + b <= needed))
        .count()
}

pub fn part2(_: &[Schematic]) -> &'static str {
    "Merry Christmas!"
}

pub struct Schematic {
    grid: Grid<u8>,
}

impl Schematic {
    fn get_type(&self) -> SchematicType {
        let top_row = &self.grid.cells[..self.grid.width as usize];
        // if row 0 is all # its a lock
        if top_row.iter().all(|&c| c == b'#') {
            SchematicType::Lock
        } else if top_row.iter().all(|&c| c == b'.') {
            SchematicType::Key
        } else {
            panic!("Invalid Schematic");
        }
    }

    fn total_per_column(&self) -> Vec<u32> {
        (0..self.grid.width)
            .map(|x| {
                let filled = (0..self.grid.height)
                    .filter(|&y| self.grid[Point::new(x, y)] == b'#')
                    .count() as u32;
                // remove the all # border (which exists on key and lock)
                filled - 1
            })
            .collect()
    }
}

#[derive(Eq, PartialEq)]
enum SchematicType {
    Lock,
    Key,
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
#####
.####
.####
.####
.#.#.
.#...
.....

#####
##.##
.#.##
...##
...#.
...#.
.....

.....
#....
#....
#...#
#.#.#
#.###
#####

.....
.....
#.#..
###..
###.#
###.#
#####

.....
.....
.....
#....
#.#..
#.#.#
#####";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 3);
    }
}
