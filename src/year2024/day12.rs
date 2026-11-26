//! # Day 12: Garden Groups
//!
//! Flood-fills each region. Part 1 counts edges facing outside the region; part 2 counts sides
//! by counting corners (a region has as many sides as corners), both convex and concave.
use crate::util::grid::Grid;
use crate::util::point::{ORTHOGONAL, Point};

/// Every region's plots, and the region index of each plot.
pub struct Garden {
    regions: Vec<Vec<Point>>,
    region_ids: Grid<usize>,
}

pub fn parse(input: &str) -> Garden {
    let grid = Grid::parse(input);
    let mut region_ids = grid.same_size_with(usize::MAX);
    let mut regions = Vec::new();

    for start in grid.points() {
        if region_ids[start] != usize::MAX {
            continue;
        }
        let id = regions.len();
        let cell = grid[start];
        let mut stack = vec![start];
        let mut region = Vec::new();
        region_ids[start] = id;
        while let Some(p) = stack.pop() {
            region.push(p);
            for n in p.neighbors() {
                if grid.get(n) == Some(&cell) && region_ids[n] == usize::MAX {
                    region_ids[n] = id;
                    stack.push(n);
                }
            }
        }
        regions.push(region);
    }

    Garden {
        regions,
        region_ids,
    }
}

pub fn part1(garden: &Garden) -> usize {
    solve(garden, |id, region| {
        region
            .iter()
            .flat_map(|p| p.neighbors())
            .filter(|&n| !garden.in_region(n, id))
            .count()
    })
}

pub fn part2(garden: &Garden) -> usize {
    solve(garden, |id, region| {
        region.iter().map(|&p| garden.corners(p, id)).sum()
    })
}

/// Sums area times `fence(id, region)` over all regions.
fn solve(garden: &Garden, fence: impl Fn(usize, &[Point]) -> usize) -> usize {
    garden
        .regions
        .iter()
        .enumerate()
        .map(|(id, region)| region.len() * fence(id, region))
        .sum()
}

impl Garden {
    fn in_region(&self, p: Point, id: usize) -> bool {
        self.region_ids.get(p) == Some(&id)
    }

    fn corners(&self, p: Point, id: usize) -> usize {
        ORTHOGONAL
            .iter()
            .filter(|&&dir| {
                // if the dir has a block, it cant be a corner
                if self.in_region(p + dir, id) {
                    return false;
                }
                // if the rotation clockwise has a block, it cant be a corner, but if the
                // diagonal has a block it can be an interior corner still
                let side = dir.clockwise();
                !self.in_region(p + side, id) || self.in_region(p + dir + side, id)
            })
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
RRRRIICCFF
RRRRIICCCF
VVRRRCCFFF
VVRCCCJFFF
VVVVCJJCFE
VVIVCCJJEE
VVIIICJJEE
MIIIIIJJEE
MIIISIJEEE
MMMISSJEEE";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 1930);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 1206);
    }
}
