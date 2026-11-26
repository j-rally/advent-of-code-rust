//! # Day 17: Set and Forget
//!
//! Part 1 finds scaffold intersections in the camera image. Part 2 traces the full path
//! greedily (turn, then go straight as far as possible) and searches for a split into
//! three movement functions A/B/C of at most 20 characters each.
use crate::util::grid::Grid;
use crate::util::point::Point;
use crate::year2019::intcode::{self, IntCode};

/// The ASCII program and the camera image it draws on start-up.
pub struct Scaffold {
    code: Vec<i64>,
    view: Grid<u8>,
}

pub fn parse(input: &str) -> Scaffold {
    let code = intcode::parse(input);
    let out = IntCode::from_code(&code).run_all();
    let text: String = out.iter().map(|&c| c as u8 as char).collect();
    Scaffold {
        code,
        view: Grid::parse(&text),
    }
}

fn is_scaffold(grid: &Grid<u8>, p: Point) -> bool {
    grid.get(p) == Some(&b'#')
}

fn alignment(grid: &Grid<u8>) -> i64 {
    grid.points()
        .filter(|&p| is_scaffold(grid, p) && p.neighbors().all(|n| is_scaffold(grid, n)))
        .map(|p| p.x * p.y)
        .sum()
}

pub fn part1(scaffold: &Scaffold) -> i64 {
    alignment(&scaffold.view)
}

fn path(grid: &Grid<u8>) -> Vec<String> {
    let (mut position, mut direction) = grid
        .points()
        .find_map(|p| Point::from_direction(grid[p]).map(|d| (p, d)))
        .unwrap();
    let mut tokens = Vec::new();
    loop {
        let (turn, next) = if is_scaffold(grid, position + direction.counter_clockwise()) {
            ('L', direction.counter_clockwise())
        } else if is_scaffold(grid, position + direction.clockwise()) {
            ('R', direction.clockwise())
        } else {
            return tokens;
        };
        direction = next;
        let mut n = 0;
        while is_scaffold(grid, position + direction) {
            position += direction;
            n += 1;
        }
        tokens.push(format!("{turn},{n}"));
    }
}

fn compress(
    tokens: &[String],
    i: usize,
    funcs: &mut Vec<Vec<String>>,
    main: &mut Vec<usize>,
) -> bool {
    if i == tokens.len() {
        return true;
    }
    if main.len() == 10 {
        return false;
    }
    for f in 0..funcs.len() {
        let len = funcs[f].len();
        if tokens[i..].starts_with(&funcs[f]) {
            main.push(f);
            if compress(tokens, i + len, funcs, main) {
                return true;
            }
            main.pop();
        }
    }
    if funcs.len() < 3 {
        for end in i + 1..=tokens.len() {
            let body = tokens[i..end].to_vec();
            if body.join(",").len() > 20 {
                break;
            }
            funcs.push(body);
            main.push(funcs.len() - 1);
            if compress(tokens, end, funcs, main) {
                return true;
            }
            main.pop();
            funcs.pop();
        }
    }
    false
}

pub fn part2(scaffold: &Scaffold) -> i64 {
    let tokens = path(&scaffold.view);
    let mut funcs = Vec::new();
    let mut main = Vec::new();
    assert!(compress(&tokens, 0, &mut funcs, &mut main));
    funcs.resize(3, vec!["L,0".to_owned()]);
    let mut vm = IntCode::from_code(&scaffold.code);
    vm.write(0, 2);
    let routine: Vec<String> = main
        .iter()
        .map(|&f| ((b'A' + f as u8) as char).to_string())
        .collect();
    vm.input_ascii(&format!("{}\n", routine.join(",")));
    for f in &funcs {
        vm.input_ascii(&format!("{}\n", f.join(",")));
    }
    vm.input_ascii("n\n");
    *vm.run_all().last().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let grid = Grid::parse(
            "..#..........
..#..........
#######...###
#.#...#...#.#
#############
..#...#...#..
..#####...^..",
        );
        assert_eq!(alignment(&grid), 76);
    }
}
