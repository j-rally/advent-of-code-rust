//! # Day 12: Rain Risk
//!
//! Both parts track a position and a direction vector; part 1 moves the ship with N/S/E/W,
//! part 2 moves the waypoint (the direction vector) instead. Turns rotate the vector.
/// Each instruction's action letter and value.
pub fn parse(input: &str) -> Vec<(u8, i32)> {
    input
        .split_ascii_whitespace()
        .map(|line| (line.as_bytes()[0], line[1..].parse().unwrap()))
        .collect()
}

fn navigate(instructions: &[(u8, i32)], waypoint: bool) -> i32 {
    let (mut x, mut y) = (0i32, 0i32);
    let (mut dx, mut dy) = if waypoint { (10, 1) } else { (1, 0) };
    for &(action, n) in instructions {
        let (mx, my) = match action {
            b'N' => (0, n),
            b'S' => (0, -n),
            b'E' => (n, 0),
            b'W' => (-n, 0),
            b'L' | b'R' => {
                let turns = (if action == b'L' { n / 90 } else { 4 - n / 90 }) % 4;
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

pub fn part1(instructions: &[(u8, i32)]) -> i32 {
    navigate(instructions, false)
}

pub fn part2(instructions: &[(u8, i32)]) -> i32 {
    navigate(instructions, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "F10\nN3\nF7\nR90\nF11\n";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 25);
        assert_eq!(part2(&parse(EXAMPLE)), 286);
    }
}
