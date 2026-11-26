//! # Day 22: Grid Computing
//!
//! Part 1 counts viable pairs directly. Part 2 uses the structure of the
//! puzzle: BFS the single empty node (avoiding huge "wall" nodes) to the cell
//! left of the goal data, then each step left costs 5 moves of the hole.

use std::collections::VecDeque;

struct Node {
    x: usize,
    y: usize,
    size: u32,
    used: u32,
}

fn read_input(input: &str) -> Vec<Node> {
    input
        .lines()
        .filter(|l| l.starts_with("/dev/grid"))
        .map(|line| {
            let n: Vec<u32> = line
                .split(|c: char| !c.is_ascii_digit())
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            Node {
                x: n[0] as usize,
                y: n[1] as usize,
                size: n[2],
                used: n[3],
            }
        })
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let nodes = read_input(input);
    nodes
        .iter()
        .filter(|a| a.used > 0)
        .map(|a| {
            nodes
                .iter()
                .filter(|b| (a.x, a.y) != (b.x, b.y) && a.used <= b.size - b.used)
                .count()
        })
        .sum()
}

pub fn part2(input: &str) -> usize {
    let nodes = read_input(input);
    let w = nodes.iter().map(|n| n.x).max().unwrap() + 1;
    let h = nodes.iter().map(|n| n.y).max().unwrap() + 1;
    let empty = nodes.iter().find(|n| n.used == 0).unwrap();
    let mut wall = vec![vec![false; w]; h];
    for n in &nodes {
        wall[n.y][n.x] = n.used > empty.size;
    }
    let goal = (w - 1, 0);
    let target = (w - 2, 0);
    let mut dist = vec![vec![usize::MAX; w]; h];
    dist[empty.y][empty.x] = 0;
    let mut queue = VecDeque::from([(empty.x, empty.y)]);
    while let Some((x, y)) = queue.pop_front() {
        if (x, y) == target {
            break;
        }
        let d = dist[y][x];
        let mut try_push = |nx: usize, ny: usize| {
            if nx < w && ny < h && !wall[ny][nx] && (nx, ny) != goal && dist[ny][nx] == usize::MAX {
                dist[ny][nx] = d + 1;
                queue.push_back((nx, ny));
            }
        };
        try_push(x + 1, y);
        try_push(x, y + 1);
        if x > 0 {
            try_push(x - 1, y);
        }
        if y > 0 {
            try_push(x, y - 1);
        }
    }
    // Move the hole next to the goal, swap once, then 5 moves per remaining column.
    dist[target.1][target.0] + 1 + 5 * (w - 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "root@ebhq-gridcenter# df -h\nFilesystem            Size  Used  Avail  Use%\n\
/dev/grid/node-x0-y0   10T    8T     2T   80%\n\
/dev/grid/node-x0-y1   11T    6T     5T   54%\n\
/dev/grid/node-x0-y2   32T   28T     4T   87%\n\
/dev/grid/node-x1-y0    9T    7T     2T   77%\n\
/dev/grid/node-x1-y1    8T    0T     8T    0%\n\
/dev/grid/node-x1-y2   11T    7T     4T   63%\n\
/dev/grid/node-x2-y0   10T    6T     4T   60%\n\
/dev/grid/node-x2-y1    9T    8T     1T   88%\n\
/dev/grid/node-x2-y2    9T    6T     3T   66%\n";

    #[test]
    fn examples() {
        assert_eq!(part2(EX), 7);
    }
}
