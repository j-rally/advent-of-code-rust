//! # Day 3: Squares With Three Sides
//!
//! A triangle is valid when the sum of the two smaller sides exceeds the
//! largest. Part 2 reads the numbers column-wise in groups of three rows.

fn nums(input: &str) -> Vec<u32> {
    input
        .split_ascii_whitespace()
        .map(|s| s.parse().unwrap())
        .collect()
}

fn valid(t: [u32; 3]) -> bool {
    let mut t = t;
    t.sort_unstable();
    t[0] + t[1] > t[2]
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    nums(input)
        .chunks_exact(3)
        .filter(|c| valid([c[0], c[1], c[2]]))
        .count()
}

pub fn part2(input: &str) -> usize {
    nums(input)
        .chunks_exact(9)
        .map(|c| {
            (0..3)
                .filter(|&i| valid([c[i], c[i + 3], c[i + 6]]))
                .count()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("5 10 25"), 0);
        assert_eq!(part1("3 4 5"), 1);
        let ex = "101 301 501\n102 302 502\n103 303 503\n201 401 601\n202 402 602\n203 403 603\n";
        assert_eq!(part2(ex), 6);
    }
}
