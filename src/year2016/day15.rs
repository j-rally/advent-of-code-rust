//! # Day 15: Timing is Everything
//!
//! Sieve the discs one at a time (Chinese remainder style): once a start time
//! works for the first k discs, step by the product of their sizes.

use crate::util::parse::*;

/// Each disc's `(positions, starting position)`, top to bottom.
pub fn parse(input: &str) -> Vec<(u64, u64)> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            // [disc, positions, time, start position]
            let n: Vec<u64> = line.iter_unsigned().collect();
            (n[1], n[3])
        })
        .collect()
}

pub fn part1(discs: &[(u64, u64)]) -> u64 {
    solve(discs)
}

pub fn part2(discs: &[(u64, u64)]) -> u64 {
    let mut discs = discs.to_vec();
    discs.push((11, 0));
    solve(&discs)
}

/// First time at which a capsule falls through every disc.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let ex = "Disc #1 has 5 positions; at time=0, it is at position 4.\nDisc #2 has 2 positions; at time=0, it is at position 1.\n";
        assert_eq!(part1(&parse(ex)), 5);
    }
}
