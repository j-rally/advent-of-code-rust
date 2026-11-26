//! # Day 6: Tuning Trouble
//!
//! Sliding window with per-letter counts, tracking how many letters are duplicated.

fn find(input: &str, n: usize) -> usize {
    let b = input.trim().as_bytes();
    let mut counts = [0u32; 256];
    let mut dups = 0;
    for i in 0..b.len() {
        counts[b[i] as usize] += 1;
        if counts[b[i] as usize] == 2 {
            dups += 1;
        }
        if i >= n {
            let c = b[i - n] as usize;
            counts[c] -= 1;
            if counts[c] == 1 {
                dups -= 1;
            }
        }
        if i + 1 >= n && dups == 0 {
            return i + 1;
        }
    }
    unreachable!()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    find(input, 4)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    find(input, 14)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(part1("mjqjpqmgbljsphdztnvjfqwrcgsmlb").to_string(), "7");
        assert_eq!(part1("bvwbjplbgvbhsrlpgdmjqwftvncz").to_string(), "5");
        assert_eq!(part1("zcfzfwzzqfrljwzlrfnpqdbhtmscgvjw").to_string(), "11");
        assert_eq!(part2("mjqjpqmgbljsphdztnvjfqwrcgsmlb").to_string(), "19");
        assert_eq!(part2("zcfzfwzzqfrljwzlrfnpqdbhtmscgvjw").to_string(), "26");
    }
}
