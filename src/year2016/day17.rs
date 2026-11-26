//! # Day 17: Two Steps Forward
//!
//! Explore the 4x4 vault breadth-first; the path itself is the state and the
//! MD5 of passcode+path decides which doors are open. BFS finds the shortest
//! path first and the last path to reach the vault is the longest.

use md5::{Digest, Md5};

fn explore(passcode: &str) -> (String, usize) {
    let passcode = passcode.trim();
    let mut shortest = None;
    let mut longest = 0;
    let mut frontier = vec![(0i32, 0i32, String::new())];
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for (x, y, path) in frontier {
            if (x, y) == (3, 3) {
                shortest.get_or_insert_with(|| path.clone());
                longest = longest.max(path.len());
                continue;
            }
            let mut h = Md5::new();
            h.update(passcode.as_bytes());
            h.update(path.as_bytes());
            let d = h.finalize();
            let nibbles = [d[0] >> 4, d[0] & 0xf, d[1] >> 4, d[1] & 0xf];
            for (k, (dir, dx, dy)) in [('U', 0, -1), ('D', 0, 1), ('L', -1, 0), ('R', 1, 0)]
                .into_iter()
                .enumerate()
            {
                let (nx, ny) = (x + dx, y + dy);
                if nibbles[k] > 10 && (0..4).contains(&nx) && (0..4).contains(&ny) {
                    let mut p = path.clone();
                    p.push(dir);
                    next.push((nx, ny, p));
                }
            }
        }
        frontier = next;
    }
    (shortest.unwrap_or_default(), longest)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> String {
    explore(input).0
}

pub fn part2(input: &str) -> usize {
    explore(input).1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(explore("ihgpwlah"), ("DDRRRD".to_string(), 370));
        assert_eq!(explore("kglvqrro"), ("DDUDRLRRUDRD".to_string(), 492));
        assert_eq!(
            explore("ulqzkmiv"),
            ("DRURDRUDDLLDLUURRDULRLDUUDDDRR".to_string(), 830)
        );
    }
}
