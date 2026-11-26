//! # Day 15: Warehouse Woes
//!
//! Simulates the robot move by move. Part 1 finds the first gap past a line of boxes; part 2
//! widens the map and, for vertical pushes, collects every wide box in the pushed cone before
//! moving them all (or none, if any of them hits a wall).
use crate::util::grid::Grid;
use crate::util::point::{LEFT, Point, RIGHT};
use std::collections::VecDeque;

/// The warehouse map and the robot's moves.
pub struct Warehouse {
    grid: Grid<u8>,
    moves: Vec<Point>,
}

pub fn parse(input: &str) -> Warehouse {
    let (top, bottom) = input.split_once("\n\n").unwrap();
    let moves = bottom.bytes().filter_map(Point::from_direction).collect();
    Warehouse {
        grid: Grid::parse(top),
        moves,
    }
}

pub fn part1(warehouse: &Warehouse) -> i64 {
    let mut grid = warehouse.grid.clone();
    for &dir in &warehouse.moves {
        move_robot(&mut grid, dir);
    }
    gps_sum(&grid, b'O')
}

pub fn part2(warehouse: &Warehouse) -> i64 {
    let mut grid = widen(&warehouse.grid);
    for &dir in &warehouse.moves {
        move_wide_robot(&mut grid, dir);
    }
    gps_sum(&grid, b'[')
}

fn gps_sum(grid: &Grid<u8>, box_char: u8) -> i64 {
    grid.points()
        .filter(|&p| grid[p] == box_char)
        .map(|p| p.x + 100 * p.y)
        .sum()
}

fn robot_pos(grid: &Grid<u8>) -> Point {
    grid.find(b'@').expect("Robot not found")
}

fn move_robot(grid: &mut Grid<u8>, dir: Point) {
    let p = robot_pos(grid);
    if grid[p + dir] == b'.' {
        grid[p] = b'.';
        grid[p + dir] = b'@';
        return;
    }
    let len = length_to_push(grid, p, dir);
    if len == 0 {
        return;
    }
    for i in 2..=(len + 1) {
        grid[p + dir * i] = b'O';
    }
    grid[p] = b'.';
    grid[p + dir] = b'@';
}

/// Number of boxes in front of the robot, or 0 if they are against a wall.
fn length_to_push(grid: &Grid<u8>, p: Point, dir: Point) -> i64 {
    let mut length = 0;
    let mut next = p + dir;
    while let Some(&c) = grid.get(next) {
        if c == b'#' {
            return 0;
        }
        if c == b'.' {
            return length;
        }
        length += 1;
        next += dir;
    }
    unreachable!("Should not reach here");
}

fn widen(grid: &Grid<u8>) -> Grid<u8> {
    let cells = grid
        .cells
        .iter()
        .flat_map(|c| match c {
            b'#' => *b"##",
            b'.' => *b"..",
            b'O' => *b"[]",
            b'@' => *b"@.",
            _ => panic!("Invalid input"),
        })
        .collect();
    Grid {
        width: grid.width * 2,
        height: grid.height,
        cells,
    }
}

fn move_wide_robot(grid: &mut Grid<u8>, dir: Point) {
    let p = robot_pos(grid);
    let ahead = p + dir;
    // space available
    if grid[ahead] == b'.' {
        grid[p] = b'.';
        grid[ahead] = b'@';
        return;
    }
    if grid[ahead] == b'#' {
        return;
    }

    if dir.y == 0 {
        // Pushing a row of box halves sideways: shift everything up to the first gap.
        let mut i = 1;
        let found_empty_space_distance = loop {
            match grid[p + dir * i] {
                b'.' => break i,
                b'#' => return,
                _ => i += 1,
            }
        };
        for i in (1..=found_empty_space_distance).rev() {
            grid[p + dir * i] = grid[p + dir * (i - 1)];
        }
        grid[p] = b'.';
        return;
    }

    // Left halves of the boxes still to check, and of every box that would move.
    let mut full_l_positions = VecDeque::new();
    let mut all_positions = Vec::new();
    match grid[ahead] {
        b'[' => full_l_positions.push_back(ahead),
        b']' => full_l_positions.push_back(ahead + LEFT),
        _ => return,
    }

    let mut can_move = true;
    while let Some(b) = full_l_positions.pop_front() {
        all_positions.push(b);
        let next = b + dir;
        let (left, right) = (grid[next], grid[next + RIGHT]);
        if left == b'#' || right == b'#' {
            can_move = false;
        } else if left == b'.' && right == b'.' {
            // nothing in the way
        } else {
            if left == b'[' {
                full_l_positions.push_back(next);
            } else if left == b']' {
                full_l_positions.push_back(next + LEFT);
            }
            if right == b'[' {
                full_l_positions.push_back(next + RIGHT);
            }
        }
    }
    if can_move {
        // Move the farthest boxes first.
        all_positions.sort_by_key(|b| -b.y * dir.y);
        for b in all_positions {
            grid[b] = b'.';
            grid[b + RIGHT] = b'.';
            grid[b + dir] = b'[';
            grid[b + dir + RIGHT] = b']';
        }
        grid[p] = b'.';
        grid[ahead] = b'@';
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: &str = "\
########
#..O.O.#
##@.O..#
#...O..#
#.#.O..#
#...O..#
#......#
########

<^^>>>vv<v>>v<<";

    const LARGE: &str = "\
##########
#..O..O.O#
#......O.#
#.OO..O.O#
#..O@..O.#
#O#..O...#
#O..O..O.#
#.OO.O.OO#
#....O...#
##########

<vv>^<v^>v>^vv^v>v<>v^v<v<^vv<<<^><<><>>v<vvv<>^v^>^<<<><<v<<<v^vv^v>^
vvv<<^>^v^^><<>>><>^<<><^vv^^<>vvv<>><^^v>^>vv<>v<<<<v<^v>^<^^>>>^<v<v
><>vv>v^v^<>><>>>><^^>vv>v<^^^>>v^v^<^^>v^^>v^<^v>v<>>v^v^<v>v^^<^^vv<
<<v<^>>^^^^>>>v^<>vvv^><v<<<>^^^vv^<vvv>^>v<^^^^v<>^>vvvv><>>v^<<^^^^^
^><^><>>><>^^<<^^v>>><^<v>^<vv>>v>>>^v><>^v><<<<v>>v<v<v>vvv>^<><<>^><
^>><>^v<><^vvv<^^<><v<<<<<><^v<<<><<<^^<v<^^^><^>>^<v^><<<^>>^v<v^v<v^
>^>>^v>vv>^<<^v<>><<><<v<<v><>v<^vv<<<>^^v^>^^>>><<^v>>v^v><^^>>^<>vv^
<><^^>^^^<><vvvvv^v<v<<>^v<v>v<<^><<><<><<<^^<<<^<<>><<><^^^>^^<>^>v<>
^^>vv<^v^v<vv>^<><v<^v>^^^>>>^^vvv^>vvv<>>>^<^>>>>>^<<^v>^vvv<>^<><<v>
v^^>>><<^^<>>^v^<v^vv<>v^<<>^<^v^v><^<<<><<^<v><v<>vv>>v><v^<vv<>v^<<^";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(SMALL)), 2028);
        assert_eq!(part1(&parse(LARGE)), 10092);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(LARGE)), 9021);
    }
}
