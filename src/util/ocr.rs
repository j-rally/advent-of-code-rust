//! Reads the block-letter answers some puzzles draw (e.g. 2016 day 8, 2018 day 10, 2019 day 8,
//! 2021 day 13, 2022 day 10).
//!
//! Letters are split on blank columns and each one is compared, trimmed to its lit pixels, with
//! the 6-row font most puzzles use or the 10-row font from 2018 day 10. Unknown glyphs become `?`.

const SMALL: &[(char, [&str; 6])] = &[
    ('A', [".##.", "#..#", "#..#", "####", "#..#", "#..#"]),
    ('B', ["###.", "#..#", "###.", "#..#", "#..#", "###."]),
    ('C', [".##.", "#..#", "#...", "#...", "#..#", ".##."]),
    ('E', ["####", "#...", "###.", "#...", "#...", "####"]),
    ('F', ["####", "#...", "###.", "#...", "#...", "#..."]),
    ('G', [".##.", "#..#", "#...", "#.##", "#..#", ".###"]),
    ('H', ["#..#", "#..#", "####", "#..#", "#..#", "#..#"]),
    ('I', [".###", "..#.", "..#.", "..#.", "..#.", ".###"]),
    ('J', ["..##", "...#", "...#", "...#", "#..#", ".##."]),
    ('K', ["#..#", "#.#.", "##..", "#.#.", "#.#.", "#..#"]),
    ('L', ["#...", "#...", "#...", "#...", "#...", "####"]),
    ('O', [".##.", "#..#", "#..#", "#..#", "#..#", ".##."]),
    ('P', ["###.", "#..#", "#..#", "###.", "#...", "#..."]),
    ('R', ["###.", "#..#", "#..#", "###.", "#.#.", "#..#"]),
    ('S', [".###", "#...", "#...", ".##.", "...#", "###."]),
    ('U', ["#..#", "#..#", "#..#", "#..#", "#..#", ".##."]),
    ('X', ["#..#", "#..#", ".##.", ".##.", "#..#", "#..#"]),
    ('Y', ["#...", "#...", ".#.#", "..#.", "..#.", "..#."]),
    ('Z', ["####", "...#", "..#.", ".#..", "#...", "####"]),
    // 2016 day 8 draws a wider Y.
    ('Y', ["#...#", "#...#", ".#.#.", "..#..", "..#..", "..#.."]),
];

const LARGE: &[(char, [&str; 10])] = &[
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

/// Recognises the letters drawn by `rows` (`true` = lit). Blank rows and columns around the text
/// are ignored.
pub fn recognize(rows: &[Vec<bool>]) -> String {
    let lit: Vec<(usize, usize)> = rows
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &b)| b)
                .map(move |(x, _)| (x, y))
        })
        .collect();
    recognize_points(lit.iter().map(|&(x, y)| (x as i64, y as i64)))
}

/// Like [`recognize`], but from the coordinates of the lit pixels.
pub fn recognize_points(points: impl IntoIterator<Item = (i64, i64)>) -> String {
    let points: Vec<(i64, i64)> = points.into_iter().collect();
    let Some(min_x) = points.iter().map(|p| p.0).min() else {
        return String::new();
    };
    let min_y = points.iter().map(|p| p.1).min().unwrap();
    let width = (points.iter().map(|p| p.0).max().unwrap() - min_x + 1) as usize;
    let height = (points.iter().map(|p| p.1).max().unwrap() - min_y + 1) as usize;
    let mut grid = vec![vec![false; width]; height];
    for (x, y) in points {
        grid[(y - min_y) as usize][(x - min_x) as usize] = true;
    }

    let blank = |x: usize| grid.iter().all(|row| !row[x]);
    let mut letters = String::new();
    let mut x = 0;
    while x < width {
        if blank(x) {
            x += 1;
            continue;
        }
        let start = x;
        while x < width && !blank(x) {
            x += 1;
        }
        let glyph: Vec<String> = grid
            .iter()
            .map(|row| {
                row[start..x]
                    .iter()
                    .map(|&b| if b { '#' } else { '.' })
                    .collect()
            })
            .collect();
        letters.push(lookup(&glyph));
    }
    letters
}

fn lookup(glyph: &[String]) -> char {
    let matches = |pattern: &[&str]| trim(pattern) == trim(glyph);
    match glyph.len() {
        6 => SMALL
            .iter()
            .find(|(_, p)| matches(p))
            .map_or('?', |(c, _)| *c),
        10 => LARGE
            .iter()
            .find(|(_, p)| matches(p))
            .map_or('?', |(c, _)| *c),
        _ => '?',
    }
}

/// Drops blank columns on either side so glyphs of different padding compare equal.
fn trim<S: AsRef<str>>(rows: &[S]) -> Vec<String> {
    let lit = |x: usize| {
        rows.iter()
            .any(|r| r.as_ref().as_bytes().get(x) == Some(&b'#'))
    };
    let width = rows.iter().map(|r| r.as_ref().len()).max().unwrap_or(0);
    let (Some(lo), Some(hi)) = ((0..width).find(|&x| lit(x)), (0..width).rfind(|&x| lit(x))) else {
        return Vec::new();
    };
    rows.iter()
        .map(|r| {
            let r = r.as_ref();
            (lo..=hi)
                .map(|x| {
                    if r.as_bytes().get(x) == Some(&b'#') {
                        '#'
                    } else {
                        '.'
                    }
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn draw<const N: usize>(font: &[(char, [&str; N])], text: &str, gap: usize) -> Vec<Vec<bool>> {
        let mut rows = vec![Vec::new(); N];
        for c in text.chars() {
            let (_, glyph) = font.iter().find(|(g, _)| *g == c).unwrap();
            let width = glyph.iter().map(|r| r.len()).max().unwrap();
            for (row, pattern) in rows.iter_mut().zip(glyph) {
                row.extend((0..width).map(|x| pattern.as_bytes().get(x) == Some(&b'#')));
                row.extend(std::iter::repeat_n(false, gap));
            }
        }
        rows
    }

    #[test]
    fn every_small_letter_round_trips() {
        let all: String = SMALL.iter().map(|(c, _)| *c).collect();
        assert_eq!(recognize(&draw(SMALL, &all, 1)), all);
    }

    #[test]
    fn every_large_letter_round_trips() {
        let all: String = LARGE.iter().map(|(c, _)| *c).collect();
        assert_eq!(recognize(&draw(LARGE, &all, 2)), all);
    }
}
