//! # Day 22: Monkey Market
//!
//! Part 1 runs the pseudorandom generator 2000 times per buyer. Part 2 records, per buyer, the
//! price after the first occurrence of each sequence of four changes, and sums those over buyers
//! to find the best sequence.
use std::collections::HashMap;

/// Each buyer's initial secret number.
pub fn parse(input: &str) -> Vec<i64> {
    input.lines().map(|l| l.parse().unwrap()).collect()
}

pub fn part1(secrets: &[i64]) -> i64 {
    secrets
        .iter()
        .map(|&secret| (0..2000).fold(secret, |secret, _| generate_secret(secret)))
        .sum()
}

pub fn part2(secrets: &[i64]) -> i64 {
    let mut total_amounts: HashMap<[i64; 4], i64> = HashMap::new();

    for &secret in secrets {
        let mut secret = secret;
        let mut deltas_to_cost: HashMap<[i64; 4], i64> = HashMap::with_capacity(2000);
        let mut costs = Vec::with_capacity(2010);
        costs.push(price_of_secret(secret));
        for i in 0..=2000 {
            secret = generate_secret(secret);
            costs.push(price_of_secret(secret));
            if i >= 3 {
                let slice = &costs[i - 3..=(i + 1)];
                // get difference between each element in slice
                let array = [
                    slice[1] - slice[0],
                    slice[2] - slice[1],
                    slice[3] - slice[2],
                    slice[4] - slice[3],
                ];
                // only the first occurrence of a sequence counts
                deltas_to_cost
                    .entry(array)
                    .or_insert(price_of_secret(secret));
            }
        }
        for (key, value) in deltas_to_cost {
            *total_amounts.entry(key).or_insert(0) += value;
        }
    }

    *total_amounts.values().max().unwrap()
}

fn price_of_secret(secret: i64) -> i64 {
    secret % 10
}

fn generate_secret(curr: i64) -> i64 {
    let res = mix_and_prune(curr, curr * 64);
    let res2 = mix_and_prune(res, res / 32);
    mix_and_prune(res2, res2 * 2048)
}

fn mix_and_prune(secret: i64, new_secret: i64) -> i64 {
    prune_secret(mix_secret(secret, new_secret))
}

fn prune_secret(new_secret: i64) -> i64 {
    new_secret % 16777216
}

fn mix_secret(secret: i64, new_secret: i64) -> i64 {
    secret ^ new_secret
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse("1\n10\n100\n2024")), 37327623);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse("1\n2\n3\n2024")), 23);
    }

    #[test]
    fn mix() {
        assert_eq!(mix_secret(42, 15), 37);
    }
}
