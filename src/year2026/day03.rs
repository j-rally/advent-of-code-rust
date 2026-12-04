//! # Day 3: Foggy Forest
//!
//! Every grid-aligned square has exactly one top-left corner, so each tree is tried as the
//! top-left corner of squares of side 1, 2, 3, … until the far corner leaves the grid.

use crate::util::grid::Grid;
use crate::util::point::Point;

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

pub fn part1(grid: &Grid<u8>) -> usize {
    let tree = |p: Point| grid.get(p) == Some(&b'#');
    grid.enumerate()
        .filter(|&(_, &cell)| cell == b'#')
        .map(|(p, _)| {
            (1..)
                .map(|n| Point::new(p.x + n, p.y + n))
                .take_while(|&corner| grid.contains(corner))
                .filter(|&corner| {
                    tree(Point::new(corner.x, p.y))
                        && tree(Point::new(p.x, corner.y))
                        && tree(corner)
                })
                .count()
        })
        .sum()
}

/// Counts squares at any rotation, not just grid-aligned ones.
///
/// Any two trees `p` and `q` can be one side of a square. If that side is the vector
/// `(a, b) = q - p`, turning it 90° gives `(-b, a)`, and the other two corners are `q + (-b, a)`
/// and `p + (-b, a)`. For example, with the side `(3, 1)`:
///
/// ```text
/// .p...      p = (1, 0)
/// ....q      q = p + (3, 1) = (4, 1)
/// .....
/// s....      s = p + (-1, 3) = (0, 3)
/// ...r.      r = q + (-1, 3) = (3, 4)
/// ```
///
/// Part 1 is the special case `b == 0`: side `(n, 0)`, turned to `(0, n)`.
pub fn part2(grid: &Grid<u8>) -> usize {
    let tree = |p: Point| grid.get(p) == Some(&b'#');

    // Every tree, in reading order (row by row, left to right).
    let trees: Vec<Point> = grid
        .enumerate()
        .filter(|&(_, &cell)| cell == b'#')
        .map(|(p, _)| p)
        .collect();

    trees
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            // Only trees after `p` can be `q`: a side with b > 0 ends on a later row, and one
            // with b == 0 ends further right on the same row.
            trees[i + 1..]
                .iter()
                .filter(|&&q| {
                    // The side from p to q.
                    let (a, b) = (q.x - p.x, q.y - p.y);
                    // A square's four sides point in four directions 90° apart, and exactly one
                    // of them points right and not up (a > 0, b >= 0). Only accepting that one
                    // means each square is counted once instead of four times.
                    a > 0
                        && b >= 0
                        // The other two corners: q and p moved along the side turned 90°,
                        // (-b, a). Off-grid points aren't trees, so no bounds check is needed.
                        && tree(Point::new(q.x - b, q.y + a))
                        && tree(Point::new(p.x - b, p.y + a))
                })
                .count()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLES: [(&str, usize); 10] = [
        ("#...#\n.....\n.....\n.....\n#...#\n", 1),
        (".#..#\n.....\n.....\n.#..#\n.....\n", 1),
        (".....\n.....\n.##..\n.##..\n.....\n", 1),
        ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 1),
        ("#..#\n.##.\n.##.\n#..#\n", 2),
        ("#...#\n.....\n..#.#\n.....\n#.#.#\n", 2),
        (
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n",
            2,
        ),
        (".##..\n.##.#\n.....\n#.##.\n..##.\n", 2),
        ("#.#.#\n.....\n#.#.#\n.....\n#.#.#\n", 5),
        ("#####\n#####\n#####\n#####\n#####\n", 30),
    ];

    #[test]
    fn part1_examples() {
        for (map, expected) in EXAMPLES {
            assert_eq!(part1(&parse(map)), expected, "\n{map}");
        }
    }

    const ROTATED_EXAMPLES: [(&str, usize); 8] = [
        ("#...#\n.....\n.....\n.....\n#...#\n", 1),
        (".#...\n....#\n.....\n#....\n...#.\n", 1),
        ("..#..\n.....\n#...#\n.....\n..#..\n", 1),
        (
            "....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n",
            1,
        ),
        (
            "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n",
            6,
        ),
        (
            "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n",
            6,
        ),
        ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 5),
        (
            "#######\n#######\n#######\n#######\n#######\n#######\n#######\n",
            196,
        ),
    ];

    #[test]
    fn part2_examples() {
        for (map, expected) in ROTATED_EXAMPLES {
            assert_eq!(part2(&parse(map)), expected, "\n{map}");
        }
    }
}
