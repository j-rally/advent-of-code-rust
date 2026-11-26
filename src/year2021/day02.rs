//! # Day 2: Dive!
//!
//! Fold the commands into a position. In part 2 the depth component of part 1 is exactly the
//! "aim", so a single pass computes both.

pub enum Command {
    Forward(i64),
    Down(i64),
    Up(i64),
}

pub fn parse(input: &str) -> Vec<Command> {
    let mut tokens = input.split_ascii_whitespace();
    let mut commands = Vec::new();
    while let (Some(cmd), Some(n)) = (tokens.next(), tokens.next()) {
        let n = n.parse().unwrap();
        commands.push(match cmd {
            "forward" => Command::Forward(n),
            "down" => Command::Down(n),
            "up" => Command::Up(n),
            _ => unreachable!(),
        });
    }
    commands
}

fn simulate(commands: &[Command]) -> (i64, i64, i64) {
    let (mut pos, mut aim, mut depth) = (0, 0, 0);
    for command in commands {
        match *command {
            Command::Forward(n) => {
                pos += n;
                depth += aim * n;
            }
            Command::Down(n) => aim += n,
            Command::Up(n) => aim -= n,
        }
    }
    (pos, aim, depth)
}

pub fn part1(input: &[Command]) -> impl std::fmt::Display + use<> {
    let (pos, aim, _) = simulate(input);
    pos * aim
}

pub fn part2(input: &[Command]) -> impl std::fmt::Display + use<> {
    let (pos, _, depth) = simulate(input);
    pos * depth
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "forward 5\ndown 5\nforward 8\nup 3\ndown 8\nforward 2\n";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "150");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "900");
    }
}
