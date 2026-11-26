//! # Day 17: Pyroclastic Flow
//!
//! Rows are 7-bit masks. Part 2 detects a cycle keyed on (rock, jet index, top 32
//! rows) and extrapolates the height for the remaining whole cycles.

use rustc_hash::FxHashMap;

const ROCKS: [&[u8]; 5] = [
    &[0b0011110],
    &[0b0001000, 0b0011100, 0b0001000],
    &[0b0011100, 0b0000100, 0b0000100],
    &[0b0010000, 0b0010000, 0b0010000, 0b0010000],
    &[0b0011000, 0b0011000],
];

struct Sim<'a> {
    jets: &'a [u8],
    jet: usize,
    tower: Vec<u8>,
}

impl Sim<'_> {
    fn fits(&self, rock: &[u8], y: usize) -> bool {
        rock.iter()
            .enumerate()
            .all(|(i, &r)| self.tower.get(y + i).is_none_or(|&t| t & r == 0))
    }

    fn drop(&mut self, index: usize) {
        let mut rock: Vec<u8> = ROCKS[index % 5].to_vec();
        let mut y = self.tower.len() + 3;
        loop {
            let jet = self.jets[self.jet];
            self.jet = (self.jet + 1) % self.jets.len();
            let shifted: Option<Vec<u8>> = if jet == b'<' {
                rock.iter()
                    .all(|&r| r & 0b1000000 == 0)
                    .then(|| rock.iter().map(|&r| r << 1).collect())
            } else {
                rock.iter()
                    .all(|&r| r & 1 == 0)
                    .then(|| rock.iter().map(|&r| r >> 1).collect())
            };
            if let Some(s) = shifted {
                if self.fits(&s, y) {
                    rock = s;
                }
            }
            if y > 0 && self.fits(&rock, y - 1) {
                y -= 1;
            } else {
                break;
            }
        }
        for (i, &r) in rock.iter().enumerate() {
            if y + i >= self.tower.len() {
                self.tower.push(0);
            }
            self.tower[y + i] |= r;
        }
    }
}

fn height(input: &str, total: u64) -> u64 {
    let mut sim = Sim {
        jets: input.trim().as_bytes(),
        jet: 0,
        tower: Vec::new(),
    };
    let mut seen: FxHashMap<(usize, usize, [u8; 32]), (u64, u64)> = FxHashMap::default();
    let mut extra = 0;
    let mut n = 0;
    while n < total {
        sim.drop(n as usize);
        n += 1;
        if extra == 0 && sim.tower.len() >= 32 {
            let mut top = [0u8; 32];
            top.copy_from_slice(&sim.tower[sim.tower.len() - 32..]);
            let key = ((n % 5) as usize, sim.jet, top);
            let h = sim.tower.len() as u64;
            if let Some(&(pn, ph)) = seen.get(&key) {
                let period = n - pn;
                let cycles = (total - n) / period;
                extra = cycles * (h - ph);
                n += cycles * period;
            } else {
                seen.insert(key, (n, h));
            }
        }
    }
    sim.tower.len() as u64 + extra
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    height(input, 2022)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    height(input, 1_000_000_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = ">>><<><>><<<>><>>><<<>>><<<><<<>><>><<>>\n";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE).to_string(), "3068");
        assert_eq!(part2(EXAMPLE).to_string(), "1514285714288");
    }
}
