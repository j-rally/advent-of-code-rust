//! # Day 13: Packet Scanners
//!
//! A scanner of range `r` is at the top every `2(r-1)` picoseconds. Part 2 tries delays in
//! order, checking the shortest periods first so most delays are rejected immediately.

fn read_input(input: &str) -> Vec<(u32, u32)> {
    let mut layers: Vec<(u32, u32)> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (d, r) = l.split_once(':').unwrap();
            let range: u32 = r.trim().parse().unwrap();
            (d.trim().parse().unwrap(), (2 * (range.max(1) - 1)).max(1))
        })
        .collect();
    layers.sort_unstable_by_key(|&(_, p)| p);
    layers
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    read_input(input)
        .iter()
        .filter(|&&(d, p)| d % p == 0)
        .map(|&(d, p)| d * (p / 2 + 1))
        .sum()
}

pub fn part2(input: &str) -> u32 {
    let layers = read_input(input);
    (0..)
        .find(|delay| layers.iter().all(|&(d, p)| (d + delay) % p != 0))
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let example = "0: 3\n1: 2\n4: 4\n6: 4\n";
        assert_eq!(part1(example), 24);
        assert_eq!(part2(example), 10);
    }
}
