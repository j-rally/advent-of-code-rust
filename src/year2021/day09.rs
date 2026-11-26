//! # Day 9: Smoke Basin
//!
//! Low points are cells lower than all orthogonal neighbours. Basins are the connected regions
//! of non-9 cells, found with an iterative flood fill.

fn read_input(input: &str) -> (Vec<u8>, usize, usize) {
    let lines: Vec<&[u8]> = input
        .lines()
        .map(|l| l.trim().as_bytes())
        .filter(|l| !l.is_empty())
        .collect();
    let (h, w) = (lines.len(), lines[0].len());
    let grid = lines
        .iter()
        .flat_map(|l| l.iter().map(|b| b - b'0'))
        .collect();
    (grid, w, h)
}

fn neighbours(i: usize, w: usize, h: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (i % w, i / w);
    [
        (x > 0).then(|| i - 1),
        (x + 1 < w).then(|| i + 1),
        (y > 0).then(|| i - w),
        (y + 1 < h).then(|| i + w),
    ]
    .into_iter()
    .flatten()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let (grid, w, h) = read_input(input);
    (0..grid.len())
        .filter(|&i| neighbours(i, w, h).all(|j| grid[j] > grid[i]))
        .map(|i| grid[i] as u32 + 1)
        .sum::<u32>()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let (mut grid, w, h) = read_input(input);
    let mut sizes = Vec::new();
    let mut stack = Vec::new();
    for start in 0..grid.len() {
        if grid[start] == 9 {
            continue;
        }
        grid[start] = 9;
        stack.push(start);
        let mut size = 0;
        while let Some(i) = stack.pop() {
            size += 1;
            for j in neighbours(i, w, h) {
                if grid[j] != 9 {
                    grid[j] = 9;
                    stack.push(j);
                }
            }
        }
        sizes.push(size);
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    sizes.iter().take(3).product::<u64>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "2199943210\n3987894921\n9856789892\n8767896789\n9899965678\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "15");
        assert_eq!(part2(EXAMPLE).to_string(), "1134");
    }
}
