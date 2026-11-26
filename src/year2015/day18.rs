//! # Day 18: Like a GIF For Your Yard
//!
//! Game of Life on a grid padded with a dead border so neighbour lookups need
//! no bounds checks. Part 2 forces the four corners on after every step.

struct Grid {
    size: usize,
    cells: Vec<u8>,
}

impl Grid {
    fn parse(input: &str) -> Self {
        let lines: Vec<&[u8]> = input
            .lines()
            .map(|l| l.trim().as_bytes())
            .filter(|l| !l.is_empty())
            .collect();
        let size = lines.len();
        let w = size + 2;
        let mut cells = vec![0; w * w];
        for (y, line) in lines.iter().enumerate() {
            for (x, &c) in line.iter().enumerate() {
                cells[(y + 1) * w + x + 1] = (c == b'#') as u8;
            }
        }
        Grid { size, cells }
    }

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

fn animate(input: &str, steps: usize, stuck: bool) -> usize {
    let mut grid = Grid::parse(input);
    if stuck {
        grid.light_corners();
    }
    for _ in 0..steps {
        grid.step();
        if stuck {
            grid.light_corners();
        }
    }
    grid.count()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    animate(input, 100, false)
}

pub fn part2(input: &str) -> usize {
    animate(input, 100, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = ".#.#.#\n...##.\n#....#\n..#...\n#.#..#\n####..\n";

    #[test]
    fn examples() {
        assert_eq!(animate(EXAMPLE, 4, false), 4);
        assert_eq!(animate(EXAMPLE, 5, true), 17);
    }
}
