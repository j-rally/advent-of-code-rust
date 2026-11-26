//! # Day 11: Hex Ed
//!
//! Walk the hex grid in axial coordinates; the distance from the origin is
//! `(|q| + |r| + |q + r|) / 2`. Part 2 tracks the maximum along the way.

/// Walks the path once, returning the final and the furthest distance from the start.
pub fn parse(input: &str) -> (i32, i32) {
    let (mut q, mut r) = (0i32, 0i32);
    let mut furthest = 0;
    let dist = |q: i32, r: i32| (q.abs() + r.abs() + (q + r).abs()) / 2;
    for step in input.trim().split(',') {
        let (dq, dr) = match step.trim() {
            "n" => (0, -1),
            "s" => (0, 1),
            "ne" => (1, -1),
            "sw" => (-1, 1),
            "nw" => (-1, 0),
            "se" => (1, 0),
            other => panic!("unknown direction {other}"),
        };
        q += dq;
        r += dr;
        furthest = furthest.max(dist(q, r));
    }
    (dist(q, r), furthest)
}

pub fn part1(&(last, _): &(i32, i32)) -> i32 {
    last
}

pub fn part2(&(_, furthest): &(i32, i32)) -> i32 {
    furthest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(&parse("ne,ne,ne")), 3);
        assert_eq!(part1(&parse("ne,ne,sw,sw")), 0);
        assert_eq!(part1(&parse("ne,ne,s,s")), 2);
        assert_eq!(part1(&parse("se,sw,se,sw,sw")), 3);
        assert_eq!(part2(&parse("ne,ne,sw,sw")), 2);
    }
}
