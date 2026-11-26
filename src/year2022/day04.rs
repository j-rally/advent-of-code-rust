//! # Day 4: Camp Cleanup
//!
//! Parse four numbers per line and compare the interval endpoints directly.

pub fn parse(input: &str) -> Vec<[u32; 4]> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let mut it = l.trim().split(['-', ',']).map(|n| n.parse().unwrap());
            [
                it.next().unwrap(),
                it.next().unwrap(),
                it.next().unwrap(),
                it.next().unwrap(),
            ]
        })
        .collect()
}

pub fn part1(input: &[[u32; 4]]) -> impl std::fmt::Display + use<> {
    input
        .iter()
        .filter(|[a, b, c, d]| (a <= c && d <= b) || (c <= a && b <= d))
        .count()
}

pub fn part2(input: &[[u32; 4]]) -> impl std::fmt::Display + use<> {
    input.iter().filter(|[a, b, c, d]| a <= d && c <= b).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "2-4,6-8\n2-3,4-5\n5-7,7-9\n2-8,3-7\n6-6,4-6\n2-6,4-8\n";

    #[test]
    fn example() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "2");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "4");
    }
}
