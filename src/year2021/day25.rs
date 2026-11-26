//! # Day 25: Sea Cucumber
//!
//! Simulate the two herds in turn on a wrapping grid, computing each herd's moves from a snapshot
//! so they move simultaneously, until a step moves nothing.

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let mut grid: Vec<Vec<u8>> = input
        .lines()
        .map(|l| l.trim().as_bytes().to_vec())
        .filter(|l| !l.is_empty())
        .collect();
    let (h, w) = (grid.len(), grid[0].len());
    let mut steps = 0;
    loop {
        steps += 1;
        let mut moved = false;
        let snapshot = grid.clone();
        for y in 0..h {
            for x in 0..w {
                let nx = (x + 1) % w;
                if snapshot[y][x] == b'>' && snapshot[y][nx] == b'.' {
                    grid[y][x] = b'.';
                    grid[y][nx] = b'>';
                    moved = true;
                }
            }
        }
        let snapshot = grid.clone();
        for y in 0..h {
            let ny = (y + 1) % h;
            for x in 0..w {
                if snapshot[y][x] == b'v' && snapshot[ny][x] == b'.' {
                    grid[y][x] = b'.';
                    grid[ny][x] = b'v';
                    moved = true;
                }
            }
        }
        if !moved {
            return steps;
        }
    }
}

pub fn part2(_input: &str) -> impl std::fmt::Display + use<> {
    "Merry Christmas!"
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "v...>>.vv>
.vv>>.vv..
>>.>v>...v
>>v>>.>.v.
v>v.vv.v..
>.>>..v...
.vv..>.>v.
v.v..>>v.v
....v..v.>
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "58");
    }
}
