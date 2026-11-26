//! # Day 24: Electromagnetic Moat
//!
//! Depth-first search over all bridges, with a bitmask of used components. A single search
//! records both the strongest bridge and the strongest of the longest bridges.

fn components(input: &str) -> Vec<(u32, u32)> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (a, b) = l.trim().split_once('/').unwrap();
            (a.parse().unwrap(), b.parse().unwrap())
        })
        .collect()
}

pub struct Best {
    strongest: u32,
    longest: (u32, u32),
}

fn dfs(parts: &[(u32, u32)], port: u32, used: u64, strength: u32, length: u32, best: &mut Best) {
    best.strongest = best.strongest.max(strength);
    best.longest = best.longest.max((length, strength));
    for (i, &(a, b)) in parts.iter().enumerate() {
        if used & (1 << i) != 0 {
            continue;
        }
        let other = if a == port {
            b
        } else if b == port {
            a
        } else {
            continue;
        };
        dfs(
            parts,
            other,
            used | 1 << i,
            strength + a + b,
            length + 1,
            best,
        );
    }
}

/// Runs the search once; both parts read their answer from the result.
pub fn parse(input: &str) -> Best {
    let parts = components(input);
    assert!(parts.len() <= 64, "too many components for a u64 mask");
    let mut best = Best {
        strongest: 0,
        longest: (0, 0),
    };
    dfs(&parts, 0, 0, 0, 0, &mut best);
    best
}

pub fn part1(best: &Best) -> u32 {
    best.strongest
}

pub fn part2(best: &Best) -> u32 {
    best.longest.1
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "0/2\n2/2\n2/3\n3/4\n3/5\n0/1\n10/1\n9/10\n";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 31);
        assert_eq!(part2(&parse(EXAMPLE)), 19);
    }
}
