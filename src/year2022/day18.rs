//! # Day 18: Boiling Boulders
//!
//! Dense 3D grid with a one-cell border. Part 1 counts faces next to empty cells;
//! part 2 flood-fills the outside air and counts faces touching it.

/// A cube of side `size` with `1` for lava and `0` for air, indexed `(x * size + y) * size + z`.
#[derive(Clone)]
pub struct Droplet {
    grid: Vec<u8>,
    size: usize,
}

pub fn parse(input: &str) -> Droplet {
    let cubes: Vec<[usize; 3]> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            let mut it = l.split(',').map(|n| n.parse::<usize>().unwrap() + 1);
            [it.next().unwrap(), it.next().unwrap(), it.next().unwrap()]
        })
        .collect();
    let size = cubes.iter().flatten().max().unwrap() + 2;
    let mut grid = vec![0u8; size * size * size];
    for [x, y, z] in cubes {
        grid[(x * size + y) * size + z] = 1;
    }
    Droplet { grid, size }
}

fn neighbours(i: usize, size: usize) -> impl Iterator<Item = usize> {
    let (x, y, z) = (i / (size * size), (i / size) % size, i % size);
    let s2 = size * size;
    [
        (x > 0).then(|| i - s2),
        (x + 1 < size).then(|| i + s2),
        (y > 0).then(|| i - size),
        (y + 1 < size).then(|| i + size),
        (z > 0).then(|| i - 1),
        (z + 1 < size).then(|| i + 1),
    ]
    .into_iter()
    .flatten()
}

fn count(grid: &[u8], size: usize, outside: u8) -> usize {
    (0..grid.len())
        .filter(|&i| grid[i] == 1)
        .map(|i| neighbours(i, size).filter(|&j| grid[j] == outside).count())
        .sum()
}

pub fn part1(input: &Droplet) -> impl std::fmt::Display + use<> {
    count(&input.grid, input.size, 0)
}

pub fn part2(input: &Droplet) -> impl std::fmt::Display + use<> {
    let Droplet { mut grid, size } = input.clone();
    let mut stack = vec![0];
    grid[0] = 2;
    while let Some(i) = stack.pop() {
        for j in neighbours(i, size) {
            if grid[j] == 0 {
                grid[j] = 2;
                stack.push(j);
            }
        }
    }
    count(&grid, size, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "2,2,2\n1,2,2\n3,2,2\n2,1,2\n2,3,2\n2,2,1\n2,2,3\n2,2,4\n2,2,6\n1,2,5\n3,2,5\n2,1,5\n2,3,5\n";

    #[test]
    fn example() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "64");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "58");
    }
}
