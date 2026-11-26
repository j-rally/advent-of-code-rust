//! # Day 16: Reindeer Maze
//!
//! Dijkstra over `(position, facing, previous facing)` states, where turning costs 1000. Part 2
//! carries the tiles visited along with each state and unions the tile sets of every shortest
//! path that reaches the end.
use crate::util::grid::Grid;
use crate::util::point::{DOWN, LEFT, Point, RIGHT, UP};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

/// Directions for moving in the grid.
const DIRECTIONS: [Point; 4] = [DOWN, LEFT, UP, RIGHT];

/// The maze, with its start and end tiles.
pub struct Maze {
    grid: Grid<u8>,
    start: Point,
    end: Point,
}

pub fn parse(input: &str) -> Maze {
    let grid = Grid::parse(input);
    let start = grid.find(b'S').unwrap();
    let end = grid.find(b'E').unwrap();
    Maze { grid, start, end }
}

pub fn part1(maze: &Maze) -> usize {
    shortest_path_with_cost(maze, true)
}

pub fn part2(maze: &Maze) -> usize {
    shortest_path_with_cost(maze, false)
}

/// (position, current direction, previous direction)
type Position = (Point, Point, Point);

/// Part 1: the lowest score. Part 2: the number of tiles on any best path.
fn shortest_path_with_cost(maze: &Maze, part1: bool) -> usize {
    let start = (maze.start, RIGHT, RIGHT);
    let mut dist: HashMap<Position, usize> = HashMap::new();
    let mut heap = BinaryHeap::new();

    // Initialize the distance to the start node to 0
    dist.insert(start, 0);
    heap.push(State {
        cost: 0,
        position: start,
        positions_visited: HashSet::new(),
    });

    let mut best_cost = None;
    let mut total_positions = HashSet::new();
    while let Some(State {
        cost,
        position,
        positions_visited,
    }) = heap.pop()
    {
        let (tile, facing, previous) = position;
        if tile == maze.end {
            if part1 {
                return cost;
            }
            let best_cost = *best_cost.get_or_insert(cost);
            if cost > best_cost {
                break;
            }
            total_positions.extend(positions_visited.iter().copied());
        }
        // If the cost is greater than the recorded distance, skip this node
        if cost > *dist.get(&position).unwrap_or(&usize::MAX) {
            continue;
        }

        // Explore the neighbors
        for direction in DIRECTIONS {
            // skip if direction is opposite of the previous direction
            if direction == -previous {
                continue;
            }
            let next = tile + direction;
            if maze.grid[next] == b'#' {
                continue;
            }
            let new_position = (next, direction, facing);
            let next_cost = if direction != facing {
                cost + 1001
            } else {
                cost + 1
            };

            // If the new cost is no more than the recorded distance, update it and push to the
            // heap
            if next_cost <= *dist.get(&new_position).unwrap_or(&usize::MAX) {
                dist.insert(new_position, next_cost);
                if next == maze.start {
                    continue;
                }

                let mut clone = positions_visited.clone();
                clone.insert(next);

                heap.push(State {
                    cost: next_cost,
                    position: new_position,
                    positions_visited: clone,
                });
            }
        }
    }
    total_positions.insert(maze.start);
    total_positions.insert(maze.end);
    total_positions.len()
}

#[derive(Eq, PartialEq)]
struct State {
    cost: usize,
    position: Position,
    positions_visited: HashSet<Point>,
}

// The priority queue depends on `Ord`.
// Explicitly implement the trait so the queue becomes a min-heap instead of a max-heap.
impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        // Notice that the we flip the ordering on costs.
        // In case of a tie we compare positions - this step is necessary
        // to make implementations of `PartialEq` and `Ord` consistent.
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.position.cmp(&other.position))
    }
}

// `PartialOrd` needs to be implemented as well.
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIRST: &str = "\
###############
#.......#....E#
#.#.###.#.###.#
#.....#.#...#.#
#.###.#####.#.#
#.#.#.......#.#
#.#.#####.###.#
#...........#.#
###.#.#####.#.#
#...#.....#.#.#
#.#.#.###.#.#.#
#.....#...#.#.#
#.###.#.#.#.#.#
#S..#.....#...#
###############";

    const SECOND: &str = "\
#################
#...#...#...#..E#
#.#.#.#.#.#.#.#.#
#.#.#.#...#...#.#
#.#.#.#.###.#.#.#
#...#.#.#.....#.#
#.#.#.#.#.#####.#
#.#...#.#.#.....#
#.#.#####.#.###.#
#.#.#.......#...#
#.#.###.#####.###
#.#.#...#.....#.#
#.#.#.#####.###.#
#.#.#.........#.#
#.#.#.#########.#
#S#.............#
#################";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(FIRST)), 7036);
        assert_eq!(part1(&parse(SECOND)), 11048);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(FIRST)), 45);
        assert_eq!(part2(&parse(SECOND)), 64);
    }
}
