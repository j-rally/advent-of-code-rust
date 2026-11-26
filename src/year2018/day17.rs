//! # Day 17: Reservoir Research
//!
//! Recursive flood fill: water falls until supported, then spreads sideways. A row bounded by
//! clay on both sides becomes still water, which in turn supports the row above.
use crate::util::parse::*;

const SAND: u8 = 0;
const CLAY: u8 = 1;
const FLOWING: u8 = 2;
const STILL: u8 = 3;

struct Ground {
    cells: Vec<u8>,
    width: usize,
    x0: usize,
    ymin: usize,
    ymax: usize,
}

impl Ground {
    fn get(&self, x: usize, y: usize) -> u8 {
        self.cells[y * self.width + x - self.x0]
    }

    fn set(&mut self, x: usize, y: usize, v: u8) {
        self.cells[y * self.width + x - self.x0] = v;
    }

    /// Water arrives at (x, y). Returns true if it ends up supported (still water or clay).
    fn fill(&mut self, x: usize, y: usize) -> bool {
        if y > self.ymax {
            return false;
        }
        match self.get(x, y) {
            CLAY | STILL => return true,
            FLOWING => return false,
            _ => {}
        }
        self.set(x, y, FLOWING);
        if !self.fill(x, y + 1) {
            return false;
        }
        let (left, left_wall) = self.spread(x, y, false);
        let (right, right_wall) = self.spread(x, y, true);
        if left_wall && right_wall {
            for cx in left..=right {
                self.set(cx, y, STILL);
            }
            true
        } else {
            false
        }
    }

    /// Spreads sideways from (x, y). Returns the last water column and whether it hit clay.
    fn spread(&mut self, x: usize, y: usize, right: bool) -> (usize, bool) {
        let mut cx = x;
        loop {
            let nx = if right { cx + 1 } else { cx - 1 };
            if self.get(nx, y) == CLAY {
                return (cx, true);
            }
            self.set(nx, y, FLOWING);
            cx = nx;
            if !self.fill(cx, y + 1) {
                return (cx, false);
            }
        }
    }
}

fn simulate(input: &str) -> Ground {
    let mut veins = Vec::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let v: Vec<usize> = line.iter_unsigned().collect();
        if line.starts_with('x') {
            veins.push((v[0], v[0], v[1], v[2]));
        } else {
            veins.push((v[1], v[2], v[0], v[0]));
        }
    }
    let x0 = veins.iter().map(|v| v.0).min().unwrap() - 1;
    let x1 = veins.iter().map(|v| v.1).max().unwrap() + 1;
    let ymin = veins.iter().map(|v| v.2).min().unwrap();
    let ymax = veins.iter().map(|v| v.3).max().unwrap();
    let width = x1 - x0 + 1;
    let mut ground = Ground {
        cells: vec![SAND; width * (ymax + 2)],
        width,
        x0,
        ymin,
        ymax,
    };
    for &(xa, xb, ya, yb) in &veins {
        for y in ya..=yb {
            for x in xa..=xb {
                ground.set(x, y, CLAY);
            }
        }
    }
    ground.fill(500, 0);
    ground
}

fn count(ground: &Ground, kinds: &[u8]) -> usize {
    ground.cells[ground.ymin * ground.width..(ground.ymax + 1) * ground.width]
        .iter()
        .filter(|c| kinds.contains(c))
        .count()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    count(&simulate(input), &[FLOWING, STILL])
}

pub fn part2(input: &str) -> usize {
    count(&simulate(input), &[STILL])
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
x=495, y=2..7
y=7, x=495..501
x=501, y=3..7
x=498, y=2..4
x=506, y=1..2
x=498, y=10..13
x=504, y=10..13
y=13, x=498..504
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE), 57);
        assert_eq!(part2(EXAMPLE), 29);
    }
}
