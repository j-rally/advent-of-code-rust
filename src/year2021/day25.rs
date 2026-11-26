//! # Day 25: Sea Cucumber
//!
//! Simulate the two herds in turn on a wrapping grid, computing each herd's moves from a snapshot
//! so they move simultaneously, until a step moves nothing.

use crate::util::grid::Grid;
use crate::util::point::Point;

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

/// Moves every `herd` cucumber whose wrapped neighbour in direction `step` is empty.
fn advance(grid: &mut Grid<u8>, herd: u8, step: impl Fn(Point) -> Point) -> bool {
    let snapshot = grid.clone();
    let mut moved = false;
    for p in snapshot.points() {
        let next = step(p);
        if snapshot[p] == herd && snapshot[next] == b'.' {
            grid[p] = b'.';
            grid[next] = herd;
            moved = true;
        }
    }
    moved
}

pub fn part1(input: &Grid<u8>) -> impl std::fmt::Display + use<> {
    let mut grid = input.clone();
    let (w, h) = (grid.width, grid.height);
    let mut steps = 0;
    loop {
        steps += 1;
        let east = advance(&mut grid, b'>', |p| Point::new((p.x + 1) % w, p.y));
        let south = advance(&mut grid, b'v', |p| Point::new(p.x, (p.y + 1) % h));
        if !east && !south {
            return steps;
        }
    }
}

pub fn part2(_input: &Grid<u8>) -> impl std::fmt::Display + use<> {
    "Merry Christmas!"
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "v...>>.vv>
.vv>>.vv..
>>.>v>...v
>>v>>.>.v.
v>v.vv.v..
>.>>..v...
.vv..>.>v.
v.v..>>v.v
....v..v.>
";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "58");
    }
}
