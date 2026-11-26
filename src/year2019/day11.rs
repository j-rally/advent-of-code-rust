//! # Day 11: Space Police
//!
//! Drives the IntCode painting robot over a hash map of panels. Part 2 starts on a white
//! panel and decodes the painted registration identifier with day 8's OCR.
use crate::year2019::day08::ocr;
use crate::year2019::intcode::{IntCode, State};
use rustc_hash::FxHashMap;

fn paint(input: &str, start: i64) -> FxHashMap<(i64, i64), i64> {
    let mut vm = IntCode::new(input);
    let mut panels = FxHashMap::default();
    panels.insert((0, 0), start);
    let (mut x, mut y, mut dx, mut dy) = (0i64, 0i64, 0i64, -1i64);
    loop {
        vm.input(*panels.get(&(x, y)).unwrap_or(&0));
        let State::Output(color) = vm.run() else {
            return panels;
        };
        let State::Output(turn) = vm.run() else {
            return panels;
        };
        panels.insert((x, y), color);
        (dx, dy) = if turn == 0 { (dy, -dx) } else { (-dy, dx) };
        x += dx;
        y += dy;
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    paint(input, 0).len()
}

pub fn part2(input: &str) -> String {
    let panels = paint(input, 1);
    let white: Vec<_> = panels
        .iter()
        .filter(|&(_, &c)| c == 1)
        .map(|(&p, _)| p)
        .collect();
    let min_x = white.iter().map(|p| p.0).min().unwrap();
    let min_y = white.iter().map(|p| p.1).min().unwrap();
    let max_x = white.iter().map(|p| p.0).max().unwrap();
    // The first glyph may have an empty left column (e.g. 'I'), so try a one pixel shift too.
    let decode = |shift: i64| {
        let grid: Vec<Vec<bool>> = (0..6)
            .map(|dy| {
                (min_x - shift..=max_x)
                    .map(|x| panels.get(&(x, min_y + dy)) == Some(&1))
                    .collect()
            })
            .collect();
        ocr(&grid)
    };
    let text = decode(0);
    if text.contains('?') {
        decode(1)
    } else {
        text
    }
}
