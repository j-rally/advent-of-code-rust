//! # Day 23: A Long Walk
//!
//! Compress the maze into a graph of junctions with corridor lengths, then find the longest path
//! by brute-force DFS, tracking visited junctions in a bitmask. Part 2 ignores the slopes.
use crate::util::grid::Grid;
use crate::util::point::{ORTHOGONAL, Point};
use std::collections::{HashSet, VecDeque};

pub struct Trails {
    grid: Grid<u8>,
    start: Point,
    end: Point,
}

pub fn parse(input: &str) -> Trails {
    let grid = Grid::parse(input);
    let row_gap = |y: i64| {
        let x = (0..grid.width)
            .find(|&x| grid[Point::new(x, y)] == b'.')
            .unwrap();
        Point::new(x, y)
    };
    // Start and end are the gaps in the top and bottom rows.
    let start = row_gap(0);
    let end = row_gap(grid.height - 1);
    Trails { grid, start, end }
}

pub fn part1(trails: &Trails) -> usize {
    trails.longest_path(true)
}

pub fn part2(trails: &Trails) -> usize {
    trails.longest_path(false)
}

impl Trails {
    fn longest_path(&self, respect_slopes: bool) -> usize {
        let graph = self.build_junction_graph(respect_slopes);
        // Junction 0 is the start and 1 is the end.
        longest_path_compressed(&graph, 0, 1, 0).unwrap()
    }

    fn neighbors(&self, pos: Point, respect_slopes: bool) -> Vec<Point> {
        let cell = self.grid[pos];
        let slope = Point::from_direction(cell);
        ORTHOGONAL
            .iter()
            .filter(|&&d| !respect_slopes || slope.is_none_or(|s| s == d))
            .map(|&d| pos + d)
            .filter(|&next| self.grid.get(next).is_some_and(|&c| c != b'#'))
            .collect()
    }

    /// All junction points (cells with more than 2 neighbors), after the start and end.
    fn find_junctions(&self, respect_slopes: bool) -> Vec<Point> {
        let mut junctions = vec![self.start, self.end];
        junctions.extend(self.grid.points().filter(|&pos| {
            self.grid[pos] != b'#'
                && pos != self.start
                && pos != self.end
                && self.neighbors(pos, respect_slopes).len() > 2
        }));
        junctions
    }

    /// For each junction, the junctions reachable along a corridor and the corridor length.
    fn build_junction_graph(&self, respect_slopes: bool) -> Vec<Vec<(usize, usize)>> {
        let junctions = self.find_junctions(respect_slopes);
        assert!(
            junctions.len() <= 64,
            "too many junctions for a u64 bitmask"
        );
        let mut index = self.grid.same_size_with(usize::MAX);
        for (i, &j) in junctions.iter().enumerate() {
            index[j] = i;
        }

        junctions
            .iter()
            .map(|&start_junction| {
                let mut edges = vec![];

                // BFS from this junction to find neighboring junctions
                let mut queue = VecDeque::new();
                let mut visited = HashSet::new();
                queue.push_back((start_junction, 0));
                visited.insert(start_junction);

                while let Some((pos, dist)) = queue.pop_front() {
                    if pos != start_junction && index[pos] != usize::MAX {
                        edges.push((index[pos], dist));
                        continue; // Don't explore past this junction
                    }

                    for neighbor in self.neighbors(pos, respect_slopes) {
                        if visited.insert(neighbor) {
                            queue.push_back((neighbor, dist + 1));
                        }
                    }
                }
                edges
            })
            .collect()
    }
}

fn longest_path_compressed(
    graph: &[Vec<(usize, usize)>],
    current: usize,
    end: usize,
    visited: u64,
) -> Option<usize> {
    if current == end {
        return Some(0);
    }

    let visited = visited | (1 << current);
    graph[current]
        .iter()
        .filter(|&&(next, _)| visited & (1 << next) == 0)
        .filter_map(|&(next, dist)| {
            longest_path_compressed(graph, next, end, visited).map(|length| dist + length)
        })
        .max()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "#.#####################
#.......#########...###
#######.#########.#.###
###.....#.>.>.###.#.###
###v#####.#v#.###.#.###
###.>...#.#.#.....#...#
###v###.#.#.#########.#
###...#.#.#.......#...#
#####.#.#.#######.#.###
#.....#.#.#.......#...#
#.#####.#.#.#########v#
#.#...#...#...###...>.#
#.#.#v#######v###.###v#
#...#.>.#...>.>.#.###.#
#####v#.#.###v#.#.###.#
#.....#...#...#.#.#...#
#.#########.###.#.#.###
#...###...#...#...#.###
###.###.#.###v#####v###
#...#...#.#.>.>.#.>.###
#.###.###.#.###.#.#v###
#.....###...###...#...#
#####################.#";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 94);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 154);
    }
}
