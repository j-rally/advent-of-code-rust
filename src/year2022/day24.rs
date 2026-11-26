//! # Day 24: Blizzard Basin
//!
//! Breadth-first expansion of the set of reachable cells minute by minute. A cell
//! is free at time t if no blizzard, traced back t steps along its row/column, starts there.

struct Valley {
    cells: Vec<Vec<u8>>,
    h: usize,
    w: usize,
}

fn read_input(input: &str) -> Valley {
    let lines: Vec<&[u8]> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::as_bytes)
        .collect();
    let cells: Vec<Vec<u8>> = lines[1..lines.len() - 1]
        .iter()
        .map(|l| l[1..l.len() - 1].to_vec())
        .collect();
    let (h, w) = (cells.len(), cells[0].len());
    Valley { cells, h, w }
}

impl Valley {
    fn free(&self, r: usize, c: usize, t: usize) -> bool {
        let (h, w) = (self.h, self.w);
        self.cells[r][(c + w - t % w) % w] != b'>'
            && self.cells[r][(c + t) % w] != b'<'
            && self.cells[(r + h - t % h) % h][c] != b'v'
            && self.cells[(r + t) % h][c] != b'^'
    }

    /// Minutes needed to go from one end to the other starting at `time`.
    /// `forward` goes top-left entrance to bottom-right exit.
    fn cross(&self, time: usize, forward: bool) -> usize {
        let (h, w) = (self.h, self.w);
        let (goal_r, goal_c) = if forward { (h - 1, w - 1) } else { (0, 0) };
        let mut reach = vec![vec![false; w]; h];
        let mut t = time;
        loop {
            t += 1;
            let mut next = vec![vec![false; w]; h];
            for r in 0..h {
                for c in 0..w {
                    let near = reach[r][c]
                        || (r > 0 && reach[r - 1][c])
                        || (r + 1 < h && reach[r + 1][c])
                        || (c > 0 && reach[r][c - 1])
                        || (c + 1 < w && reach[r][c + 1]);
                    // The entrance cell is adjacent to the waiting position outside the valley.
                    let entry = if forward {
                        r == 0 && c == 0
                    } else {
                        r == h - 1 && c == w - 1
                    };
                    if (near || entry) && self.free(r, c, t) {
                        next[r][c] = true;
                    }
                }
            }
            reach = next;
            if reach[goal_r][goal_c] {
                return t + 1;
            }
        }
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    read_input(input).cross(0, true)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let v = read_input(input);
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
        assert_eq!(part1(EXAMPLE).to_string(), "18");
        assert_eq!(part2(EXAMPLE).to_string(), "54");
    }
}
