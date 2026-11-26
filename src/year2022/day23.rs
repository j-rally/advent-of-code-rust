//! # Day 23: Unstable Diffusion
//!
//! Dense grid with a wide margin. Each round collects proposals into a per-cell
//! counter, then moves the elves whose target was proposed exactly once.

const SIZE: usize = 512;
const OFFSET: usize = 200;

fn read_input(input: &str) -> Vec<usize> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .enumerate()
        .flat_map(|(r, l)| {
            l.bytes()
                .enumerate()
                .filter(|&(_, b)| b == b'#')
                .map(move |(c, _)| (r + OFFSET) * SIZE + c + OFFSET)
        })
        .collect()
}

/// Runs rounds until none moves or `limit` is reached; returns (rounds run, elves).
fn run(input: &str, limit: usize) -> (usize, Vec<usize>) {
    let mut elves = read_input(input);
    let mut grid = vec![false; SIZE * SIZE];
    let mut proposals = vec![0u8; SIZE * SIZE];
    for &e in &elves {
        grid[e] = true;
    }
    let w = SIZE as isize;
    let (n, s, e, west) = (-w, w, 1, -1);
    // Check offsets and move offset per direction: N, S, W, E.
    let dirs: [([isize; 3], isize); 4] = [
        ([n - 1, n, n + 1], n),
        ([s - 1, s, s + 1], s),
        ([n + west, west, s + west], west),
        ([n + e, e, s + e], e),
    ];
    let around = [n - 1, n, n + 1, -1, 1, s - 1, s, s + 1];
    let mut targets = vec![None; elves.len()];
    for round in 0..limit {
        for (i, &p) in elves.iter().enumerate() {
            targets[i] = None;
            if around.iter().all(|&o| !grid[(p as isize + o) as usize]) {
                continue;
            }
            for k in 0..4 {
                let (checks, mv) = dirs[(round + k) % 4];
                if checks.iter().all(|&o| !grid[(p as isize + o) as usize]) {
                    let t = (p as isize + mv) as usize;
                    targets[i] = Some(t);
                    proposals[t] += 1;
                    break;
                }
            }
        }
        let mut moved = false;
        for (i, p) in elves.iter_mut().enumerate() {
            if let Some(t) = targets[i] {
                if proposals[t] == 1 {
                    grid[*p] = false;
                    grid[t] = true;
                    *p = t;
                    moved = true;
                }
            }
        }
        for t in targets.iter().flatten() {
            proposals[*t] = 0;
        }
        if !moved {
            return (round + 1, elves);
        }
        assert!(elves.iter().all(|&p| {
            let (r, c) = (p / SIZE, p % SIZE);
            r > 1 && c > 1 && r < SIZE - 2 && c < SIZE - 2
        }));
    }
    (limit, elves)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let (_, elves) = run(input, 10);
    let rows = elves.iter().map(|p| p / SIZE);
    let cols = elves.iter().map(|p| p % SIZE);
    let h = rows.clone().max().unwrap() - rows.min().unwrap() + 1;
    let w = cols.clone().max().unwrap() - cols.min().unwrap() + 1;
    h * w - elves.len()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    run(input, usize::MAX).0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "....#..
..###.#
#...#.#
.#...##
#.###..
##.#.##
.#..#..
";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE).to_string(), "110");
        assert_eq!(part2(EXAMPLE).to_string(), "20");
    }
}
