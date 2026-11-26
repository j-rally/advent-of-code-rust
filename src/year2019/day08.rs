//! # Day 8: Space Image Format
//!
//! Splits the digits into 25x6 layers; part 2 composites the first non-transparent pixel
//! and decodes the result with a small OCR for the 4x6 AoC letter font (also used by day 11).

const WIDTH: usize = 25;
const HEIGHT: usize = 6;

/// Glyphs of the AoC font, 6 rows of 4 pixels each, concatenated row by row.
const FONT: [(char, &str); 19] = [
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
    ('X', "#..##..#.##..##.#..##..#"),
];

/// Decode letters from a 6 row pixel grid where each glyph occupies a 5 column cell
/// (4 pixel glyph plus spacer), starting at column 0. Unknown glyphs become `?`.
pub fn ocr(grid: &[Vec<bool>]) -> String {
    let width = grid.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut result = String::new();
    let mut x = 0;
    while x < width {
        let mut key = String::new();
        for row in grid.iter().take(6) {
            for dx in 0..4 {
                let lit = row.get(x + dx).copied().unwrap_or(false);
                key.push(if lit { '#' } else { '.' });
            }
        }
        if key.contains('#') {
            let c = FONT
                .iter()
                .find(|(_, g)| *g == key)
                .map(|&(c, _)| c)
                .unwrap_or('?');
            result.push(c);
        }
        x += 5;
    }
    result
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let layer = input
        .trim()
        .as_bytes()
        .chunks(WIDTH * HEIGHT)
        .min_by_key(|l| l.iter().filter(|&&b| b == b'0').count())
        .unwrap();
    let count = |d| layer.iter().filter(|&&b| b == d).count();
    count(b'1') * count(b'2')
}

/// Composite all layers; `true` means a white pixel.
pub fn render(input: &str, width: usize, height: usize) -> Vec<Vec<bool>> {
    let data = input.trim().as_bytes();
    let size = width * height;
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| {
                    let i = y * width + x;
                    data.chunks(size).map(|l| l[i]).find(|&b| b != b'2') == Some(b'1')
                })
                .collect()
        })
        .collect()
}

pub fn part2(input: &str) -> String {
    ocr(&render(input, WIDTH, HEIGHT))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let img = render("0222112222120000", 2, 2);
        assert_eq!(img, vec![vec![false, true], vec![true, false]]);
    }

    #[test]
    fn font() {
        let rows = [
            "#..#.####.",
            "#..#.#....",
            "####.###..",
            "#..#.#....",
            "#..#.#....",
            "#..#.####.",
        ];
        let grid: Vec<Vec<bool>> = rows
            .iter()
            .map(|r| r.bytes().map(|b| b == b'#').collect())
            .collect();
        assert_eq!(ocr(&grid), "HE");
    }
}
