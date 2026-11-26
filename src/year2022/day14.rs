//! # Day 14: Regolith Reservoir
//!
//! Dense grid. Sand falls along a path stack so each new grain resumes from the
//! point where the previous grain's path diverged.

use crate::util::grid::Grid;
use crate::util::point::{DOWN, LEFT, Point, RIGHT};

pub struct Cave {
    rock: Grid<bool>,
    max_y: i64,
}

pub fn parse(input: &str) -> Cave {
    let paths: Vec<Vec<Point>> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            l.split(" -> ")
                .map(|p| {
                    let (x, y) = p.split_once(',').unwrap();
                    Point::new(x.parse().unwrap(), y.parse().unwrap())
                })
                .collect()
        })
        .collect();
    let max_y = paths.iter().flatten().map(|p| p.y).max().unwrap();
    let mut rock = Grid::new(1000, max_y + 3, false);
    for path in &paths {
        for seg in path.windows(2) {
            let (x0, x1) = (seg[0].x.min(seg[1].x), seg[0].x.max(seg[1].x));
            let (y0, y1) = (seg[0].y.min(seg[1].y), seg[0].y.max(seg[1].y));
            for x in x0..=x1 {
                for y in y0..=y1 {
                    rock[Point::new(x, y)] = true;
                }
            }
        }
    }
    Cave { rock, max_y }
}

fn simulate(cave: &Cave, floor: bool) -> usize {
    let mut grid = cave.rock.clone();
    let max_y = cave.max_y;
    let floor_y = max_y + 2;
    let blocked = |g: &Grid<bool>, p: Point| (floor && p.y == floor_y) || g[p];
    let mut count = 0;
    let mut path = vec![Point::new(500, 0)];
    while let Some(&p) = path.last() {
        if !floor && p.y > max_y {
            break;
        }
        if let Some(next) = [DOWN, DOWN + LEFT, DOWN + RIGHT]
            .into_iter()
            .map(|d| p + d)
            .find(|&n| !blocked(&grid, n))
        {
            path.push(next);
        } else {
            grid[p] = true;
            count += 1;
            path.pop();
        }
    }
    count
}

pub fn part1(input: &Cave) -> impl std::fmt::Display + use<> {
    simulate(input, false)
}

pub fn part2(input: &Cave) -> impl std::fmt::Display + use<> {
    simulate(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "498,4 -> 498,6 -> 496,6\n503,4 -> 502,4 -> 502,9 -> 494,9\n";

    #[test]
    fn example() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "24");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "93");
    }
}
