//! # Day 19: Tractor Beam
//!
//! Each probe runs a fresh copy of the drone program. Part 2 walks down the beam's left
//! edge row by row and checks whether the top-right corner of a 100x100 square also fits.
use crate::year2019::intcode::{self, IntCode, State};

pub fn parse(input: &str) -> Vec<i64> {
    intcode::parse(input)
}

fn pulled(code: &[i64], x: i64, y: i64) -> bool {
    let mut vm = IntCode::from_code(code);
    vm.input(x);
    vm.input(y);
    vm.run() == State::Output(1)
}

pub fn part1(code: &[i64]) -> usize {
    (0..50)
        .flat_map(|y| (0..50).map(move |x| (x, y)))
        .filter(|&(x, y)| pulled(code, x, y))
        .count()
}

pub fn part2(code: &[i64]) -> i64 {
    let size = 100;
    let mut x = 0;
    let mut y = size - 1;
    loop {
        // Advance to the left edge of the beam on this row (rows near the top may be empty).
        // The left edge never moves left, and grows by at most a few tiles per row.
        let limit = x + 10 * size;
        let mut probe = x;
        while probe < limit && !pulled(code, probe, y) {
            probe += 1;
        }
        if probe < limit {
            x = probe;
            if pulled(code, x + size - 1, y - (size - 1)) {
                return x * 10000 + (y - (size - 1));
            }
        }
        y += 1;
    }
}
