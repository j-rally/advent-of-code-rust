//! # Day 17: Trick Shot
//!
//! With the target below the origin, the probe returns to y = 0 with velocity `-vy - 1`, so the
//! best shot is `vy = -y_min - 1` giving height `n(n+1)/2`. Part 2 simulates every candidate
//! velocity in the bounded range.

fn read_input(input: &str) -> [i32; 4] {
    let v: Vec<i32> = input
        .split(|c: char| !(c.is_ascii_digit() || c == '-'))
        .filter(|s| !s.is_empty() && *s != "-")
        .map(|s| s.parse().unwrap())
        .collect();
    [v[0], v[1], v[2], v[3]]
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let [_, _, y1, _] = read_input(input);
    let n = -y1 - 1;
    n * (n + 1) / 2
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let [x1, x2, y1, y2] = read_input(input);
    let mut count = 0;
    for vx0 in 1..=x2 {
        for vy0 in y1..=-y1 {
            let (mut x, mut y, mut vx, mut vy) = (0, 0, vx0, vy0);
            while x <= x2 && y >= y1 {
                if x >= x1 && y <= y2 {
                    count += 1;
                    break;
                }
                x += vx;
                y += vy;
                vx -= vx.signum();
                vy -= 1;
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "target area: x=20..30, y=-10..-5\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "45");
        assert_eq!(part2(EXAMPLE).to_string(), "112");
    }
}
