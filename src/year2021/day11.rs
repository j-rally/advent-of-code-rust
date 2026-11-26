//! # Day 11: Dumbo Octopus
//!
//! Direct simulation on the 10x10 grid: increment all, then propagate flashes with a stack so
//! each octopus flashes at most once per step, finally resetting flashed cells to zero.

fn read_input(input: &str) -> Vec<u8> {
    input
        .bytes()
        .filter(u8::is_ascii_digit)
        .map(|b| b - b'0')
        .collect()
}

fn step(grid: &mut [u8]) -> usize {
    let mut stack = Vec::new();
    for (i, v) in grid.iter_mut().enumerate() {
        *v += 1;
        if *v == 10 {
            stack.push(i);
        }
    }
    let mut flashes = 0;
    while let Some(i) = stack.pop() {
        flashes += 1;
        let (x, y) = ((i % 10) as i32, (i / 10) as i32);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let (nx, ny) = (x + dx, y + dy);
                if (dx, dy) != (0, 0) && (0..10).contains(&nx) && (0..10).contains(&ny) {
                    let j = (ny * 10 + nx) as usize;
                    grid[j] += 1;
                    if grid[j] == 10 {
                        stack.push(j);
                    }
                }
            }
        }
    }
    for v in grid.iter_mut() {
        if *v >= 10 {
            *v = 0;
        }
    }
    flashes
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let mut grid = read_input(input);
    (0..100).map(|_| step(&mut grid)).sum::<usize>()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let mut grid = read_input(input);
    (1..).find(|_| step(&mut grid) == 100).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "5483143223
2745854711
5264556173
6141336146
6357385478
4167524645
2176841721
6882881134
4846848554
5283751526
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "1656");
        assert_eq!(part2(EXAMPLE).to_string(), "195");
    }
}
