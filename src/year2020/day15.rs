//! # Day 15: Rambunctious Recitation
//!
//! The Van Eck sequence. A flat `Vec<u32>` maps each number to the turn it was last spoken
//! (0 = never), which is far faster than a hash map for 30 million turns.
fn play(input: &str, turns: u32) -> u32 {
    let start: Vec<u32> = input
        .trim()
        .split(',')
        .map(|s| s.trim().parse().unwrap())
        .collect();
    let mut last = vec![0u32; turns as usize];
    for (i, &n) in start[..start.len() - 1].iter().enumerate() {
        last[n as usize] = i as u32 + 1;
    }
    let mut current = *start.last().unwrap();
    for turn in start.len() as u32..turns {
        let prev = std::mem::replace(&mut last[current as usize], turn);
        current = if prev == 0 { 0 } else { turn - prev };
    }
    current
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    play(input, 2020)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    play(input, 30_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(play("0,3,6", 10), 0);
        assert_eq!(part1("0,3,6").to_string(), "436");
        assert_eq!(part1("1,3,2").to_string(), "1");
        assert_eq!(part1("3,1,2\n").to_string(), "1836");
        assert_eq!(part2("0,3,6").to_string(), "175594");
    }
}
