//! # Day 19: An Elephant Named Joseph
//!
//! Part 1 is the classic Josephus problem: `2 * (n - 2^k) + 1`. Part 2 (steal
//! from across the circle) has a closed form in terms of the largest power of
//! three not exceeding `n`.

/// The number of elves.
pub fn parse(input: &str) -> u64 {
    input.trim().parse().unwrap()
}

pub fn part1(&n: &u64) -> u64 {
    josephus(n)
}

pub fn part2(&n: &u64) -> u64 {
    across(n)
}

fn josephus(n: u64) -> u64 {
    let p = 1 << (63 - n.leading_zeros());
    2 * (n - p) + 1
}

fn across(n: u64) -> u64 {
    let mut p = 1;
    while p * 3 <= n {
        p *= 3;
    }
    if n == p {
        n
    } else if n - p <= p {
        n - p
    } else {
        2 * n - 3 * p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brute_across(n: usize) -> usize {
        let mut elves: Vec<usize> = (1..=n).collect();
        let mut i = 0;
        while elves.len() > 1 {
            let victim = (i + elves.len() / 2) % elves.len();
            elves.remove(victim);
            if victim > i {
                i += 1;
            }
            i %= elves.len();
        }
        elves[0]
    }

    #[test]
    fn examples() {
        assert_eq!(part1(&parse("5")), 3);
        assert_eq!(part2(&parse("5")), 2);
        for n in 1..200 {
            assert_eq!(across(n as u64), brute_across(n) as u64, "n = {n}");
        }
    }
}
