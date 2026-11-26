//! # Day 18: Settlers of The North Pole
//!
//! Cellular automaton on a padded grid. Part 2 detects the cycle with a map of previously
//! seen states and skips ahead.
use rustc_hash::FxHashMap;

struct Area {
    cells: Vec<u8>,
    width: usize,
}

fn read_input(input: &str) -> Area {
    let lines: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let width = lines[0].len() + 2;
    let mut cells = vec![b' '; width * (lines.len() + 2)];
    for (y, line) in lines.iter().enumerate() {
        let start = (y + 1) * width + 1;
        cells[start..start + line.len()].copy_from_slice(line.as_bytes());
    }
    Area { cells, width }
}

fn step(area: &Area) -> Vec<u8> {
    let w = area.width;
    let mut next = area.cells.clone();
    for p in w + 1..area.cells.len() - w - 1 {
        let c = area.cells[p];
        if c == b' ' {
            continue;
        }
        let (mut trees, mut yards) = (0, 0);
        for n in [
            p - w - 1,
            p - w,
            p - w + 1,
            p - 1,
            p + 1,
            p + w - 1,
            p + w,
            p + w + 1,
        ] {
            match area.cells[n] {
                b'|' => trees += 1,
                b'#' => yards += 1,
                _ => {}
            }
        }
        next[p] = match c {
            b'.' if trees >= 3 => b'|',
            b'|' if yards >= 3 => b'#',
            b'#' if yards == 0 || trees == 0 => b'.',
            other => other,
        };
    }
    next
}

fn value(cells: &[u8]) -> usize {
    let trees = cells.iter().filter(|&&c| c == b'|').count();
    let yards = cells.iter().filter(|&&c| c == b'#').count();
    trees * yards
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let mut area = read_input(input);
    for _ in 0..10 {
        area.cells = step(&area);
    }
    value(&area.cells)
}

pub fn part2(input: &str) -> usize {
    const TARGET: usize = 1_000_000_000;
    let mut area = read_input(input);
    let mut seen: FxHashMap<Vec<u8>, usize> = FxHashMap::default();
    let mut history: Vec<Vec<u8>> = Vec::new();
    for minute in 0.. {
        if let Some(&start) = seen.get(&area.cells) {
            let period = minute - start;
            return value(&history[start + (TARGET - start) % period]);
        }
        if minute == TARGET {
            return value(&area.cells);
        }
        seen.insert(area.cells.clone(), minute);
        history.push(area.cells.clone());
        area.cells = step(&area);
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
.#.#...|#.
.....#|##|
.|..|...#.
..|#.....#
#.#|||#|#|
...#.||...
.|....|...
||...#|.#|
|.||||..|.
...#.|..|.
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE), 1147);
    }
}
