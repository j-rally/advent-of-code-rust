//! # Day 19: Tractor Beam
//!
//! Each probe runs a fresh copy of the drone program. Part 2 walks down the beam's left
//! edge row by row and checks whether the top-right corner of a 100x100 square also fits.
use crate::year2019::intcode::{parse as parse_program, IntCode, State};

struct Beam {
    code: Vec<i64>,
}

impl Beam {
    fn pulled(&self, x: i64, y: i64) -> bool {
        let mut vm = IntCode::from_code(&self.code);
        vm.input(x);
        vm.input(y);
        vm.run() == State::Output(1)
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let beam = Beam { code: parse_program(input) };
    (0..50)
        .flat_map(|y| (0..50).map(move |x| (x, y)))
        .filter(|&(x, y)| beam.pulled(x, y))
        .count()
}

pub fn part2(input: &str) -> i64 {
    let beam = Beam { code: parse_program(input) };
    let size = 100;
    let mut x = 0;
    let mut y = size - 1;
    loop {
        // Advance to the left edge of the beam on this row (rows near the top may be empty).
        // The left edge never moves left, and grows by at most a few tiles per row.
        let limit = x + 10 * size;
        let mut probe = x;
        while probe < limit && !beam.pulled(probe, y) {
            probe += 1;
        }
        if probe < limit {
            x = probe;
            if beam.pulled(x + size - 1, y - (size - 1)) {
                return x * 10000 + (y - (size - 1));
            }
        }
        y += 1;
    }
}
