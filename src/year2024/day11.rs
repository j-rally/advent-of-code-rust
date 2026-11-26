//! # Day 11: Plutonian Pebbles
//!
//! Stones evolve independently, so a memoised recursion on `(stone, blinks left)` counts the
//! stones each one becomes.

/// The engraved numbers on the initial stones.
pub fn parse(input: &str) -> Vec<u128> {
    input
        .lines()
        .next()
        .unwrap()
        .split(' ')
        .map(|s| s.parse().unwrap())
        .collect()
}

pub fn part1(stones: &[u128]) -> u128 {
    solve(stones, 25)
}

pub fn part2(stones: &[u128]) -> u128 {
    solve(stones, 75)
}

fn solve(stones: &[u128], iterations: usize) -> u128 {
    stones.iter().map(|&stone| s(stone, iterations)).sum()
}

#[cached::proc_macro::cached]
fn s(stone: u128, iterations: usize) -> u128 {
    if iterations == 0 {
        return 1;
    }
    if stone == 0 {
        return s(1, iterations - 1);
    }
    let stone_string = stone.to_string();
    if stone_string.len() % 2 == 0 {
        let (left, right) = stone_string.split_at(stone_string.len() / 2);
        return s(left.parse::<u128>().unwrap(), iterations - 1)
            + s(right.parse::<u128>().unwrap(), iterations - 1);
    }
    s(stone * 2024, iterations - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse("125 17")), 55312);
    }
}
