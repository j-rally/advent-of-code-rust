//! # Day 25: Combo Breaker
//!
//! Find the card's loop size with baby-step giant-step (discrete log base 7 modulo
//! 20201227), then raise the door's public key to that power.
use rustc_hash::FxHashMap;

const MOD: u64 = 20_201_227;

fn pow(mut base: u64, mut exp: u64) -> u64 {
    let mut result = 1;
    base %= MOD;
    while exp > 0 {
        if exp & 1 == 1 {
            result = result * base % MOD;
        }
        base = base * base % MOD;
        exp >>= 1;
    }
    result
}

/// Smallest `x` with `7^x == target (mod MOD)`.
fn discrete_log(target: u64) -> u64 {
    let m = (MOD as f64).sqrt().ceil() as u64;
    let mut table = FxHashMap::default();
    let mut e = 1;
    for j in 0..m {
        table.entry(e).or_insert(j);
        e = e * 7 % MOD;
    }
    // factor = 7^(-m) via Fermat's little theorem.
    let factor = pow(pow(7, m), MOD - 2);
    let mut gamma = target;
    for i in 0..m {
        if let Some(&j) = table.get(&gamma) {
            return i * m + j;
        }
        gamma = gamma * factor % MOD;
    }
    unreachable!()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let mut keys = input
        .split_ascii_whitespace()
        .map(|s| s.parse::<u64>().unwrap());
    let (card, door) = (keys.next().unwrap(), keys.next().unwrap());
    pow(door, discrete_log(card))
}

pub fn part2(_input: &str) -> impl std::fmt::Display + use<> {
    "Merry Christmas!"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(discrete_log(5764801), 8);
        assert_eq!(discrete_log(17807724), 11);
        assert_eq!(part1("5764801\n17807724\n").to_string(), "14897079");
    }
}
