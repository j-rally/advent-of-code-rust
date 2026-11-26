//! # Day 22: Sand Slabs
//!
//! Drop the bricks lowest first into a map of occupied cubes. Part 1 counts bricks whose every
//! supported brick has another support; part 2 removes each brick and follows the chain reaction.
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::VecDeque;

type Point3D = (i32, i32, i32);

#[derive(Clone)]
struct Brick {
    id: usize,
    start: Point3D,
    end: Point3D,
}

impl Brick {
    fn parse(id: usize, line: &str) -> Self {
        let (start, end) = line.split_once('~').unwrap();
        let parse = |s: &str| {
            let nums: Vec<i32> = s.split(',').map(|n| n.parse().unwrap()).collect();
            (nums[0], nums[1], nums[2])
        };
        Self {
            id,
            start: parse(start),
            end: parse(end),
        }
    }

    /// All points this brick occupies.
    fn points(&self) -> Vec<Point3D> {
        let mut pts = Vec::new();
        for x in self.start.0..=self.end.0 {
            for y in self.start.1..=self.end.1 {
                for z in self.start.2..=self.end.2 {
                    pts.push((x, y, z));
                }
            }
        }
        pts
    }

    fn drop(&mut self, dz: i32) {
        self.start.2 -= dz;
        self.end.2 -= dz;
    }
}

/// The bricks after they have all settled.
pub struct Space {
    /// Maps each occupied point to its brick ID.
    grid: FxHashMap<Point3D, usize>,
    bricks: Vec<Brick>,
}

impl Space {
    fn new(input: &str) -> Self {
        let bricks: Vec<Brick> = input
            .lines()
            .filter(|l| !l.trim().is_empty())
            .enumerate()
            .map(|(i, line)| Brick::parse(i, line))
            .collect();

        let mut space = Self {
            grid: FxHashMap::default(),
            bricks,
        };

        space.settle_all_bricks();
        space
    }

    fn fill_brick(&mut self, brick: &Brick) {
        for pt in brick.points() {
            self.grid.insert(pt, brick.id);
        }
    }

    fn settle_all_bricks(&mut self) {
        // Sort by z coordinate (lowest first)
        let mut indices: Vec<usize> = (0..self.bricks.len()).collect();
        indices.sort_by_key(|&i| self.bricks[i].start.2.min(self.bricks[i].end.2));

        for &idx in &indices {
            // Find how far this brick can drop
            let mut drop_distance = 0;
            loop {
                let brick = &self.bricks[idx];
                if brick.start.2 - drop_distance <= 1 {
                    break; // Hit ground
                }

                // Check if any point below is occupied
                let can_drop = brick.points().iter().all(|&(x, y, z)| {
                    let below = (x, y, z - drop_distance - 1);
                    self.grid.get(&below).is_none_or(|&id| id == idx)
                });

                if !can_drop {
                    break;
                }
                drop_distance += 1;
            }

            if drop_distance > 0 {
                self.bricks[idx].drop(drop_distance);
            }
            let brick = self.bricks[idx].clone();
            self.fill_brick(&brick);
        }
    }

    /// IDs of the bricks resting directly on `brick_id`.
    fn supported_by(&self, brick_id: usize) -> FxHashSet<usize> {
        self.bricks[brick_id]
            .points()
            .into_iter()
            .filter_map(|(x, y, z)| self.grid.get(&(x, y, z + 1)).copied())
            .filter(|&other_id| other_id != brick_id)
            .collect()
    }

    /// Whether removing `brick_id` leaves every brick it supports still supported.
    fn can_disintegrate(&self, brick_id: usize) -> bool {
        self.supported_by(brick_id).into_iter().all(|other_id| {
            self.bricks[other_id].points().into_iter().any(|(x, y, z)| {
                self.grid
                    .get(&(x, y, z - 1))
                    .is_some_and(|&support_id| support_id != brick_id && support_id != other_id)
            })
        })
    }

    /// How many other bricks fall in a chain reaction if `brick_id` is removed.
    fn count_chain_reaction(&self, brick_id: usize) -> usize {
        let mut fallen = FxHashSet::default();
        fallen.insert(brick_id);

        let mut queue = VecDeque::new();
        queue.push_back(brick_id);

        while let Some(current_id) = queue.pop_front() {
            for other_id in self.supported_by(current_id) {
                if fallen.contains(&other_id) {
                    continue;
                }

                // A brick keeps its place if it is on the ground or on a brick that hasn't fallen.
                let has_support = self.bricks[other_id].points().into_iter().any(|(x, y, z)| {
                    z == 1
                        || self.grid.get(&(x, y, z - 1)).is_some_and(|&support_id| {
                            support_id != other_id && !fallen.contains(&support_id)
                        })
                });

                if !has_support {
                    fallen.insert(other_id);
                    queue.push_back(other_id);
                }
            }
        }

        fallen.len() - 1
    }
}

pub fn parse(input: &str) -> Space {
    Space::new(input)
}

pub fn part1(space: &Space) -> usize {
    (0..space.bricks.len())
        .filter(|&i| space.can_disintegrate(i))
        .count()
}

pub fn part2(space: &Space) -> usize {
    (0..space.bricks.len())
        .map(|i| space.count_chain_reaction(i))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "1,0,1~1,2,1
0,0,2~2,0,2
0,2,3~2,2,3
0,0,4~0,2,4
2,0,5~2,2,5
0,1,6~2,1,6
1,1,8~1,1,9
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 5);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 7);
    }
}
