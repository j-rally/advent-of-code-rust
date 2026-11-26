//! # Day 10: The Stars Align
//!
//! The message appears when the points' bounding box is at its smallest height. A coarse
//! estimate from the fastest and slowest vertical movers is refined by local search; the
//! 6x10 letters are then decoded by nearest-match OCR.
use crate::util::parse::*;

type Star = [i64; 4];

fn read_input(input: &str) -> Vec<Star> {
    let nums: Vec<i64> = input.iter_signed().collect();
    nums.chunks_exact(4)
        .map(|c| [c[0], c[1], c[2], c[3]])
        .collect()
}

fn height(stars: &[Star], t: i64) -> i64 {
    let ys = stars.iter().map(|s| s[1] + s[3] * t);
    let (lo, hi) = ys.fold((i64::MAX, i64::MIN), |(lo, hi), y| (lo.min(y), hi.max(y)));
    hi - lo
}

fn solve(stars: &[Star]) -> i64 {
    let fast = stars.iter().max_by_key(|s| s[3]).unwrap();
    let slow = stars.iter().min_by_key(|s| s[3]).unwrap();
    let dv = fast[3] - slow[3];
    let mut t = if dv > 0 {
        ((slow[1] - fast[1]) / dv).max(0)
    } else {
        0
    };
    while t > 0 && height(stars, t - 1) <= height(stars, t) {
        t -= 1;
    }
    while height(stars, t + 1) < height(stars, t) {
        t += 1;
    }
    t
}

const LETTERS: [(char, [&str; 10]); 15] = [
    (
        'A',
        [
            "..##..", ".#..#.", "#....#", "#....#", "#....#", "######", "#....#", "#....#",
            "#....#", "#....#",
        ],
    ),
    (
        'B',
        [
            "#####.", "#....#", "#....#", "#....#", "#####.", "#....#", "#....#", "#....#",
            "#....#", "#####.",
        ],
    ),
    (
        'C',
        [
            ".####.", "#....#", "#.....", "#.....", "#.....", "#.....", "#.....", "#.....",
            "#....#", ".####.",
        ],
    ),
    (
        'E',
        [
            "######", "#.....", "#.....", "#.....", "#####.", "#.....", "#.....", "#.....",
            "#.....", "######",
        ],
    ),
    (
        'F',
        [
            "######", "#.....", "#.....", "#.....", "#####.", "#.....", "#.....", "#.....",
            "#.....", "#.....",
        ],
    ),
    (
        'G',
        [
            ".####.", "#....#", "#.....", "#.....", "#.....", "#..###", "#....#", "#....#",
            "#...##", ".###.#",
        ],
    ),
    (
        'H',
        [
            "#....#", "#....#", "#....#", "#....#", "######", "#....#", "#....#", "#....#",
            "#....#", "#....#",
        ],
    ),
    (
        'J',
        [
            "...###", "....#.", "....#.", "....#.", "....#.", "....#.", "....#.", "#...#.",
            "#...#.", ".###..",
        ],
    ),
    (
        'K',
        [
            "#....#", "#...#.", "#..#..", "#.#...", "##....", "##....", "#.#...", "#..#..",
            "#...#.", "#....#",
        ],
    ),
    (
        'L',
        [
            "#.....", "#.....", "#.....", "#.....", "#.....", "#.....", "#.....", "#.....",
            "#.....", "######",
        ],
    ),
    (
        'N',
        [
            "#....#", "##...#", "##...#", "#.#..#", "#.#..#", "#..#.#", "#..#.#", "#...##",
            "#...##", "#....#",
        ],
    ),
    (
        'P',
        [
            "#####.", "#....#", "#....#", "#....#", "#####.", "#.....", "#.....", "#.....",
            "#.....", "#.....",
        ],
    ),
    (
        'R',
        [
            "#####.", "#....#", "#....#", "#....#", "#####.", "#..#..", "#...#.", "#...#.",
            "#....#", "#....#",
        ],
    ),
    (
        'X',
        [
            "#....#", "#....#", ".#..#.", ".#..#.", "..##..", "..##..", ".#..#.", ".#..#.",
            "#....#", "#....#",
        ],
    ),
    (
        'Z',
        [
            "######", ".....#", ".....#", "....#.", "...#..", "..#...", ".#....", "#.....",
            "#.....", "######",
        ],
    ),
];

