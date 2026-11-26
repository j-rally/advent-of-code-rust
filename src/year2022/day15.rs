//! # Day 15: Beacon Exclusion Zone
//!
//! Part 1 merges the sensors' coverage intervals on one row. Part 2 intersects the
//! diagonal lines just outside each sensor's diamond and checks those few candidates.

use rustc_hash::FxHashSet;

struct Sensor {
    x: i64,
    y: i64,
    bx: i64,
    by: i64,
    r: i64,
}

fn read_input(input: &str) -> Vec<Sensor> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let n: Vec<i64> = l
                .split(|c: char| !(c.is_ascii_digit() || c == '-'))
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            let r = (n[0] - n[2]).abs() + (n[1] - n[3]).abs();
            Sensor {
                x: n[0],
                y: n[1],
                bx: n[2],
                by: n[3],
                r,
            }
        })
        .collect()
}

fn row_ranges(sensors: &[Sensor], row: i64) -> Vec<(i64, i64)> {
    let mut ranges: Vec<(i64, i64)> = sensors
        .iter()
        .filter_map(|s| {
            let half = s.r - (s.y - row).abs();
            (half >= 0).then_some((s.x - half, s.x + half))
        })
        .collect();
    ranges.sort_unstable();
    ranges
}

fn count_row(input: &str, row: i64) -> i64 {
    let sensors = read_input(input);
    let mut total = 0;
    let mut end = i64::MIN;
    for (a, b) in row_ranges(&sensors, row) {
        let a = a.max(end + 1);
        if b >= a {
            total += b - a + 1;
            end = b;
        }
    }
    let beacons: FxHashSet<i64> = sensors
        .iter()
        .filter(|s| s.by == row)
        .map(|s| s.bx)
        .collect();
    total - beacons.len() as i64
}

fn find(input: &str, limit: i64) -> i64 {
    let sensors = read_input(input);
    // Lines x + y = a and x - y = b just outside each diamond.
    let mut a_lines = Vec::new();
    let mut b_lines = Vec::new();
    for s in &sensors {
        a_lines.push(s.x + s.y + s.r + 1);
        a_lines.push(s.x + s.y - s.r - 1);
        b_lines.push(s.x - s.y + s.r + 1);
        b_lines.push(s.x - s.y - s.r - 1);
    }
    let ok = |x: i64, y: i64| {
        (0..=limit).contains(&x)
            && (0..=limit).contains(&y)
            && sensors
                .iter()
                .all(|s| (s.x - x).abs() + (s.y - y).abs() > s.r)
    };
    for &a in &a_lines {
        for &b in &b_lines {
            if (a + b) % 2 != 0 {
                continue;
            }
            let (x, y) = ((a + b) / 2, (a - b) / 2);
            if ok(x, y) {
                return x * 4_000_000 + y;
            }
        }
    }
    // Fallback for a gap touching the search area's border: scan rows.
    for y in 0..=limit {
        let mut x = 0;
        for (a, b) in row_ranges(&sensors, y) {
            if a > x {
                break;
            }
            x = x.max(b + 1);
        }
        if x <= limit {
            return x * 4_000_000 + y;
        }
    }
    unreachable!()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    count_row(input, 2_000_000)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    find(input, 4_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Sensor at x=2, y=18: closest beacon is at x=-2, y=15
Sensor at x=9, y=16: closest beacon is at x=10, y=16
Sensor at x=13, y=2: closest beacon is at x=15, y=3
Sensor at x=12, y=14: closest beacon is at x=10, y=16
Sensor at x=10, y=20: closest beacon is at x=10, y=16
Sensor at x=14, y=17: closest beacon is at x=10, y=16
Sensor at x=8, y=7: closest beacon is at x=2, y=10
Sensor at x=2, y=0: closest beacon is at x=2, y=10
Sensor at x=0, y=11: closest beacon is at x=2, y=10
Sensor at x=20, y=14: closest beacon is at x=25, y=17
Sensor at x=17, y=20: closest beacon is at x=21, y=22
Sensor at x=16, y=7: closest beacon is at x=15, y=3
Sensor at x=14, y=3: closest beacon is at x=15, y=3
Sensor at x=20, y=1: closest beacon is at x=15, y=3
";

    #[test]
    fn example() {
        assert_eq!(count_row(EXAMPLE, 10), 26);
        assert_eq!(find(EXAMPLE, 20), 56000011);
    }
}
