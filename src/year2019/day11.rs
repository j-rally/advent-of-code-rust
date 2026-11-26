//! # Day 11: Space Police
//!
//! Drives the IntCode painting robot over a hash map of panels. Part 2 starts on a white
//! panel and reads the painted registration identifier with the shared OCR.
use crate::util::ocr::recognize_points;
use crate::util::point::{ORIGIN, Point, UP};
use crate::year2019::intcode::{self, IntCode, State};
use rustc_hash::FxHashMap;

pub fn parse(input: &str) -> Vec<i64> {
    intcode::parse(input)
}

fn paint(code: &[i64], start: i64) -> FxHashMap<Point, i64> {
    let mut vm = IntCode::from_code(code);
    let mut panels = FxHashMap::default();
    panels.insert(ORIGIN, start);
    let (mut position, mut direction) = (ORIGIN, UP);
    loop {
        vm.input(*panels.get(&position).unwrap_or(&0));
        let State::Output(color) = vm.run() else {
            return panels;
        };
        let State::Output(turn) = vm.run() else {
            return panels;
        };
        panels.insert(position, color);
        direction = if turn == 0 {
            direction.counter_clockwise()
        } else {
            direction.clockwise()
        };
        position += direction;
    }
}

pub fn part1(code: &[i64]) -> usize {
    paint(code, 0).len()
}

pub fn part2(code: &[i64]) -> String {
    let panels = paint(code, 1);
    recognize_points(
        panels
            .into_iter()
            .filter(|&(_, c)| c == 1)
            .map(|(p, _)| (p.x, p.y)),
    )
}
