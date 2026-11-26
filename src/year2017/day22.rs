//! # Day 22: Sporifica Virus
//!
//! Simulate the virus carrier on a flat grid that doubles in size whenever the carrier
//! walks off the edge. Cell states: 0 clean, 1 weakened, 2 infected, 3 flagged.

const CLEAN: u8 = 0;
const WEAKENED: u8 = 1;
const INFECTED: u8 = 2;
const FLAGGED: u8 = 3;

struct Grid {
    size: i64,
    offset: i64,
    cells: Vec<u8>,
}

impl Grid {
    fn index(&mut self, x: i64, y: i64) -> usize {
        while x + self.offset < 0
            || y + self.offset < 0
            || x + self.offset >= self.size
            || y + self.offset >= self.size
        {
            self.grow();
        }
        ((y + self.offset) * self.size + x + self.offset) as usize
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

fn simulate(input: &str, bursts: usize, evolved: bool) -> usize {
    let lines: Vec<&[u8]> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().as_bytes())
        .collect();
    let n = lines.len() as i64;
    let mut grid = Grid {
        size: 512,
        offset: 256,
        cells: vec![CLEAN; 512 * 512],
    };
    for (y, row) in lines.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            if c == b'#' {
                let i = grid.index(x as i64 - n / 2, y as i64 - n / 2);
                grid.cells[i] = INFECTED;
            }
        }
    }
    let (mut x, mut y) = (0i64, 0i64);
    let (mut dx, mut dy) = (0i64, -1i64);
    let mut infections = 0;
    for _ in 0..bursts {
        let i = grid.index(x, y);
        let cell = &mut grid.cells[i];
        match *cell {
            CLEAN => {
                (dx, dy) = (dy, -dx);
                *cell = if evolved { WEAKENED } else { INFECTED };
                infections += usize::from(!evolved);
            }
            WEAKENED => {
                *cell = INFECTED;
                infections += 1;
            }
            INFECTED => {
                (dx, dy) = (-dy, dx);
                *cell = if evolved { FLAGGED } else { CLEAN };
            }
            _ => {
                (dx, dy) = (-dx, -dy);
                *cell = CLEAN;
            }
        }
        x += dx;
        y += dy;
    }
    infections
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    simulate(input, 10_000, false)
}

pub fn part2(input: &str) -> usize {
    simulate(input, 10_000_000, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "..#\n#..\n...\n";

    #[test]
    fn examples() {
        assert_eq!(simulate(EXAMPLE, 7, false), 5);
        assert_eq!(simulate(EXAMPLE, 70, false), 41);
        assert_eq!(part1(EXAMPLE), 5587);
        assert_eq!(simulate(EXAMPLE, 100, true), 26);
        assert_eq!(part2(EXAMPLE), 2511944);
    }
}
