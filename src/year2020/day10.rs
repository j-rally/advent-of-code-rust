//! # Day 10: Adapter Array
//!
//! Sort the adapters (plus the outlet and device). Part 1 counts the gaps; part 2 is a DP
//! where each adapter's arrangement count is the sum over predecessors within 3 jolts.
fn chain(input: &str) -> Vec<u64> {
    let mut v: Vec<u64> = input
        .split_ascii_whitespace()
        .map(|s| s.parse().unwrap())
        .collect();
    v.push(0);
    v.sort_unstable();
    v.push(v.last().unwrap() + 3);
    v
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let v = chain(input);
    let mut diffs = [0u64; 4];
    for w in v.windows(2) {
        diffs[(w[1] - w[0]) as usize] += 1;
    }
    diffs[1] * diffs[3]
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let v = chain(input);
    let mut ways = vec![0u64; v.len()];
    ways[0] = 1;
    for i in 1..v.len() {
        ways[i] = (i.saturating_sub(3)..i)
            .filter(|&j| v[i] - v[j] <= 3)
            .map(|j| ways[j])
            .sum();
    }
    *ways.last().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: &str = "16 10 15 5 1 11 7 19 6 12 4";
    const LARGE: &str =
        "28 33 18 42 31 14 46 20 48 47 24 23 49 45 19 38 39 11 1 32 25 35 8 17 7 9 4 2 34 10 3";

    #[test]
    fn examples() {
        assert_eq!(part1(SMALL).to_string(), "35");
        assert_eq!(part1(LARGE).to_string(), "220");
        assert_eq!(part2(SMALL).to_string(), "8");
        assert_eq!(part2(LARGE).to_string(), "19208");
    }
}
