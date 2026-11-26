//! # Day 11: Cosmic Expansion
//!
//! Record the galaxies and which rows and columns contain one. The distance between two galaxies
//! is their Manhattan distance plus `spacing` for every empty row or column crossed.
use std::collections::HashSet;

pub struct Image {
    galaxies: Vec<(usize, usize)>,
    row_has_galaxy: HashSet<usize>,
    col_has_galaxy: HashSet<usize>,
}

pub fn parse(input: &str) -> Image {
    let galaxies: Vec<_> = input
        .lines()
        .enumerate()
        .flat_map(|(y, l)| {
            l.bytes()
                .enumerate()
                .filter(|&(_, c)| c == b'#')
                .map(move |(x, _)| (x, y))
        })
        .collect();
    Image {
        row_has_galaxy: galaxies.iter().map(|g| g.1).collect(),
        col_has_galaxy: galaxies.iter().map(|g| g.0).collect(),
        galaxies,
    }
}

pub fn part1(image: &Image) -> usize {
    solve(image, 1)
}

pub fn part2(image: &Image) -> usize {
    solve(image, 1_000_000 - 1)
}

fn solve(image: &Image, spacing: usize) -> usize {
    let galaxies = &image.galaxies;
    (0..galaxies.len())
        .flat_map(|i| (i + 1..galaxies.len()).map(move |j| (i, j)))
        .map(|(i, j)| {
            distance(
                &galaxies[i],
                &galaxies[j],
                &image.row_has_galaxy,
                &image.col_has_galaxy,
                spacing,
            )
        })
        .sum()
}

fn distance(
    one: &(usize, usize),
    two: &(usize, usize),
    row_has_galaxy: &HashSet<usize>,
    col_has_galaxy: &HashSet<usize>,
    spacing: usize,
) -> usize {
    let rows = one.1.min(two.1)..=two.1.max(one.1);
    let rows_augment = rows.filter(|r| !row_has_galaxy.contains(r)).count() * spacing;
    let cols = one.0.min(two.0)..=two.0.max(one.0);
    let cols_augment = cols.filter(|c| !col_has_galaxy.contains(c)).count() * spacing;
    one.0.abs_diff(two.0) + one.1.abs_diff(two.1) + rows_augment + cols_augment
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "...#......
.......#..
#.........
..........
......#...
.#........
.........#
..........
.......#..
#...#.....";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 374);
    }

    #[test]
    fn test_distance() {
        let row_has_g = HashSet::from([2, 5, 4, 6, 1, 9, 8, 0]);
        let col_has_g = HashSet::from([3, 0, 6, 1, 9, 7, 4]);
        let d = distance(&(3, 0), &(7, 8), &row_has_g, &col_has_g, 1);
        assert_eq!(d, 15);
    }

    #[test]
    fn test_part2_factor_10() {
        assert_eq!(solve(&parse(EXAMPLE), 9), 1030);
    }

    #[test]
    fn test_part2_factor_100() {
        assert_eq!(solve(&parse(EXAMPLE), 99), 8410);
    }
}
