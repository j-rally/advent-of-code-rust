//! # Day 22: Grid Computing
//!
//! Part 1 counts viable pairs directly. Part 2 uses the structure of the
//! puzzle: BFS the single empty node (avoiding huge "wall" nodes) to the cell
//! left of the goal data, then each step left costs 5 moves of the hole.

use crate::util::grid::Grid;
use crate::util::parse::*;
use crate::util::point::Point;
use std::collections::VecDeque;

pub struct Node {
    pos: Point,
    size: u32,
    used: u32,
}

pub fn parse(input: &str) -> Vec<Node> {
    input
        .lines()
        .filter(|l| l.starts_with("/dev/grid"))
        .map(|line| {
            let n: Vec<u32> = line.iter_unsigned().collect();
            Node {
                pos: Point::new(n[0] as i64, n[1] as i64),
                size: n[2],
                used: n[3],
            }
        })
        .collect()
}

pub fn part1(nodes: &[Node]) -> usize {
    nodes
        .iter()
        .filter(|a| a.used > 0)
        .map(|a| {
            nodes
                .iter()
                .filter(|b| a.pos != b.pos && a.used <= b.size - b.used)
                .count()
        })
        .sum()
}

pub fn part2(nodes: &[Node]) -> usize {
    let w = nodes.iter().map(|n| n.pos.x).max().unwrap() + 1;
    let h = nodes.iter().map(|n| n.pos.y).max().unwrap() + 1;
    let empty = nodes.iter().find(|n| n.used == 0).unwrap();
    let mut wall = Grid::new(w, h, false);
    for n in nodes {
        wall[n.pos] = n.used > empty.size;
    }
    let goal = Point::new(w - 1, 0);
    let target = Point::new(w - 2, 0);
    let mut dist = wall.same_size_with(usize::MAX);
    dist[empty.pos] = 0;
    let mut queue = VecDeque::from([empty.pos]);
    while let Some(p) = queue.pop_front() {
        if p == target {
            break;
        }
        let d = dist[p];
        for next in p.neighbors() {
            if wall.get(next) == Some(&false) && next != goal && dist[next] == usize::MAX {
                dist[next] = d + 1;
                queue.push_back(next);
            }
        }
    }
    // Move the hole next to the goal, swap once, then 5 moves per remaining column.
    dist[target] + 1 + 5 * (w as usize - 2)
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
        assert_eq!(part2(&parse(EX)), 7);
    }
}
