//! # Day 20: Race Condition
//!
//! A breadth-first search numbers every track tile by its distance from the start. A cheat from
//! `a` to `b` takes their Manhattan distance and saves `cost(b) - cost(a) - distance`; each part
//! tries every track tile within the cheat length of every other.
use crate::util::grid::Grid;
use crate::util::point::Point;
use std::collections::VecDeque;

/// Distance along the track from the start (starting at 1; 0 for walls), and the track tiles.
pub struct Racetrack {
    costs: Grid<u32>,
    track: Vec<Point>,
}

pub fn parse(input: &str) -> Racetrack {
    let grid = Grid::parse(input);
    let start = grid.find(b'S').unwrap();
    let end = grid.find(b'E').unwrap();

    let mut costs = grid.same_size_with(0);
    let mut track = Vec::new();
    let mut queue = VecDeque::from([(start, 1)]);
    costs[start] = 1;
    while let Some((pos, steps)) = queue.pop_front() {
        track.push(pos);
        if pos == end {
            break;
        }
        for next in pos.neighbors() {
            if grid[next] != b'#' && costs[next] == 0 {
                costs[next] = steps + 1;
                queue.push_back((next, steps + 1));
            }
        }
    }
    Racetrack { costs, track }
}

pub fn part1(racetrack: &Racetrack) -> usize {
    count_cheats(racetrack, 2, 100)
}

pub fn part2(racetrack: &Racetrack) -> usize {
    count_cheats(racetrack, 20, 100)
}

/// Number of cheats of at most `max_len` picoseconds that save at least `threshold`.
fn count_cheats(racetrack: &Racetrack, max_len: i64, threshold: u32) -> usize {
    let costs = &racetrack.costs;
    let mut count = 0;
    for &start in &racetrack.track {
        let starting_cost = costs[start];
        for dy in -max_len..=max_len {
            let width = max_len - dy.abs();
            for dx in -width..=width {
                let steps = (dx.abs() + dy.abs()) as u32;
                if steps < 2 {
                    continue;
                }
                let Some(&ending_cost) = costs.get(start + Point::new(dx, dy)) else {
                    continue;
                };
                // Along the track the cost grows by at least the Manhattan distance, so this
                // cannot underflow.
                if ending_cost > starting_cost && ending_cost - starting_cost - steps >= threshold
                {
                    count += 1;
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
###############
#...#...#.....#
#.#.#.#.#.###.#
#S#...#.#.#...#
#######.#.#.###
#######.#.#...#
#######.#.###.#
###..E#...#...#
###.#######.###
#...###...#...#
#.#####.#.###.#
#.#...#.#.#...#
#.#.#.#.#.#.###
#...#...#...###
###############";

    #[test]
    fn part1_example() {
        let racetrack = parse(EXAMPLE);
        assert_eq!(count_cheats(&racetrack, 2, 1), 44);
        assert_eq!(count_cheats(&racetrack, 2, 64), 1);
    }

    #[test]
    fn part2_example() {
        let racetrack = parse(EXAMPLE);
        assert_eq!(count_cheats(&racetrack, 20, 50), 285);
        assert_eq!(count_cheats(&racetrack, 20, 76), 3);
    }
}
