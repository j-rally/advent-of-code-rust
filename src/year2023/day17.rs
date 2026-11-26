//! # Day 17: Clumsy Crucible
//!
//! Dijkstra over (position, last direction). From each state turn left or right and push every
//! allowed run length in that direction at once, so no step counter is needed.
use crate::util::grid::Grid;
use crate::util::point::{ORTHOGONAL, Point};
use std::cmp::Ordering;
use std::collections::BinaryHeap;

/// The heat loss of every block.
pub fn parse(input: &str) -> Grid<u8> {
    let mut grid = Grid::parse(input);
    grid.cells.iter_mut().for_each(|c| *c -= b'0');
    grid
}

pub fn part1(grid: &Grid<u8>) -> i32 {
    min_distance(grid, 1, 3).unwrap()
}

pub fn part2(grid: &Grid<u8>) -> i32 {
    min_distance(grid, 4, 10).unwrap()
}

fn min_distance(grid: &Grid<u8>, min_steps: i64, max_steps: i64) -> Option<i32> {
    let end = Point::new(grid.width - 1, grid.height - 1);
    // Best known cost per position, for each direction of arrival.
    let mut distances = grid.same_size_with([i32::MAX; 4]);
    let mut q = BinaryHeap::<Item>::new();
    q.push(Item {
        cost: 0,
        pos: Point::new(0, 0),
        dir: None,
    });
    while let Some(Item { cost, pos, dir }) = q.pop() {
        if pos == end {
            return Some(cost);
        }

        for (index, &d) in ORTHOGONAL.iter().enumerate() {
            // Runs straight ahead were already pushed together, and we can't reverse.
            if dir == Some(d) || dir == Some(-d) {
                continue;
            }
            let mut next_cost = cost;
            for dist in 1..=max_steps {
                let next = pos + d * dist;
                let Some(&heat) = grid.get(next) else {
                    break;
                };
                next_cost += i32::from(heat);

                // Skip steps that aren't allowed to be stopped on
                if dist < min_steps {
                    continue;
                }
                if next_cost < distances[next][index] {
                    distances[next][index] = next_cost;
                    q.push(Item {
                        cost: next_cost,
                        pos: next,
                        dir: Some(d),
                    });
                }
            }
        }
    }
    None
}

#[derive(PartialEq, Eq)]
struct Item {
    cost: i32,
    pos: Point,
    dir: Option<Point>,
}

/// Reverse ordering so the `BinaryHeap` pops the cheapest item first.
impl Ord for Item {
    fn cmp(&self, other: &Self) -> Ordering {
        other.cost.cmp(&self.cost)
    }
}

impl PartialOrd for Item {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "2413432311323
3215453535623
3255245654254
3446585845452
4546657867536
1438598798454
4457876987766
3637877979653
4654967986887
4564679986453
1224686865563
2546548887735
4322674655533";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 102);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 94);
    }

    #[test]
    fn test_part2_unlucky() {
        let input = "111111111111
999999999991
999999999991
999999999991
999999999991";
        assert_eq!(part2(&parse(input)), 71);
    }
}
