//! # Day 11: Seating System
//!
//! Precompute each seat's neighbour list once (adjacent seats for part 1, first visible
//! seat in each direction for part 2), then iterate the automaton until it is stable.
fn simulate(input: &str, visible: bool, tolerance: usize) -> usize {
    let grid: Vec<&[u8]> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::as_bytes)
        .collect();
    let (h, w) = (grid.len() as i32, grid[0].len() as i32);
    let mut index = vec![usize::MAX; (h * w) as usize];
    let mut seats = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if grid[y as usize][x as usize] == b'L' {
                index[(y * w + x) as usize] = seats.len();
                seats.push((x, y));
            }
        }
    }
    let dirs = [
        (-1, -1),
        (0, -1),
        (1, -1),
        (-1, 0),
        (1, 0),
        (-1, 1),
        (0, 1),
        (1, 1),
    ];
    let neighbours: Vec<Vec<usize>> = seats
        .iter()
        .map(|&(x, y)| {
            dirs.iter()
                .filter_map(|&(dx, dy)| {
                    let (mut nx, mut ny) = (x + dx, y + dy);
                    while nx >= 0 && ny >= 0 && nx < w && ny < h {
                        let i = index[(ny * w + nx) as usize];
                        if i != usize::MAX {
                            return Some(i);
                        }
                        if !visible {
                            break;
                        }
                        nx += dx;
                        ny += dy;
                    }
                    None
                })
                .collect()
        })
        .collect();

    let mut occupied = vec![false; seats.len()];
    let mut next = occupied.clone();
    loop {
        let mut changed = false;
        for (i, ns) in neighbours.iter().enumerate() {
            let count = ns.iter().filter(|&&n| occupied[n]).count();
            next[i] = if occupied[i] {
                count < tolerance
            } else {
                count == 0
            };
            changed |= next[i] != occupied[i];
        }
        std::mem::swap(&mut occupied, &mut next);
        if !changed {
            return occupied.iter().filter(|&&o| o).count();
        }
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    simulate(input, false, 4)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    simulate(input, true, 5)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "L.LL.LL.LL
LLLLLLL.LL
L.L.L..L..
LLLL.LL.LL
L.LL.LL.LL
L.LLLLL.LL
..L.L.....
LLLLLLLLLL
L.LLLLLL.L
L.LLLLL.LL
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "37");
        assert_eq!(part2(EXAMPLE).to_string(), "26");
    }
}
