//! # Day 17: Two Steps Forward
//!
//! Explore the 4x4 vault breadth-first; the path itself is the state and the
//! MD5 of passcode+path decides which doors are open. BFS finds the shortest
//! path first and the last path to reach the vault is the longest.

use crate::util::point::{DOWN, LEFT, ORIGIN, Point, RIGHT, UP};
use md5::{Digest, Md5};

const VAULT: Point = Point::new(3, 3);

/// The passcode.
pub fn parse(input: &str) -> &str {
    input.trim()
}

pub fn part1(passcode: &str) -> String {
    explore(passcode).0
}

pub fn part2(passcode: &str) -> usize {
    explore(passcode).1
}

/// The shortest path to the vault and the length of the longest one.
fn explore(passcode: &str) -> (String, usize) {
    let mut shortest = None;
    let mut longest = 0;
    let mut frontier = vec![(ORIGIN, String::new())];
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for (pos, path) in frontier {
            if pos == VAULT {
                shortest.get_or_insert_with(|| path.clone());
                longest = longest.max(path.len());
                continue;
            }
            let mut h = Md5::new();
            h.update(passcode.as_bytes());
            h.update(path.as_bytes());
            let d = h.finalize();
            let nibbles = [d[0] >> 4, d[0] & 0xf, d[1] >> 4, d[1] & 0xf];
            for (k, (dir, step)) in [('U', UP), ('D', DOWN), ('L', LEFT), ('R', RIGHT)]
                .into_iter()
                .enumerate()
            {
                let n = pos + step;
                if nibbles[k] > 10 && (0..4).contains(&n.x) && (0..4).contains(&n.y) {
                    let mut p = path.clone();
                    p.push(dir);
                    next.push((n, p));
                }
            }
        }
        frontier = next;
    }
    (shortest.unwrap_or_default(), longest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(explore(parse("ihgpwlah")), ("DDRRRD".to_string(), 370));
        assert_eq!(
            explore(parse("kglvqrro")),
            ("DDUDRLRRUDRD".to_string(), 492)
        );
        assert_eq!(
            explore(parse("ulqzkmiv")),
            ("DRURDRUDDLLDLUURRDULRLDUUDDDRR".to_string(), 830)
        );
    }
}
