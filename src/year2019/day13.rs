//! # Day 13: Care Package
//!
//! Part 1 counts block tiles drawn by the arcade program. Part 2 inserts quarters and
//! plays automatically by always moving the paddle towards the ball's x coordinate.
use crate::year2019::intcode::{self, IntCode, State};

pub fn parse(input: &str) -> Vec<i64> {
    intcode::parse(input)
}

pub fn part1(code: &[i64]) -> usize {
    let out = IntCode::from_code(code).run_all();
    out.chunks(3).filter(|c| c[2] == 2).count()
}

pub fn part2(code: &[i64]) -> i64 {
    let mut vm = IntCode::from_code(code);
    vm.write(0, 2);
    let (mut ball, mut paddle, mut score) = (0i64, 0i64, 0i64);
    let mut buf = Vec::with_capacity(3);
    loop {
        match vm.run() {
            State::Output(v) => {
                buf.push(v);
                if buf.len() == 3 {
                    match (buf[0], buf[1], buf[2]) {
                        (-1, 0, s) => score = s,
                        (x, _, 3) => paddle = x,
                        (x, _, 4) => ball = x,
                        _ => {}
                    }
                    buf.clear();
                }
            }
            State::Input => vm.input((ball - paddle).signum()),
            State::Halted => return score,
        }
    }
}
