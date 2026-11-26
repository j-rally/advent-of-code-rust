//! # Day 3: Toboggan Trajectory
//!
//! Walk each slope over the grid, wrapping the column index modulo the row width.
fn trees(grid: &[&[u8]], right: usize, down: usize) -> usize {
    grid.iter()
        .step_by(down)
        .enumerate()
        .filter(|(i, row)| row[(i * right) % row.len()] == b'#')
        .count()
}

fn read_input(input: &str) -> Vec<&[u8]> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::as_bytes)
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    trees(&read_input(input), 3, 1)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let grid = read_input(input);
    [(1, 1), (3, 1), (5, 1), (7, 1), (1, 2)]
        .iter()
        .map(|&(r, d)| trees(&grid, r, d))
        .product::<usize>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "..##.......
#...#...#..
.#....#..#.
..#.#...#.#
.#...##..#.
..#.##.....
.#.#.#....#
.#........#
#.##...#...
#...##....#
.#..#...#.#
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "7");
        assert_eq!(part2(EXAMPLE).to_string(), "336");
    }
}
