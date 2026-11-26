//! # Day 15: Timing is Everything
//!
//! Sieve the discs one at a time (Chinese remainder style): once a start time
//! works for the first k discs, step by the product of their sizes.

fn read_input(input: &str) -> Vec<(u64, u64)> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let n: Vec<u64> = line
                .split(|c: char| !c.is_ascii_digit())
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            // [disc, positions, time, start position]
            (n[1], n[3])
        })
        .collect()
}

fn solve(discs: &[(u64, u64)]) -> u64 {
    let (mut t, mut step) = (0, 1);
    for (i, &(size, pos)) in discs.iter().enumerate() {
        while (pos + t + i as u64 + 1) % size != 0 {
            t += step;
        }
        step *= size;
    }
    t
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u64 {
    solve(&read_input(input))
}

pub fn part2(input: &str) -> u64 {
    let mut discs = read_input(input);
    discs.push((11, 0));
    solve(&discs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let ex = "Disc #1 has 5 positions; at time=0, it is at position 4.\nDisc #2 has 2 positions; at time=0, it is at position 1.\n";
        assert_eq!(part1(ex), 5);
    }
}
