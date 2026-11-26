//! # Day 5: Hydrothermal Venture
//!
//! Rasterise each line segment onto a dense grid of counters, stepping by the sign of the delta
//! in each axis, and count cells covered at least twice.

fn read_input(input: &str) -> Vec<[i32; 4]> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let v: Vec<i32> = l
                .split(|c: char| !c.is_ascii_digit())
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            [v[0], v[1], v[2], v[3]]
        })
        .collect()
}

fn overlaps(input: &str, diagonals: bool) -> usize {
    let lines = read_input(input);
    let size = lines.iter().flatten().copied().max().unwrap_or(0) as usize + 1;
    let mut grid = vec![0u8; size * size];
    let mut total = 0;
    for [x1, y1, x2, y2] in lines {
        let (dx, dy) = ((x2 - x1).signum(), (y2 - y1).signum());
        if !diagonals && dx != 0 && dy != 0 {
            continue;
        }
        let (mut x, mut y) = (x1, y1);
        loop {
            let cell = &mut grid[y as usize * size + x as usize];
            *cell = cell.saturating_add(1);
            if *cell == 2 {
                total += 1;
            }
            if x == x2 && y == y2 {
                break;
            }
            x += dx;
            y += dy;
        }
    }
    total
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    overlaps(input, false)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    overlaps(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "0,9 -> 5,9
8,0 -> 0,8
9,4 -> 3,4
2,2 -> 2,1
7,0 -> 7,4
6,4 -> 2,0
0,9 -> 2,9
3,4 -> 1,4
0,0 -> 8,8
5,5 -> 8,2
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "5");
        assert_eq!(part2(EXAMPLE).to_string(), "12");
    }
}
