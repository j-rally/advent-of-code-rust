//! # Day 10: Monitoring Station
//!
//! Counts distinct reduced direction vectors from each asteroid. Part 2 groups the other
//! asteroids by direction, sorts by clockwise angle then distance, and sweeps round-robin.
use crate::util::point::Point;
use rustc_hash::FxHashMap;

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

/// Positions of every asteroid.
pub fn parse(input: &str) -> Vec<Point> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.trim()
                .bytes()
                .enumerate()
                .filter(|&(_, b)| b == b'#')
                .map(move |(x, _)| Point::new(x as i64, y as i64))
        })
        .collect()
}

/// The other asteroids, grouped by reduced direction from `from`.
fn groups(points: &[Point], from: Point) -> FxHashMap<Point, Vec<Point>> {
    let mut map: FxHashMap<_, Vec<_>> = FxHashMap::default();
    for &p in points {
        if p == from {
            continue;
        }
        let d = p - from;
        let g = gcd(d.x, d.y);
        map.entry(Point::new(d.x / g, d.y / g)).or_default().push(p);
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

pub fn part1(points: &[Point]) -> usize {
    station(points).1
}

fn vaporize_order(points: &[Point], from: Point) -> Vec<Point> {
    let mut lanes: Vec<(Point, Vec<Point>)> = groups(points, from).into_iter().collect();
    // Clockwise angle from "up" (negative y).
    let angle = |d: &Point| {
        let a = (d.x as f64).atan2(-d.y as f64);
        if a < 0.0 { a + std::f64::consts::TAU } else { a }
    };
    lanes.sort_by(|a, b| angle(&a.0).partial_cmp(&angle(&b.0)).unwrap());
    for (_, lane) in lanes.iter_mut() {
        // Farthest first, so pop() yields the nearest.
        lane.sort_by_key(|p| -p.manhattan_distance(&from));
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

pub fn part2(points: &[Point]) -> i64 {
    let (from, _) = station(points);
    let p = vaporize_order(points, from)[199];
    p.x * 100 + p.y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(".#..#\n.....\n#####\n....#\n...##")), 8);
        let map = ".#....#####...#..
##...##.#####..##
##...#...#.#####.
..#.....#...###..
..#.#.....#....##";
        let order = vaporize_order(&parse(map), Point::new(8, 3));
        let expected = [
            (8, 1),
            (9, 0),
            (9, 1),
            (10, 0),
            (9, 2),
            (11, 1),
            (12, 1),
            (11, 2),
            (15, 1),
        ]
        .map(|(x, y)| Point::new(x, y));
        assert_eq!(&order[..9], &expected);
    }
}
