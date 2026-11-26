//! # Day 13: Transparent Origami
//!
//! Folding along `f` maps a coordinate `c > f` to `2f - c`. After all folds the dots spell
//! letters in the 4x6 AoC font, decoded by matching each 5-column cell against known glyphs.

use rustc_hash::FxHashSet;

type Dots = FxHashSet<(u32, u32)>;

fn read_input(input: &str) -> (Dots, Vec<(bool, u32)>) {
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
    (dots, folds)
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

const GLYPHS: [(char, &str); 18] = [
    ('A', ".##.#..##..######..##..#"),
    ('B', "###.#..####.#..##..####."),
    ('C', ".##.#..##...#...#..#.##."),
    ('E', "#####...###.#...#...####"),
    ('F', "#####...###.#...#...#..."),
    ('G', ".##.#..##...#.###..#.###"),
    ('H', "#..##..######..##..##..#"),
    ('I', ".###..#...#...#...#..###"),
    ('J', "..##...#...#...##..#.##."),
    ('K', "#..##.#.##..#.#.#.#.#..#"),
    ('L', "#...#...#...#...#...####"),
    ('O', ".##.#..##..##..##..#.##."),
    ('P', "###.#..##..####.#...#..."),
    ('R', "###.#..##..####.#.#.#..#"),
    ('S', ".####...#....##....####."),
    ('U', "#..##..##..##..##..#.##."),
    ('Y', "#...#....#.#..#...#...#."),
    ('Z', "####...#..#..#..#...####"),
];

fn ocr(dots: &Dots) -> String {
    let width = dots.iter().map(|d| d.0).max().unwrap_or(0) + 1;
    (0..width.div_ceil(5))
        .map(|i| {
            let mut pattern = String::new();
            for y in 0..6 {
                for x in 0..4 {
                    pattern.push(if dots.contains(&(i * 5 + x, y)) {
                        '#'
                    } else {
                        '.'
                    });
                }
            }
            GLYPHS
                .iter()
                .find(|(_, g)| *g == pattern)
                .map_or('?', |&(c, _)| c)
        })
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let (dots, folds) = read_input(input);
    fold(&dots, folds[0]).len()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let (mut dots, folds) = read_input(input);
    for f in folds {
        dots = fold(&dots, f);
    }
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
        assert_eq!(part1(EXAMPLE).to_string(), "17");
        // The example folds into a 5x5 square, which is not a letter.
        let (mut dots, folds) = read_input(EXAMPLE);
        for f in folds {
            dots = fold(&dots, f);
        }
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
