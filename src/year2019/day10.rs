//! # Day 10: Monitoring Station
//!
//! Counts distinct reduced direction vectors from each asteroid. Part 2 groups the other
//! asteroids by direction, sorts by clockwise angle then distance, and sweeps round-robin.
use rustc_hash::FxHashMap;

type Point = (i64, i64);

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

fn read_input(input: &str) -> Vec<Point> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.trim()
                .bytes()
                .enumerate()
                .filter(|&(_, b)| b == b'#')
                .map(move |(x, _)| (x as i64, y as i64))
        })
        .collect()
}

fn groups(points: &[Point], from: Point) -> FxHashMap<Point, Vec<Point>> {
    let mut map: FxHashMap<_, Vec<_>> = FxHashMap::default();
    for &p in points {
        if p == from {
            continue;
        }
        let (dx, dy) = (p.0 - from.0, p.1 - from.1);
        let g = gcd(dx, dy);
        map.entry((dx / g, dy / g)).or_default().push(p);
    }
    map
}

fn station(points: &[Point]) -> (Point, usize) {
    points
        .iter()
        .map(|&p| (p, groups(points, p).len()))
        .max_by_key(|&(_, n)| n)
        .unwrap()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    station(&read_input(input)).1
}

fn vaporize_order(points: &[Point], from: Point) -> Vec<Point> {
    let mut lanes: Vec<(Point, Vec<Point>)> = groups(points, from).into_iter().collect();
    // Clockwise angle from "up" (negative y).
    let angle = |&(dx, dy): &Point| {
        let a = (dx as f64).atan2(-dy as f64);
        if a < 0.0 {
            a + std::f64::consts::TAU
        } else {
            a
        }
    };
    lanes.sort_by(|a, b| angle(&a.0).partial_cmp(&angle(&b.0)).unwrap());
    for (_, lane) in lanes.iter_mut() {
        // Farthest first, so pop() yields the nearest.
        lane.sort_by_key(|p| -((p.0 - from.0).abs() + (p.1 - from.1).abs()));
    }
    let mut order = Vec::new();
    loop {
        let mut any = false;
        for (_, lane) in lanes.iter_mut() {
            if let Some(p) = lane.pop() {
                order.push(p);
                any = true;
            }
        }
        if !any {
            return order;
        }
    }
}

pub fn part2(input: &str) -> i64 {
    let points = read_input(input);
    let (from, _) = station(&points);
    let p = vaporize_order(&points, from)[199];
    p.0 * 100 + p.1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(".#..#\n.....\n#####\n....#\n...##"), 8);
        let map = ".#....#####...#..
##...##.#####..##
##...#...#.#####.
..#.....#...###..
..#.#.....#....##";
        let order = vaporize_order(&read_input(map), (8, 3));
        assert_eq!(
            &order[..9],
            &[
                (8, 1),
                (9, 0),
                (9, 1),
                (10, 0),
                (9, 2),
                (11, 1),
                (12, 1),
                (11, 2),
                (15, 1)
            ]
        );
    }
}