/// Decodes a 10-row picture made of 6-wide letters separated by 2 blank columns.
fn ocr(lit: &[(i64, i64)]) -> String {
    let x0 = lit.iter().map(|p| p.0).min().unwrap();
    let y0 = lit.iter().map(|p| p.1).min().unwrap();
    let width = (lit.iter().map(|p| p.0).max().unwrap() - x0 + 1) as usize;
    let mut glyphs = vec![[[false; 6]; 10]; width.div_ceil(8)];
    for &(x, y) in lit {
        let (x, y) = ((x - x0) as usize, (y - y0) as usize);
        if y < 10 && x % 8 < 6 {
            glyphs[x / 8][y][x % 8] = true;
        }
    }
    glyphs
        .iter()
        .map(|glyph| {
            let distance = |rows: &[&str; 10]| {
                rows.iter()
                    .zip(glyph)
                    .map(|(row, g)| {
                        row.bytes()
                            .zip(g)
                            .filter(|&(b, &g)| (b == b'#') != g)
                            .count()
                    })
                    .sum::<usize>()
            };
            LETTERS
                .iter()
                .min_by_key(|(_, rows)| distance(rows))
                .unwrap()
                .0
        })
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> String {
    let stars = read_input(input);
    let t = solve(&stars);
    let lit: Vec<(i64, i64)> = stars
        .iter()
        .map(|s| (s[0] + s[2] * t, s[1] + s[3] * t))
        .collect();
    ocr(&lit)
}

pub fn part2(input: &str) -> i64 {
    solve(&read_input(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
position=< 9,  1> velocity=< 0,  2>
position=< 7,  0> velocity=<-1,  0>
position=< 3, -2> velocity=<-1,  1>
position=< 6, 10> velocity=<-2, -1>
position=< 2, -4> velocity=< 2,  2>
position=<-6, 10> velocity=< 2, -2>
position=< 1,  8> velocity=< 1, -1>
position=< 1,  7> velocity=< 1,  0>
position=<-3, 11> velocity=< 1, -2>
position=< 7,  6> velocity=<-1, -1>
position=<-2,  3> velocity=< 1,  0>
position=<-4,  3> velocity=< 2,  0>
position=<10, -3> velocity=<-1,  1>
position=< 5, 11> velocity=< 1, -2>
position=< 4,  7> velocity=< 0, -1>
position=< 8, -2> velocity=< 0,  1>
position=<15,  0> velocity=<-2,  0>
position=< 1,  6> velocity=< 1,  0>
position=< 8,  9> velocity=< 0, -1>
position=< 3,  3> velocity=<-1,  1>
position=< 0,  5> velocity=< 0, -1>
position=<-2,  2> velocity=< 2,  0>
position=< 5, -2> velocity=< 1,  2>
position=< 1,  4> velocity=< 2,  1>
position=<-2,  7> velocity=< 2, -2>
position=< 3,  6> velocity=<-1, -1>
position=< 5,  0> velocity=< 1,  0>
position=<-6,  0> velocity=< 2,  0>
position=< 5,  9> velocity=< 1, -2>
position=<14,  7> velocity=<-2,  0>
position=<-3,  6> velocity=< 2, -1>
";

    #[test]
    fn example_time() {
        assert_eq!(part2(EXAMPLE), 3);
    }

    #[test]
    fn font_round_trip() {
        let mut lit = Vec::new();
        for (i, (_, rows)) in LETTERS.iter().enumerate() {
            for (y, row) in rows.iter().enumerate() {
                assert_eq!(row.len(), 6);
                for (x, b) in row.bytes().enumerate() {
                    if b == b'#' {
                        lit.push(((i * 8 + x) as i64, y as i64));
                    }
                }
            }
        }
        let expected: String = LETTERS.iter().map(|l| l.0).collect();
        assert_eq!(ocr(&lit), expected);
    }
}
