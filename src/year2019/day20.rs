//! # Day 20: Donut Maze
//!
//! Parses two-letter portal labels next to open tiles and classifies each as outer or inner.
//! BFS over the grid with portal jumps; part 2 adds a recursion level to the BFS state.
use crate::util::point::Point;
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::VecDeque;

pub struct Maze {
    open: FxHashSet<Point>,
    /// Portal tile -> (destination tile, level change).
    portals: FxHashMap<Point, (Point, i32)>,
    start: Point,
    end: Point,
}

/// The rows may have different lengths (trailing spaces trimmed), so this reads the raw lines
/// rather than a [`Grid`](crate::util::grid::Grid).
pub fn parse(input: &str) -> Maze {
    let lines: Vec<&[u8]> = input
        .lines()
        .map(|l| l.trim_end_matches('\r').as_bytes())
        .filter(|l| !l.is_empty())
        .collect();
    let height = lines.len();
    let width = lines.iter().map(|l| l.len()).max().unwrap();
    let at = |x: usize, y: usize| lines.get(y).and_then(|l| l.get(x)).copied().unwrap_or(b' ');
    let mut open = FxHashSet::default();
    let mut labels: FxHashMap<[u8; 2], Vec<(Point, bool)>> = FxHashMap::default();
    for y in 0..height {
        for x in 0..width {
            if at(x, y) != b'.' {
                continue;
            }
            let p = Point::new(x as i64, y as i64);
            open.insert(p);
            // Look for a label in each direction: two letters, read left-to-right / top-to-bottom.
            let candidates = [
                (x >= 2).then(|| [at(x - 2, y), at(x - 1, y)]),
                Some([at(x + 1, y), at(x + 2, y)]),
                (y >= 2).then(|| [at(x, y - 2), at(x, y - 1)]),
                Some([at(x, y + 1), at(x, y + 2)]),
            ];
            for label in candidates.into_iter().flatten() {
                if label[0].is_ascii_uppercase() && label[1].is_ascii_uppercase() {
                    let outer = x <= 2 || y <= 2 || x >= width - 3 || y >= height - 3;
                    labels.entry(label).or_default().push((p, outer));
                }
            }
        }
    }
    let mut portals = FxHashMap::default();
    for ends in labels.values() {
        if let [(a, a_outer), (b, _)] = ends[..] {
            let (da, db) = if a_outer { (-1, 1) } else { (1, -1) };
            portals.insert(a, (b, da));
            portals.insert(b, (a, db));
        }
    }
    Maze {
        open,
        portals,
        start: labels[b"AA"][0].0,
        end: labels[b"ZZ"][0].0,
    }
}

fn bfs(maze: &Maze, recursive: bool) -> usize {
    let mut seen = FxHashSet::default();
    let mut queue = VecDeque::from([(maze.start, 0i32, 0usize)]);
    seen.insert((maze.start, 0));
    while let Some((p, level, dist)) = queue.pop_front() {
        if p == maze.end && level == 0 {
            return dist;
        }
        let mut next: Vec<(Point, i32)> = p.neighbors().map(|n| (n, level)).collect();
        if let Some(&(to, delta)) = maze.portals.get(&p) {
            let new_level = if recursive { level + delta } else { 0 };
            if new_level >= 0 {
                next.push((to, new_level));
            }
        }
        for (n, l) in next {
            if maze.open.contains(&n) && seen.insert((n, l)) {
                queue.push_back((n, l, dist + 1));
            }
        }
    }
    unreachable!()
}

pub fn part1(maze: &Maze) -> usize {
    bfs(maze, false)
}

pub fn part2(maze: &Maze) -> usize {
    bfs(maze, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: [&str; 19] = [
        "         A           ",
        "         A           ",
        "  #######.#########  ",
        "  #######.........#  ",
        "  #######.#######.#  ",
        "  #######.#######.#  ",
        "  #######.#######.#  ",
        "  #####  B    ###.#  ",
        "BC...##  C    ###.#  ",
        "  ##.##       ###.#  ",
        "  ##...DE  F  ###.#  ",
        "  #####    G  ###.#  ",
        "  #########.#####.#  ",
        "DE..#######...###.#  ",
        "  #.#########.###.#  ",
        "FG..#########.....#  ",
        "  ###########.#####  ",
        "             Z       ",
        "             Z       ",
    ];

    #[test]
    fn examples() {
        let maze = parse(&EXAMPLE.join("\n"));
        assert_eq!(part1(&maze), 23);
        assert_eq!(part2(&maze), 26);
    }
}
