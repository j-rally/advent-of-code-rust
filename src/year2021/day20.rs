//! # Day 20: Trench Map
//!
//! The image grows by one pixel per side each step. The infinite background is uniform, so it is
//! tracked as a single bit that flips if the algorithm maps 0 to lit.

fn enhance(input: &str, steps: usize) -> usize {
    let mut lines = input.lines().map(str::trim).filter(|l| !l.is_empty());
    let algo: Vec<bool> = lines.next().unwrap().bytes().map(|b| b == b'#').collect();
    let mut image: Vec<Vec<bool>> = lines
        .map(|l| l.bytes().map(|b| b == b'#').collect())
        .collect();
    let mut background = false;

    for _ in 0..steps {
        let (h, w) = (image.len() as i32, image[0].len() as i32);
        let get = |x: i32, y: i32| {
            if x < 0 || y < 0 || x >= w || y >= h {
                background
            } else {
                image[y as usize][x as usize]
            }
        };
        let next: Vec<Vec<bool>> = (-1..h + 1)
            .map(|y| {
                (-1..w + 1)
                    .map(|x| {
                        let mut idx = 0;
                        for dy in -1..=1 {
                            for dx in -1..=1 {
                                idx = idx << 1 | get(x + dx, y + dy) as usize;
                            }
                        }
                        algo[idx]
                    })
                    .collect()
            })
            .collect();
        image = next;
        background = algo[if background { 511 } else { 0 }];
    }
    image.iter().flatten().filter(|&&b| b).count()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    enhance(input, 2)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    enhance(input, 50)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "..#.#..#####.#.#.#.###.##.....###.##.#..###.####..#####..#....#..#..##..###..######.###...####..#..#####..##..#.#####...##.#.#..#.##..#.#......#.###.######.###.####...#.##.##..#..#..#####.....#.#....###..#.##......#.....#..#..#..##..#...##.######.####.####.#.#...#.......#..#.#.#...####.##.#......#..#...##.#.##..#...##.#.##..###.#......#.#.......#.#.#.####.###.##...#.....####.#..#..#.##.#....##..#.####....##...##..#...#......#.#.......#.......##..####..#...#.#.#...##..#.#..###..#####........#..####......#..#

#..#.
#....
##..#
..#..
..###
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "35");
        assert_eq!(part2(EXAMPLE).to_string(), "3351");
    }
}
