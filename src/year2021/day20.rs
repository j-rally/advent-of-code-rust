//! # Day 20: Trench Map
//!
//! The image grows by one pixel per side each step. The infinite background is uniform, so it is
//! tracked as a single bit that flips if the algorithm maps 0 to lit.

use crate::util::grid::Grid;
use crate::util::point::Point;

pub struct Input {
    algo: Vec<bool>,
    image: Grid<bool>,
}

pub fn parse(input: &str) -> Input {
    let input = input.trim_start();
    let (algo, image) = input.split_once('\n').unwrap();
    let algo = algo.trim().bytes().map(|b| b == b'#').collect();
    let image = Grid::parse(image);
    let image = Grid {
        width: image.width,
        height: image.height,
        cells: image.cells.iter().map(|&b| b == b'#').collect(),
    };
    Input { algo, image }
}

fn enhance(input: &Input, steps: usize) -> usize {
    let algo = &input.algo;
    let mut image = input.image.clone();
    let mut background = false;

    for _ in 0..steps {
        let mut next = Grid::new(image.width + 2, image.height + 2, false);
        for p in next.points() {
            let mut idx = 0;
            for dy in -2..=0 {
                for dx in -2..=0 {
                    let lit = image.get(p + Point::new(dx, dy)).copied();
                    idx = idx << 1 | lit.unwrap_or(background) as usize;
                }
            }
            next[p] = algo[idx];
        }
        image = next;
        background = algo[if background { 511 } else { 0 }];
    }
    image.cells.iter().filter(|&&b| b).count()
}

pub fn part1(input: &Input) -> impl std::fmt::Display + use<> {
    enhance(input, 2)
}

pub fn part2(input: &Input) -> impl std::fmt::Display + use<> {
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
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "35");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "3351");
    }
}
