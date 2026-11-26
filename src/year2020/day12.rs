//! # Day 12: Rain Risk
//!
//! Both parts track a position and a direction vector; part 1 moves the ship with N/S/E/W,
//! part 2 moves the waypoint (the direction vector) instead. Turns rotate the vector.
fn navigate(input: &str, waypoint: bool) -> i32 {
    let (mut x, mut y) = (0i32, 0i32);
    let (mut dx, mut dy) = if waypoint { (10, 1) } else { (1, 0) };
    for line in input.split_ascii_whitespace() {
        let (action, n) = line.split_at(1);
        let n: i32 = n.parse().unwrap();
        let (mx, my) = match action {
            "N" => (0, n),
            "S" => (0, -n),
            "E" => (n, 0),
            "W" => (-n, 0),
            "L" | "R" => {
                let turns = (if action == "L" { n / 90 } else { 4 - n / 90 }) % 4;
                for _ in 0..turns {
                    (dx, dy) = (-dy, dx);
                }
                (0, 0)
            }
            _ => {
                x += dx * n;
                y += dy * n;
                (0, 0)
            }
        };
        if waypoint {
            dx += mx;
            dy += my;
        } else {
            x += mx;
            y += my;
        }
    }
    x.abs() + y.abs()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    navigate(input, false)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    navigate(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "F10\nN3\nF7\nR90\nF11\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "25");
        assert_eq!(part2(EXAMPLE).to_string(), "286");
    }
}
