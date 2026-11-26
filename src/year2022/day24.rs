//! # Day 24: Blizzard Basin
//!
//! Breadth-first expansion of the set of reachable cells minute by minute. A cell
//! is free at time t if no blizzard, traced back t steps along its row/column, starts there.

use crate::util::grid::Grid;
use crate::util::point::Point;

/// The valley without its surrounding walls.
pub struct Valley {
    cells: Grid<u8>,
}

pub fn parse(input: &str) -> Valley {
    let full = Grid::parse(input);
    let (w, h) = (full.width - 2, full.height - 2);
    let mut cells = Grid::new(w, h, b'.');
    for p in cells.points() {
        cells[p] = full[p + Point::new(1, 1)];
    }
    Valley { cells }
}

impl Valley {
    fn free(&self, p: Point, t: i64) -> bool {
        let (w, h) = (self.cells.width, self.cells.height);
        let at = |x: i64, y: i64| self.cells[Point::new(x.rem_euclid(w), y.rem_euclid(h))];
        at(p.x - t, p.y) != b'>'
            && at(p.x + t, p.y) != b'<'
            && at(p.x, p.y - t) != b'v'
            && at(p.x, p.y + t) != b'^'
    }

    /// Minutes needed to go from one end to the other starting at `time`.
    /// `forward` goes top-left entrance to bottom-right exit.
    fn cross(&self, time: i64, forward: bool) -> i64 {
        let bottom_right = Point::new(self.cells.width - 1, self.cells.height - 1);
        let top_left = Point::new(0, 0);
        // The entrance cell is adjacent to the waiting position outside the valley.
        let (entry, goal) = if forward {
            (top_left, bottom_right)
        } else {
            (bottom_right, top_left)
        };
        let mut reach = self.cells.same_size_with(false);
        let mut t = time;
        loop {
            t += 1;
            let mut next = reach.same_size_with(false);
            for p in reach.points() {
                let near = reach[p] || p.neighbors().any(|n| reach.get(n) == Some(&true));
                if (near || p == entry) && self.free(p, t) {
                    next[p] = true;
                }
            }
            reach = next;
            if reach[goal] {
                return t + 1;
            }
        }
    }
}

pub fn part1(input: &Valley) -> impl std::fmt::Display + use<> {
    input.cross(0, true)
}

pub fn part2(v: &Valley) -> impl std::fmt::Display + use<> {
    let t = v.cross(0, true);
    let t = v.cross(t, false);
    v.cross(t, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "#.######\n#>>.<^<#\n#.<..<<#\n#>v.><>#\n#<^v^^>#\n######.#\n";

    #[test]
    fn example() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "18");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "54");
    }
}
