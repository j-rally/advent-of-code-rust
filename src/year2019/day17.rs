//! # Day 17: Set and Forget
//!
//! Part 1 finds scaffold intersections in the camera image. Part 2 traces the full path
//! greedily (turn, then go straight as far as possible) and searches for a split into
//! three movement functions A/B/C of at most 20 characters each.
use crate::year2019::intcode::IntCode;

fn camera(input: &str) -> Vec<Vec<u8>> {
    let out = IntCode::new(input).run_all();
    let text: String = out.iter().map(|&c| c as u8 as char).collect();
    text.lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.as_bytes().to_vec())
        .collect()
}

fn at(grid: &[Vec<u8>], x: i64, y: i64) -> u8 {
    if x < 0 || y < 0 {
        return b'.';
    }
    grid.get(y as usize)
        .and_then(|r| r.get(x as usize))
        .copied()
        .unwrap_or(b'.')
}

pub fn alignment(grid: &[Vec<u8>]) -> i64 {
    let mut sum = 0;
    for y in 0..grid.len() as i64 {
        for x in 0..grid[y as usize].len() as i64 {
            let all = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .all(|&(dx, dy)| at(grid, x + dx, y + dy) == b'#');
            if all {
                sum += x * y;
            }
        }
    }
    sum
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i64 {
    alignment(&camera(input))
}

fn path(grid: &[Vec<u8>]) -> Vec<String> {
    let (mut x, mut y, mut dx, mut dy) = (0i64, 0i64, 0i64, 0i64);
    for (j, row) in grid.iter().enumerate() {
        for (i, &c) in row.iter().enumerate() {
            let d = match c {
                b'^' => (0, -1),
                b'v' => (0, 1),
                b'<' => (-1, 0),
                b'>' => (1, 0),
                _ => continue,
            };
            (x, y, dx, dy) = (i as i64, j as i64, d.0, d.1);
        }
    }
    let mut tokens = Vec::new();
    loop {
        let (turn, ndx, ndy) = if at(grid, x + dy, y - dx) == b'#' {
            ('L', dy, -dx)
        } else if at(grid, x - dy, y + dx) == b'#' {
            ('R', -dy, dx)
        } else {
            return tokens;
        };
        (dx, dy) = (ndx, ndy);
        let mut n = 0;
        while at(grid, x + dx, y + dy) == b'#' {
            x += dx;
            y += dy;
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

pub fn part2(input: &str) -> i64 {
    let tokens = path(&camera(input));
    let mut funcs = Vec::new();
    let mut main = Vec::new();
    assert!(compress(&tokens, 0, &mut funcs, &mut main));
    funcs.resize(3, vec!["L,0".to_owned()]);
    let mut vm = IntCode::new(input);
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
        let grid: Vec<Vec<u8>> = "..#..........
..#..........
#######...###
#.#...#...#.#
#############
..#...#...#..
..#####...^.."
            .lines()
            .map(|l| l.as_bytes().to_vec())
            .collect();
        assert_eq!(alignment(&grid), 76);
    }
}
