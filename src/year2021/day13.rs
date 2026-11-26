//! # Day 13: Transparent Origami
//!
//! Folding along `f` maps a coordinate `c > f` to `2f - c`. After all folds the dots spell
//! letters in the 6-row AoC font, read with the shared OCR helper.

use crate::util::ocr::recognize_points;
use rustc_hash::FxHashSet;

type Dots = FxHashSet<(u32, u32)>;

pub struct Origami {
    dots: Dots,
    /// `(along x?, coordinate)` for each fold.
    folds: Vec<(bool, u32)>,
}

pub fn parse(input: &str) -> Origami {
    let mut dots = Dots::default();
    let mut folds = Vec::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(rest) = line.strip_prefix("fold along ") {
            let (axis, v) = rest.split_once('=').unwrap();
            folds.push((axis == "x", v.parse().unwrap()));
        } else {
            let (x, y) = line.split_once(',').unwrap();
            dots.insert((x.parse().unwrap(), y.parse().unwrap()));
        }
    }
    Origami { dots, folds }
}

fn fold(dots: &Dots, (along_x, f): (bool, u32)) -> Dots {
    dots.iter()
        .map(|&(x, y)| {
            if along_x && x > f {
                (2 * f - x, y)
            } else if !along_x && y > f {
                (x, 2 * f - y)
            } else {
                (x, y)
            }
        })
        .collect()
}

fn ocr(dots: &Dots) -> String {
    recognize_points(dots.iter().map(|&(x, y)| (x as i64, y as i64)))
}

pub fn part1(input: &Origami) -> impl std::fmt::Display + use<> {
    fold(&input.dots, input.folds[0]).len()
}

pub fn part2(input: &Origami) -> impl std::fmt::Display + use<> {
    let dots = input
        .folds
        .iter()
        .fold(input.dots.clone(), |dots, &f| fold(&dots, f));
    ocr(&dots)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "6,10
0,14
9,10
0,3
10,4
4,11
6,0
6,12
4,1
0,13
10,12
3,4
3,0
8,4
1,10
2,14
8,10
9,0

fold along y=7
fold along x=5
";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "17");
        // The example folds into a 5x5 square, which is not a letter.
        let Origami { dots, folds } = parse(EXAMPLE);
        let dots = folds.into_iter().fold(dots, |dots, f| fold(&dots, f));
        assert_eq!(dots.len(), 16);
    }

    #[test]
    fn letters() {
        let art = "\
#..#.####.###..####
#..#....#.#..#.#...
####...#..###..###.
#..#..#...#..#.#...
#..#.#....#..#.#...
#..#.####.###..#...";
        let mut dots = Dots::default();
        for (y, row) in art.lines().enumerate() {
            for (x, c) in row.chars().enumerate() {
                if c == '#' {
                    dots.insert((x as u32, y as u32));
                }
            }
        }
        assert_eq!(ocr(&dots), "HZBF");
    }
}
