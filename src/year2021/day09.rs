//! # Day 9: Smoke Basin
//!
//! Low points are cells lower than all orthogonal neighbours. Basins are the connected regions
//! of non-9 cells, found with an iterative flood fill.

use crate::util::grid::Grid;

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

pub fn part1(grid: &Grid<u8>) -> impl std::fmt::Display + use<> {
    grid.points()
        .filter(|&p| {
            p.neighbors()
                .all(|n| grid.get(n).is_none_or(|&h| h > grid[p]))
        })
        .map(|p| (grid[p] - b'0') as u32 + 1)
        .sum::<u32>()
}

pub fn part2(grid: &Grid<u8>) -> impl std::fmt::Display + use<> {
    let mut grid = grid.clone();
    let mut sizes = Vec::new();
    let mut stack = Vec::new();
    for start in grid.points() {
        if grid[start] == b'9' {
            continue;
        }
        grid[start] = b'9';
        stack.push(start);
        let mut size = 0;
        while let Some(p) = stack.pop() {
            size += 1;
            for n in p.neighbors() {
                if let Some(h) = grid.get_mut(n)
                    && *h != b'9'
                {
                    *h = b'9';
                    stack.push(n);
                }
            }
        }
        sizes.push(size);
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    sizes.iter().take(3).product::<u64>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "2199943210\n3987894921\n9856789892\n8767896789\n9899965678\n";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "15");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "1134");
    }
}
