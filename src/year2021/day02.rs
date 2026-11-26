//! # Day 2: Dive!
//!
//! Fold the commands into a position. In part 2 the depth component of part 1 is exactly the
//! "aim", so a single pass computes both.

fn simulate(input: &str) -> (i64, i64, i64) {
    let (mut pos, mut aim, mut depth) = (0, 0, 0);
    let mut tokens = input.split_ascii_whitespace();
    while let (Some(cmd), Some(n)) = (tokens.next(), tokens.next()) {
        let n: i64 = n.parse().unwrap();
        match cmd {
            "forward" => {
                pos += n;
                depth += aim * n;
            }
            "down" => aim += n,
            "up" => aim -= n,
            _ => unreachable!(),
        }
    }
    (pos, aim, depth)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let (pos, aim, _) = simulate(input);
    pos * aim
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let (pos, _, depth) = simulate(input);
    pos * depth
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "forward 5\ndown 5\nforward 8\nup 3\ndown 8\nforward 2\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "150");
        assert_eq!(part2(EXAMPLE).to_string(), "900");
    }
}
