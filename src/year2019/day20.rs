//! # Day 20: Donut Maze
//!
//! Parses two-letter portal labels next to open tiles and classifies each as outer or inner.
//! BFS over the grid with portal jumps; part 2 adds a recursion level to the BFS state.
use rustc_hash::{FxHashMap, FxHashSet};
use std::collections::VecDeque;

type Point = (usize, usize);

struct Maze {
    open: FxHashSet<Point>,
    /// Portal tile -> (destination tile, level change).
    portals: FxHashMap<Point, (Point, i32)>,
    start: Point,
    end: Point,
}

fn read_input(input: &str) -> Maze {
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
            open.insert((x, y));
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
                    labels.entry(label).or_default().push(((x, y), outer));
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
    while let Some(((x, y), level, dist)) = queue.pop_front() {
        if (x, y) == maze.end && level == 0 {
            return dist;
        }
        let mut next = vec![
            ((x + 1, y), level),
            ((x - 1, y), level),
            ((x, y + 1), level),
            ((x, y - 1), level),
        ];
        if let Some(&(to, delta)) = maze.portals.get(&(x, y)) {
            let new_level = if recursive { level + delta } else { 0 };
            if new_level >= 0 {
                next.push((to, new_level));
            }
        }
        for (p, l) in next {
            if maze.open.contains(&p) && seen.insert((p, l)) {
                queue.push_back((p, l, dist + 1));
            }
        }
    }
    unreachable!()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    bfs(&read_input(input), false)
}

pub fn part2(input: &str) -> usize {
    bfs(&read_input(input), true)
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
        let input = EXAMPLE.join("\n");
        assert_eq!(part1(&input), 23);
        assert_eq!(part2(&input), 26);
    }
}
