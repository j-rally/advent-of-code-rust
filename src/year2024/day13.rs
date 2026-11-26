//! # Day 13: Claw Contraption
//!
//! Each machine is a pair of linear equations; Cramer's rule gives the unique number of presses,
//! which only counts when both are whole numbers.
use regex::Regex;

pub fn parse(input: &str) -> Vec<Claw> {
    let button = Regex::new(r"X\+(\d+), Y\+(\d+)").unwrap();
    let prize = Regex::new(r"X=(\d+), Y=(\d+)").unwrap();
    let pair = |re: &Regex, line: &str| {
        let caps = re.captures(line).unwrap();
        (caps[1].parse().unwrap(), caps[2].parse().unwrap())
    };
    input
        .split("\n\n")
        .map(|block| {
            let lines = block.lines().collect::<Vec<_>>();
            Claw {
                button_a: pair(&button, lines[0]),
                button_b: pair(&button, lines[1]),
                prize: pair(&prize, lines[2]),
            }
        })
        .collect()
}

pub fn part1(claws: &[Claw]) -> u64 {
    claws.iter().map(|claw| claw.cheapest_cost(0, true)).sum()
}

pub fn part2(claws: &[Claw]) -> u64 {
    claws
        .iter()
        .map(|claw| claw.cheapest_cost(10000000000000, false))
        .sum()
}

/// One claw machine: the offsets of buttons A and B, and the prize position.
pub struct Claw {
    button_a: (f64, f64),
    button_b: (f64, f64),
    prize: (f64, f64),
}

impl Claw {
    fn cheapest_cost(&self, offset: u64, limit: bool) -> u64 {
        let prize = (self.prize.0 + offset as f64, self.prize.1 + offset as f64);
        let determinant = self.button_a.0 * self.button_b.1 - self.button_a.1 * self.button_b.0;

        let n1 = (prize.0 * self.button_b.1 - prize.1 * self.button_b.0) / determinant;

        let n2 = (prize.1 * self.button_a.0 - prize.0 * self.button_a.1) / determinant;

        if n1.fract() == 0.0 && n2.fract() == 0.0 {
            if limit {
                if (0..100).contains(&(n1 as u64)) && (0..100).contains(&(n2 as u64)) {
                    return 3 * n1 as u64 + n2 as u64;
                }
                unreachable!("Invalid input");
            } else {
                return 3 * n1 as u64 + n2 as u64;
            }
        }
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Button A: X+94, Y+34
Button B: X+22, Y+67
Prize: X=8400, Y=5400

Button A: X+26, Y+66
Button B: X+67, Y+21
Prize: X=12748, Y=12176

Button A: X+17, Y+86
Button B: X+84, Y+37
Prize: X=7870, Y=6450

Button A: X+69, Y+23
Button B: X+27, Y+71
Prize: X=18641, Y=10279";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 480);
    }

    #[test]
    fn part2_example() {
        // Only the second and fourth machines can be won.
        assert_eq!(part2(&parse(EXAMPLE)), 875318608908);
    }
}
