//! # Day 22: Sporifica Virus
//!
//! Simulate the virus carrier on a flat grid that doubles in size whenever the carrier
//! walks off the edge. Cell states: 0 clean, 1 weakened, 2 infected, 3 flagged.

use crate::util::grid::Grid;
use crate::util::point::{Point, UP};

const CLEAN: u8 = 0;
const WEAKENED: u8 = 1;
const INFECTED: u8 = 2;
const FLAGGED: u8 = 3;

/// A square of cells centred on the origin that grows on demand.
struct Board {
    size: i64,
    offset: i64,
    cells: Vec<u8>,
}

impl Board {
    fn index(&mut self, p: Point) -> usize {
        let (x, y) = (p.x + self.offset, p.y + self.offset);
        if x < 0 || y < 0 || x >= self.size || y >= self.size {
            self.grow();
            return self.index(p);
        }
        (y * self.size + x) as usize
    }

    fn grow(&mut self) {
        let nsize = self.size * 2 + 1;
        let shift = (nsize - self.size) / 2;
        let mut cells = vec![CLEAN; (nsize * nsize) as usize];
        for y in 0..self.size {
            for x in 0..self.size {
                cells[((y + shift) * nsize + x + shift) as usize] =
                    self.cells[(y * self.size + x) as usize];
            }
        }
        self.cells = cells;
        self.size = nsize;
        self.offset += shift;
    }
}

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

fn simulate(map: &Grid<u8>, bursts: usize, evolved: bool) -> usize {
    let mut board = Board {
        size: 512,
        offset: 256,
        cells: vec![CLEAN; 512 * 512],
    };
    let centre = Point::new(map.width / 2, map.height / 2);
    for p in map.points().filter(|&p| map[p] == b'#') {
        let i = board.index(p - centre);
        board.cells[i] = INFECTED;
    }
    let mut pos = Point::new(0, 0);
    let mut dir = UP;
    let mut infections = 0;
    for _ in 0..bursts {
        let i = board.index(pos);
        let cell = &mut board.cells[i];
        match *cell {
            CLEAN => {
                dir = dir.counter_clockwise();
                *cell = if evolved { WEAKENED } else { INFECTED };
                infections += usize::from(!evolved);
            }
            WEAKENED => {
                *cell = INFECTED;
                infections += 1;
            }
            INFECTED => {
                dir = dir.clockwise();
                *cell = if evolved { FLAGGED } else { CLEAN };
            }
            _ => {
                dir = -dir;
                *cell = CLEAN;
            }
        }
        pos += dir;
    }
    infections
}

pub fn part1(map: &Grid<u8>) -> usize {
    simulate(map, 10_000, false)
}

pub fn part2(map: &Grid<u8>) -> usize {
    simulate(map, 10_000_000, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "..#\n#..\n...\n";

    #[test]
    fn examples() {
        let map = parse(EXAMPLE);
        assert_eq!(simulate(&map, 7, false), 5);
        assert_eq!(simulate(&map, 70, false), 41);
        assert_eq!(part1(&map), 5587);
        assert_eq!(simulate(&map, 100, true), 26);
        assert_eq!(part2(&map), 2511944);
    }
}
