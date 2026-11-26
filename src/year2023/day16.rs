//! # Day 16: The Floor Will Be Lava
//!
//! Follow every beam with a work stack, remembering which directions already passed through each
//! tile so loops end. Part 2 tries every edge tile as the entry point.
use crate::util::grid::Grid;
use crate::util::point::{DOWN, LEFT, ORTHOGONAL, Point, RIGHT, UP};

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

pub fn part1(grid: &Grid<u8>) -> usize {
    amount_energized(grid, Point::new(0, 0), RIGHT)
}

pub fn part2(grid: &Grid<u8>) -> usize {
    let (w, h) = (grid.width, grid.height);
    let rows = (0..h).flat_map(|y| {
        [
            (Point::new(0, y), RIGHT),
            (Point::new(w - 1, y), LEFT),
        ]
    });
    let cols = (0..w).flat_map(|x| {
        [
            (Point::new(x, 0), DOWN),
            (Point::new(x, h - 1), UP),
        ]
    });
    rows.chain(cols)
        .map(|(start, dir)| amount_energized(grid, start, dir))
        .max()
        .unwrap()
}

/// Counts the tiles a beam entering at `start`, moving in `dir`, passes through.
fn amount_energized(grid: &Grid<u8>, start: Point, dir: Point) -> usize {
    // One bit per direction a beam has already travelled through each tile.
    let mut seen = grid.same_size_with(0u8);
    let mut stack = vec![(start, dir)];
    while let Some((pos, dir)) = stack.pop() {
        let Some(&tile) = grid.get(pos) else {
            continue;
        };
        let bit = 1 << ORTHOGONAL.iter().position(|&d| d == dir).unwrap();
        if seen[pos] & bit != 0 {
            continue;
        }
        seen[pos] |= bit;

        match tile {
            b'.' => stack.push((pos + dir, dir)),
            b'\\' => {
                let next = Point::new(dir.y, dir.x);
                stack.push((pos + next, next));
            }
            b'/' => {
                let next = Point::new(-dir.y, -dir.x);
                stack.push((pos + next, next));
            }
            b'-' if dir.y != 0 => {
                stack.push((pos + LEFT, LEFT));
                stack.push((pos + RIGHT, RIGHT));
            }
            b'|' if dir.x != 0 => {
                stack.push((pos + UP, UP));
                stack.push((pos + DOWN, DOWN));
            }
            b'-' | b'|' => stack.push((pos + dir, dir)),
            other => panic!("{} not mapped", other as char),
        }
    }
    seen.cells.iter().filter(|&&bits| bits != 0).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r".|...\....
|.-.\.....
.....|-...
........|.
..........
.........\
..../.\\..
.-.-/..|..
.|....-|.\
..//.|....";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 46);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 51);
    }
}
