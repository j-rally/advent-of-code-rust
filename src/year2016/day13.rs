//! # Day 13: A Maze of Twisty Little Cubicles
//!
//! Plain BFS over the implicit maze; walls are computed on the fly from the
//! favourite number's bit-count formula.

use crate::util::point::Point;
use rustc_hash::FxHashMap;
use std::collections::VecDeque;

const START: Point = Point::new(1, 1);

/// The office designer's favourite number.
pub fn parse(input: &str) -> i64 {
    input.trim().parse().unwrap()
}

pub fn part1(&fav: &i64) -> usize {
    shortest(fav, Point::new(31, 39))
}

pub fn part2(&fav: &i64) -> usize {
    bfs(fav, 50, Point::new(-1, -1)).len()
}

fn open(fav: i64, Point { x, y }: Point) -> bool {
    x >= 0 && y >= 0 && (x * x + 3 * x + 2 * x * y + y + y * y + fav).count_ones() % 2 == 0
}

/// Distances from the start to every cell reachable within `limit` steps, stopping early once
/// `target` is reached.
fn bfs(fav: i64, limit: usize, target: Point) -> FxHashMap<Point, usize> {
    let mut dist = FxHashMap::default();
    dist.insert(START, 0);
    let mut queue = VecDeque::from([START]);
    while let Some(p) = queue.pop_front() {
        if p == target {
            break;
        }
        let d = dist[&p];
        if d == limit {
            continue;
        }
        for next in p.neighbors() {
            if open(fav, next) && !dist.contains_key(&next) {
                dist.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }
    dist
}

fn shortest(fav: i64, target: Point) -> usize {
    bfs(fav, usize::MAX, target)[&target]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(shortest(parse("10"), Point::new(7, 4)), 11);
    }
}
