//! # Day 3: Gear Ratios
//!
//! Scan the schematic once for numbers and the cells they cover. Part 1 sums numbers touching any
//! symbol; part 2 groups numbers by the `*` cells they touch and keeps gears with exactly two.
use crate::util::grid::Grid;
use crate::util::point::{DIAGONAL, Point};
use std::collections::{HashMap, HashSet};

pub struct Schematic {
    grid: Grid<u8>,
    numbers: Vec<Number>,
}

struct Number {
    value: u32,
    positions: Vec<Point>,
}

pub fn parse(input: &str) -> Schematic {
    let grid = Grid::parse(input);
    let mut numbers = Vec::new();
    for y in 0..grid.height {
        let mut x = 0;
        while x < grid.width {
            let mut value = 0;
            let mut positions = Vec::new();
            while x < grid.width && grid[Point::new(x, y)].is_ascii_digit() {
                let p = Point::new(x, y);
                value = value * 10 + u32::from(grid[p] - b'0');
                positions.push(p);
                x += 1;
            }
            if !positions.is_empty() {
                numbers.push(Number { value, positions });
            }
            x += 1;
        }
    }
    Schematic { grid, numbers }
}

pub fn part1(schematic: &Schematic) -> u32 {
    schematic
        .numbers
        .iter()
        .filter(|n| adjacent_to_symbol(&n.positions, &schematic.grid))
        .map(|n| n.value)
        .sum()
}

pub fn part2(schematic: &Schematic) -> u32 {
    let mut cog_map = HashMap::<Point, Vec<u32>>::new();
    for number in &schematic.numbers {
        for cog in cog_positions(&number.positions, &schematic.grid) {
            cog_map.entry(cog).or_default().push(number.value);
        }
    }
    cog_map
        .values()
        .filter(|val| val.len() == 2)
        .map(|val| val[0] * val[1])
        .sum()
}

fn adjacent_to_symbol(positions: &[Point], grid: &Grid<u8>) -> bool {
    positions.iter().any(|&p| {
        DIAGONAL.iter().any(|&d| {
            grid.get(p + d)
                .is_some_and(|&c| c != b'.' && !c.is_ascii_digit())
        })
    })
}

fn cog_positions(positions: &[Point], grid: &Grid<u8>) -> HashSet<Point> {
    positions
        .iter()
        .flat_map(|&p| p.all_neighbors())
        .filter(|&n| grid.get(n) == Some(&b'*'))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "467..114..
...*......
..35..633.
......#...
617*......
.....+.58.
..592.....
......755.
...$.*....
.664.598..";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 4361);
    }

    #[test]
    fn test_part1_help() {
        let input = "12.......*..
+.........34
.......-12..
..78........
..*....60...
78..........
.......23...
....90*12...
............
2.2......12.
.*.........*
1.1.......56";
        assert_eq!(part1(&parse(input)), 413);
    }

    #[test]
    fn test_part1_help_2() {
        let input = "12.......*..
+.........34
.......-12..
..78........
..*....60...
78.........9
.5.....23..$
8...90*12...
............
2.2......12.
.*.........*
1.1..503+.56";
        assert_eq!(part1(&parse(input)), 925);
    }

    #[test]
    fn test_part1_help_3() {
        assert_eq!(part1(&parse("100\n200")), 0);
    }

    #[test]
    fn test_part1_help_4() {
        assert_eq!(part1(&parse("503+")), 503);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 467835);
    }
}
