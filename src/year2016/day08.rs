//! # Day 8: Two-Factor Authentication
//!
//! Simulate the 50x6 screen directly. Part 2 reads the lit pixels with the
//! shared OCR, one 5-column letter cell at a time.

use crate::util::ocr::recognize;

const W: usize = 50;
const H: usize = 6;

/// The screen after every instruction; `true` is lit.
pub fn parse(input: &str) -> Vec<Vec<bool>> {
    screen(input, W, H)
}

pub fn part1(screen: &[Vec<bool>]) -> usize {
    screen.iter().flatten().filter(|&&b| b).count()
}

pub fn part2(screen: &[Vec<bool>]) -> String {
    let text = ocr(screen);
    if text.contains('?') {
        // Fall back to the raw picture so an unknown glyph is still readable.
        return format!("{text}\n{}", render(screen).join("\n"));
    }
    text
}

fn screen(input: &str, w: usize, h: usize) -> Vec<Vec<bool>> {
    let mut g = vec![vec![false; w]; h];
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let nums: Vec<usize> = line
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty())
            .map(|s| s.parse().unwrap())
            .collect();
        let (a, b) = (nums[0], nums[1]);
        if line.starts_with("rect") {
            for row in g.iter_mut().take(b) {
                row[..a].fill(true);
            }
        } else if line.starts_with("rotate row") {
            g[a].rotate_right(b % w);
        } else {
            let mut col: Vec<bool> = g.iter().map(|r| r[a]).collect();
            col.rotate_right(b % h);
            for (row, v) in g.iter_mut().zip(col) {
                row[a] = v;
            }
        }
    }
    g
}

/// Letters sit in fixed 5-column cells and may touch, so recognise each cell on its own.
fn ocr(g: &[Vec<bool>]) -> String {
    (0..g[0].len() / 5)
        .map(|cell| {
            let rows: Vec<Vec<bool>> = g
                .iter()
                .map(|r| r[cell * 5..cell * 5 + 5].to_vec())
                .collect();
            recognize(&rows)
        })
        .collect()
}

fn render(g: &[Vec<bool>]) -> Vec<String> {
    g.iter()
        .map(|r| r.iter().map(|&b| if b { '#' } else { '.' }).collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let ex = "rect 3x2\nrotate column x=1 by 1\nrotate row y=0 by 4\nrotate column x=1 by 1\n";
        let g = screen(ex, 7, 3);
        assert_eq!(render(&g), [".#..#.#", "#.#....", ".#....."]);
        assert_eq!(part1(&g), 6);
    }

    #[test]
    fn font() {
        let rows = [
            ".##..###..",
            "#..#.#..#.",
            "#..#.###..",
            "####.#..#.",
            "#..#.#..#.",
            "#..#.###..",
        ];
        let g: Vec<Vec<bool>> = rows
            .iter()
            .map(|r| r.bytes().map(|b| b == b'#').collect())
            .collect();
        assert_eq!(ocr(&g), "AB");
    }
}
