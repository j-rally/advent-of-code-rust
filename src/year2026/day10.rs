//! # Day 10: Icy Expanse
//!
//! For each region: find every robot's shortest path to every shelter with a breadth-first
//! search, then pair robots with shelters so the total is as small as possible. This ignores
//! robots getting in each other's way; all three of the puzzle's examples come out right
//! without it.
//!
//! Part 2 broadcasts each instruction to every robot. Each robot has its own separate maze,
//! so a robot is a small machine: its tile, and where each instruction takes it. The search
//! is over every robot's tile at once, which is far too many states to visit them all. A*
//! keeps it small: the farthest robot from a shelter needs at least that many more
//! instructions, so the search only goes down paths that could still beat the best found.

use crate::util::grid::Grid;
use crate::util::point::{ORTHOGONAL, Point};
use rustc_hash::FxHashMap;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

/// One region's map.
pub fn parse(input: &str) -> Vec<Grid<u8>> {
    input.split("\n\n").map(Grid::parse).collect()
}

/// The fewest instructions for each region, multiplied together.
pub fn part1(regions: &[Grid<u8>]) -> u64 {
    regions.iter().map(fewest_instructions).product()
}

/// The fewest broadcast instructions for each region, multiplied together.
pub fn part2(regions: &[Grid<u8>]) -> u64 {
    regions.iter().map(fewest_broadcasts).product()
}

/// One robot's maze, with its tiles numbered from 0 (where the robot starts).
struct Robot {
    /// `moves[tile][i]`: the tile after instruction `ORTHOGONAL[i]` (the same tile if blocked).
    moves: Vec<[usize; 4]>,
    /// Steps from each tile to the nearest shelter.
    to_shelter: Vec<u64>,
}

impl Robot {
    fn new(region: &Grid<u8>, start: Point) -> Robot {
        // Number the tiles the robot can reach, in the order a breadth-first search finds them.
        let mut tiles = vec![start];
        let mut number = FxHashMap::from_iter([(start, 0)]);
        let mut i = 0;
        while let Some(&p) = tiles.get(i) {
            i += 1;
            for dir in ORTHOGONAL {
                if region[p + dir] != b'#' && !number.contains_key(&(p + dir)) {
                    number.insert(p + dir, tiles.len());
                    tiles.push(p + dir);
                }
            }
        }
        let moves = tiles
            .iter()
            .map(|&p| ORTHOGONAL.map(|dir| number.get(&(p + dir)).copied().unwrap_or(number[&p])))
            .collect();
        // Mazes don't care which way you walk, so search outward from every shelter at once.
        let mut to_shelter = vec![u64::MAX; tiles.len()];
        let mut queue: VecDeque<usize> = (0..tiles.len())
            .filter(|&t| region[tiles[t]] == b'S')
            .collect();
        for &t in &queue {
            to_shelter[t] = 0;
        }
        let mut robot = Robot { moves, to_shelter };
        while let Some(t) = queue.pop_front() {
            for next in robot.moves[t] {
                if robot.to_shelter[next] == u64::MAX {
                    robot.to_shelter[next] = robot.to_shelter[t] + 1;
                    queue.push_back(next);
                }
            }
        }
        robot
    }
}

/// The fewest broadcast instructions that leave every robot in `region` in a shelter.
fn fewest_broadcasts(region: &Grid<u8>) -> u64 {
    let robots: Vec<Robot> = tiles(region, b'@')
        .into_iter()
        .map(|p| Robot::new(region, p))
        .collect();
    // Every robot's tile packed into one number, `bits` bits each.
    let bits = robots
        .iter()
        .map(|r| r.moves.len())
        .max()
        .unwrap()
        .next_power_of_two()
        .trailing_zeros();
    assert!(
        bits as usize * robots.len() <= 128,
        "too many robots to pack"
    );
    let mask = (1 << bits) - 1;
    let unpack =
        |state: u128| (0..robots.len()).map(move |r| (state >> (r as u32 * bits)) as usize & mask);
    // At least this many more instructions: the farthest robot needs that many.
    let lower_bound = |state: u128| {
        unpack(state)
            .zip(&robots)
            .map(|(t, r)| r.to_shelter[t])
            .max()
            .unwrap()
    };

    // A*: always continue from the state whose `instructions + lower_bound` is smallest. Every
    // instruction brings each robot at most one step closer, so the first state reached with a
    // lower bound of 0 has every robot in a shelter, by the fewest instructions.
    let mut fewest = FxHashMap::from_iter([(0u128, 0)]);
    let mut todo = BinaryHeap::from([Reverse((lower_bound(0), 0u64, 0u128))]);
    while let Some(Reverse((estimate, instructions, state))) = todo.pop() {
        if estimate == instructions {
            return instructions;
        }
        if instructions > fewest[&state] {
            continue;
        }
        for i in 0..4 {
            let next = unpack(state)
                .zip(&robots)
                .enumerate()
                .fold(0, |acc, (r, (t, robot))| {
                    acc | (robot.moves[t][i] as u128) << (r as u32 * bits)
                });
            if fewest.get(&next).is_none_or(|&f| instructions + 1 < f) {
                fewest.insert(next, instructions + 1);
                todo.push(Reverse((
                    instructions + 1 + lower_bound(next),
                    instructions + 1,
                    next,
                )));
            }
        }
    }
    panic!("the robots can never all reach shelters")
}

