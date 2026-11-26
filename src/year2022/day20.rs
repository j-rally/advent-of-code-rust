//! # Day 20: Grove Positioning System
//!
//! Keep a vector of original indices and move each one with remove/insert,
//! taking offsets modulo `n - 1`.

pub fn parse(input: &str) -> Vec<i64> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| l.parse().unwrap())
        .collect()
}

fn mix(input: &[i64], key: i64, rounds: usize) -> i64 {
    let nums: Vec<i64> = input.iter().map(|n| n * key).collect();
    let n = nums.len();
    let mut order: Vec<usize> = (0..n).collect();
    for _ in 0..rounds {
        for (i, &v) in nums.iter().enumerate() {
            let pos = order.iter().position(|&x| x == i).unwrap();
            order.remove(pos);
            let new = (pos as i64 + v).rem_euclid(n as i64 - 1) as usize;
            order.insert(new, i);
        }
    }
    let zero = order.iter().position(|&x| nums[x] == 0).unwrap();
    [1000, 2000, 3000]
        .iter()
        .map(|k| nums[order[(zero + k) % n]])
        .sum()
}

pub fn part1(input: &[i64]) -> impl std::fmt::Display + use<> {
    mix(input, 1, 1)
}

pub fn part2(input: &[i64]) -> impl std::fmt::Display + use<> {
    mix(input, 811_589_153, 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "1\n2\n-3\n3\n-2\n0\n4\n";

    #[test]
    fn example() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "3");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "1623178306");
    }
}
