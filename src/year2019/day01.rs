//! # Day 1: The Tyranny of the Rocket Equation
//!
//! Fuel is `mass / 3 - 2`; part 2 repeats that on the fuel itself until it reaches zero.

pub fn parse(input: &str) -> Vec<u32> {
    input
        .lines()
        .map(|line| line.trim().parse().unwrap())
        .collect()
}

pub fn part1(masses: &[u32]) -> u32 {
    masses.iter().map(|&mass| mass / 3 - 2).sum()
}

pub fn part2(masses: &[u32]) -> u32 {
    masses
        .iter()
        .map(|&mass| {
            let mut fuel = 0;
            let mut remaining_mass = mass;
            loop {
                let fuel_needed = (remaining_mass / 3).saturating_sub(2);
                if fuel_needed == 0 {
                    break;
                }
                fuel += fuel_needed;
                remaining_mass = fuel_needed;
            }
            fuel
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "100756";

    #[test]
    fn part1_test() {
        assert_eq!(part1(&parse(EXAMPLE)), 33583);
    }

    #[test]
    fn part2_test() {
        assert_eq!(part2(&parse(EXAMPLE)), 50346);
    }
}