/// The fewest moves to get every robot in `region` into its own shelter.
fn fewest_instructions(region: &Grid<u8>) -> u64 {
    let robots: Vec<Point> = tiles(region, b'@');
    let shelters: Vec<Point> = tiles(region, b'S');
    // distance[r][s]: steps from robot r to shelter s.
    let distance: Vec<Vec<u64>> = robots
        .iter()
        .map(|&robot| {
            let steps = steps_from(region, robot);
            shelters.iter().map(|&s| steps[s]).collect()
        })
        .collect();
    best_pairing(&distance)
}

fn tiles(region: &Grid<u8>, tile: u8) -> Vec<Point> {
    region
        .enumerate()
        .filter(|&(_, &t)| t == tile)
        .map(|(p, _)| p)
        .collect()
}

/// Steps from `start` to every tile, or `u64::MAX` where it can't reach. Robots walk on
/// anything but crystals.
fn steps_from(region: &Grid<u8>, start: Point) -> Grid<u64> {
    let mut steps = region.same_size_with(u64::MAX);
    steps[start] = 0;
    let mut queue = VecDeque::from([start]);
    while let Some(p) = queue.pop_front() {
        for dir in ORTHOGONAL {
            let next = p + dir;
            if region.get(next).is_some_and(|&t| t != b'#') && steps[next] == u64::MAX {
                steps[next] = steps[p] + 1;
                queue.push_back(next);
            }
        }
    }
    steps
}

/// The smallest total distance with each robot given its own shelter.
///
/// Trying every pairing would be `n!` (479 million for 12 robots). Instead, robots are given
/// shelters in order, and `best[taken]` is the cheapest way to give the first
/// `taken.count_ones()` robots exactly the shelters in the bitmask `taken`. That's `2^n` cases
/// with `n` choices each.
fn best_pairing(distance: &[Vec<u64>]) -> u64 {
    let shelters = distance.first().map_or(0, Vec::len);
    let mut best = vec![u64::MAX; 1 << shelters];
    best[0] = 0;
    for taken in 0..best.len() {
        let robot = taken.count_ones() as usize;
        if best[taken] == u64::MAX || robot == distance.len() {
            continue;
        }
        for (shelter, &d) in distance[robot].iter().enumerate() {
            let next = taken | 1 << shelter;
            if next != taken && d != u64::MAX {
                best[next] = best[next].min(best[taken] + d);
            }
        }
    }
    (0..best.len())
        .filter(|taken: &usize| taken.count_ones() as usize == distance.len())
        .map(|taken| best[taken])
        .min()
        .expect("every robot needs a shelter")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 48384);
    }

    /// The puzzle's minimum for each example region.
    #[test]
    fn each_region() {
        let fewest: Vec<u64> = parse(EXAMPLE).iter().map(fewest_instructions).collect();
        assert_eq!(fewest, [28, 36, 48]);
    }

    /// Pairing each robot with its own nearest shelter isn't always best: here both are
    /// nearest to shelter 0, and the best total gives it to the robot that loses more without it.
    #[test]
    fn pairs_for_lowest_total() {
        assert_eq!(best_pairing(&[vec![1, 2], vec![1, 9]]), 3);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 21 * 16 * 34);
    }

    /// The puzzle's broadcast minimum for each example region.
    #[test]
    fn each_region_broadcast() {
        let fewest: Vec<u64> = parse(EXAMPLE).iter().map(fewest_broadcasts).collect();
        assert_eq!(fewest, [21, 16, 34]);
    }
}
