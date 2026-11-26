//! # Day 10: Cathode-Ray Tube
//!
//! Expand instructions into per-cycle X values; part 2 renders the 40x6 CRT and
//! decodes the letters with a lookup table for the 4x6 AoC font.

fn xs(input: &str) -> Vec<i32> {
    let mut x = 1;
    let mut v = Vec::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        v.push(x);
        if let Some(n) = line.strip_prefix("addx ") {
            v.push(x);
            x += n.parse::<i32>().unwrap();
        }
    }
    v
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let v = xs(input);
    [20, 60, 100, 140, 180, 220]
        .iter()
        .map(|&c| c as i32 * v[c - 1])
        .sum::<i32>()
}

fn render(input: &str) -> Vec<Vec<bool>> {
    let v = xs(input);
    (0..6)
        .map(|row| {
            (0..40)
                .map(|col| (v[row * 40 + col] - col as i32).abs() <= 1)
                .collect()
        })
        .collect()
}

const FONT: [(char, &str); 17] = [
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
    ('Z', "####...#..#..#..#...####"),
];

/// Decodes a 6-row screen of 4-wide letters separated by one blank column.
pub fn ocr(screen: &[Vec<bool>]) -> String {
    let width = screen[0].len();
    (0..width.div_ceil(5))
        .map(|i| {
            let glyph: String = (0..6)
                .flat_map(|r| (0..4).map(move |c| (r, i * 5 + c)))
                .map(|(r, c)| {
                    if screen[r].get(c).copied().unwrap_or(false) {
                        '#'
                    } else {
                        '.'
                    }
                })
                .collect();
            FONT.iter()
                .find(|(_, g)| *g == glyph)
                .map_or('?', |&(ch, _)| ch)
        })
        .collect()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    ocr(&render(input))
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "addx 15\naddx -11\naddx 6\naddx -3\naddx 5\naddx -1\naddx -8\naddx 13\naddx 4\nnoop\naddx -1\naddx 5\naddx -1\naddx 5\naddx -1\naddx 5\naddx -1\naddx 5\naddx -1\naddx -35\naddx 1\naddx 24\naddx -19\naddx 1\naddx 16\naddx -11\nnoop\nnoop\naddx 21\naddx -15\nnoop\nnoop\naddx -3\naddx 9\naddx 1\naddx -3\naddx 8\naddx 1\naddx 5\nnoop\nnoop\nnoop\nnoop\nnoop\naddx -36\nnoop\naddx 1\naddx 7\nnoop\nnoop\nnoop\naddx 2\naddx 6\nnoop\nnoop\nnoop\nnoop\nnoop\naddx 1\nnoop\nnoop\naddx 7\naddx 1\nnoop\naddx -13\naddx 13\naddx 7\nnoop\naddx 1\naddx -33\nnoop\nnoop\nnoop\naddx 2\nnoop\nnoop\nnoop\naddx 8\nnoop\naddx -1\naddx 2\naddx 1\nnoop\naddx 17\naddx -9\naddx 1\naddx 1\naddx -3\naddx 11\nnoop\nnoop\naddx 1\nnoop\naddx 1\nnoop\nnoop\naddx -13\naddx -19\naddx 1\naddx 3\naddx 26\naddx -30\naddx 12\naddx -1\naddx 3\naddx 1\nnoop\nnoop\nnoop\naddx -9\naddx 18\naddx 1\naddx 2\nnoop\nnoop\naddx 9\nnoop\nnoop\nnoop\naddx -1\naddx 2\naddx -37\naddx 1\naddx 3\nnoop\naddx 15\naddx -21\naddx 22\naddx -6\naddx 1\nnoop\naddx 2\naddx 1\nnoop\naddx -10\nnoop\nnoop\naddx 20\naddx 1\naddx 2\naddx 2\naddx -6\naddx -11\nnoop\nnoop\nnoop\n";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE).to_string(), "13140");
        let screen = render(EXAMPLE);
        let first: String = screen[0]
            .iter()
            .map(|&b| if b { '#' } else { '.' })
            .collect();
        assert_eq!(first, "##..##..##..##..##..##..##..##..##..##..");
    }

    #[test]
    fn ocr_font() {
        let rows = [
            "#..#.####",
            "#..#.#...",
            "####.###.",
            "#..#.#...",
            "#..#.#...",
            "#..#.####",
        ];
        let screen: Vec<Vec<bool>> = rows
            .iter()
            .map(|r| r.chars().map(|c| c == '#').collect())
            .collect();
        assert_eq!(ocr(&screen), "HE");
    }
}
