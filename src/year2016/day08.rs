//! # Day 8: Two-Factor Authentication
//!
//! Simulate the 50x6 screen directly. Part 2 reads the lit pixels with a
//! small OCR over 5-column letter cells using the standard AoC font.

const W: usize = 50;
const H: usize = 6;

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

const FONT: &[(char, [&str; 6])] = &[
    ('A', [".##.", "#..#", "#..#", "####", "#..#", "#..#"]),
    ('B', ["###.", "#..#", "###.", "#..#", "#..#", "###."]),
    ('C', [".##.", "#..#", "#...", "#...", "#..#", ".##."]),
    ('E', ["####", "#...", "###.", "#...", "#...", "####"]),
    ('F', ["####", "#...", "###.", "#...", "#...", "#..."]),
    ('G', [".##.", "#..#", "#...", "#.##", "#..#", ".###"]),
    ('H', ["#..#", "#..#", "####", "#..#", "#..#", "#..#"]),
    ('I', [".###", "..#.", "..#.", "..#.", "..#.", ".###"]),
    ('I', ["###", ".#.", ".#.", ".#.", ".#.", "###"]),
    ('J', ["..##", "...#", "...#", "...#", "#..#", ".##."]),
    ('K', ["#..#", "#.#.", "##..", "#.#.", "#.#.", "#..#"]),
    ('L', ["#...", "#...", "#...", "#...", "#...", "####"]),
    ('O', [".##.", "#..#", "#..#", "#..#", "#..#", ".##."]),
    ('P', ["###.", "#..#", "#..#", "###.", "#...", "#..."]),
    ('R', ["###.", "#..#", "#..#", "###.", "#.#.", "#..#"]),
    ('S', [".###", "#...", "#...", ".##.", "...#", "###."]),
    ('U', ["#..#", "#..#", "#..#", "#..#", "#..#", ".##."]),
    ('Y', ["#...#", "#...#", ".#.#.", "..#..", "..#..", "..#.."]),
    ('Z', ["####", "...#", "..#.", ".#..", "#...", "####"]),
];

/// Reads letters drawn in 5-column cells; unknown glyphs become `?`.
pub(crate) fn ocr(g: &[Vec<bool>]) -> String {
    let width = g[0].len();
    (0..width / 5)
        .map(|cell| {
            let x0 = cell * 5;
            FONT.iter()
                .find(|(_, rows)| {
                    rows.iter().zip(g).all(|(pat, row)| {
                        let pat = pat.as_bytes();
                        (0..5).all(|dx| (pat.get(dx) == Some(&b'#')) == row[x0 + dx])
                    })
                })
                .map_or('?', |(c, _)| *c)
        })
        .collect()
}

fn render(g: &[Vec<bool>]) -> Vec<String> {
    g.iter()
        .map(|r| r.iter().map(|&b| if b { '#' } else { '.' }).collect())
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    screen(input, W, H).iter().flatten().filter(|&&b| b).count()
}

pub fn part2(input: &str) -> String {
    let g = screen(input, W, H);
    let text = ocr(&g);
    if text.contains('?') {
        // Fall back to the raw picture so an unknown glyph is still readable.
        return format!("{text}\n{}", render(&g).join("\n"));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let ex = "rect 3x2\nrotate column x=1 by 1\nrotate row y=0 by 4\nrotate column x=1 by 1\n";
        let g = screen(ex, 7, 3);
        assert_eq!(render(&g), [".#..#.#", "#.#....", ".#....."]);
        assert_eq!(g.iter().flatten().filter(|&&b| b).count(), 6);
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
