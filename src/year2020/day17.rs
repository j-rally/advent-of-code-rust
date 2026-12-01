//! # Day 17: Conway Cubes
//!
//! A dense 4D array padded so six cycles never leave it (the 3D case just has `w` size 1).
//! Each cycle scatters neighbour counts from the active cells, then applies the rules.
use crate::util::grid::Grid;

const CYCLES: usize = 6;
const PAD: usize = CYCLES + 1;

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

fn simulate(grid: &Grid<u8>, four: bool) -> usize {
    let (sx, sy) = (
        grid.width as usize + 2 * PAD,
        grid.height as usize + 2 * PAD,
    );
    let sz = 1 + 2 * PAD;
    let sw = if four { sz } else { 1 };
    let (stride_y, stride_z) = (sx, sx * sy);
    let stride_w = stride_z * sz;
    let total = stride_w * sw;

    let mut offsets = Vec::new();
    let w_range: &[isize] = if four { &[-1, 0, 1] } else { &[0] };
    for &dw in w_range {
        for dz in -1isize..=1 {
            for dy in -1isize..=1 {
                for dx in -1isize..=1 {
                    if (dx, dy, dz, dw) != (0, 0, 0, 0) {
                        offsets.push(
                            dx + dy * stride_y as isize
                                + dz * stride_z as isize
                                + dw * stride_w as isize,
                        );
                    }
                }
            }
        }
    }

    let w0 = if four { PAD } else { 0 };
    let mut active = Vec::new();
    for p in grid.points().filter(|&p| grid[p] == b'#') {
        let (x, y) = (p.x as usize, p.y as usize);
        active.push((x + PAD) + (y + PAD) * stride_y + PAD * stride_z + w0 * stride_w);
    }

    let mut state = vec![false; total];
    let mut counts = vec![0u8; total];
    for &i in &active {
        state[i] = true;
    }
    for _ in 0..CYCLES {
        for &i in &active {
            for &o in &offsets {
                counts[(i as isize + o) as usize] += 1;
            }
        }
        active.clear();
        for i in 0..total {
            let c = counts[i];
            let on = c == 3 || (c == 2 && state[i]);
            state[i] = on;
            counts[i] = 0;
            if on {
                active.push(i);
            }
        }
    }
    active.len()
}

pub fn part1(grid: &Grid<u8>) -> usize {
    simulate(grid, false)
}

pub fn part2(grid: &Grid<u8>) -> usize {
    simulate(grid, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = ".#.\n..#\n###\n";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 112);
        assert_eq!(part2(&parse(EXAMPLE)), 848);
    }
}
