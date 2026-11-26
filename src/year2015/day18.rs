//! # Day 18: Like a GIF For Your Yard
//!
//! Game of Life on a flat array padded with a dead border so neighbour lookups
//! need no bounds checks. Part 2 forces the four corners on after every step.

use crate::util::grid::Grid;

/// A square light grid with a one-cell dead border; cells are 0 or 1.
#[derive(Clone)]
pub struct Lights {
    size: usize,
    cells: Vec<u8>,
}

pub fn parse(input: &str) -> Lights {
    let grid = Grid::parse(input);
    let size = grid.height as usize;
    let w = size + 2;
    let mut cells = vec![0; w * w];
    for p in grid.points() {
        cells[(p.y as usize + 1) * w + p.x as usize + 1] = (grid[p] == b'#') as u8;
    }
    Lights { size, cells }
}

pub fn part1(lights: &Lights) -> usize {
    animate(lights, 100, false)
}

pub fn part2(lights: &Lights) -> usize {
    animate(lights, 100, true)
}

/// Number of lights on after `steps` generations, optionally with the corners stuck on.
fn animate(lights: &Lights, steps: usize, stuck: bool) -> usize {
    let mut lights = lights.clone();
    if stuck {
        lights.light_corners();
    }
    for _ in 0..steps {
        lights.step();
        if stuck {
            lights.light_corners();
        }
    }
    lights.count()
}

impl Lights {
    fn step(&mut self) {
        let w = self.size + 2;
        let mut next = vec![0; w * w];
        for y in 1..=self.size {
            for x in 1..=self.size {
                let i = y * w + x;
                let c = &self.cells;
                let n = c[i - w - 1]
                    + c[i - w]
                    + c[i - w + 1]
                    + c[i - 1]
                    + c[i + 1]
                    + c[i + w - 1]
                    + c[i + w]
                    + c[i + w + 1];
                next[i] = (n == 3 || (n == 2 && c[i] == 1)) as u8;
            }
        }
        self.cells = next;
    }

    fn light_corners(&mut self) {
        let (w, s) = (self.size + 2, self.size);
        for (y, x) in [(1, 1), (1, s), (s, 1), (s, s)] {
            self.cells[y * w + x] = 1;
        }
    }

    fn count(&self) -> usize {
        self.cells.iter().filter(|&&c| c == 1).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = ".#.#.#\n...##.\n#....#\n..#...\n#.#..#\n####..\n";

    #[test]
    fn examples() {
        assert_eq!(animate(&parse(EXAMPLE), 4, false), 4);
        assert_eq!(animate(&parse(EXAMPLE), 5, true), 17);
    }
}
