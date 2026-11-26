//! # Day 11: Seating System
//!
//! Precompute each seat's neighbour list once (adjacent seats for part 1, first visible
//! seat in each direction for part 2), then iterate the automaton until it is stable.
use crate::util::grid::Grid;
use crate::util::point::DIAGONAL;

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

fn simulate(grid: &Grid<u8>, visible: bool, tolerance: usize) -> usize {
    let mut index = grid.same_size_with(usize::MAX);
    let mut seats = Vec::new();
    for p in grid.points() {
        if grid[p] == b'L' {
            index[p] = seats.len();
            seats.push(p);
        }
    }
    let neighbours: Vec<Vec<usize>> = seats
        .iter()
        .map(|&p| {
            DIAGONAL
                .iter()
                .filter_map(|&d| {
                    let mut n = p + d;
                    while let Some(&i) = index.get(n) {
                        if i != usize::MAX {
                            return Some(i);
                        }
                        if !visible {
                            break;
                        }
                        n += d;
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

pub fn part1(grid: &Grid<u8>) -> usize {
    simulate(grid, false, 4)
}

pub fn part2(grid: &Grid<u8>) -> usize {
    simulate(grid, true, 5)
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
        assert_eq!(part1(&parse(EXAMPLE)), 37);
        assert_eq!(part2(&parse(EXAMPLE)), 26);
    }
}
