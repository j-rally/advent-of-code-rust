//! # Day 1: Dusty Shed

/// Parsed once, then shared by both parts.
pub fn parse(input: &str) -> Vec<&str> {
    input.lines().collect()
}

pub fn part1(input: &[&str]) -> usize {
    let mut sum = 1;
    let ids = input
        .iter()
        .map(|line| line.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    sum *= ids.iter().take(3).sum::<usize>();
    sum
}

pub fn part2(input: &[&str]) -> usize {
    input.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;

    #[test]
    #[ignore = "fill in the expected example answer"]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 0);
    }

    #[test]
    #[ignore = "fill in the expected example answer"]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 0);
    }
}
