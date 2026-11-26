//! # Day 6: Tuning Trouble
//!
//! Sliding window with per-letter counts, tracking how many letters are duplicated.

pub fn parse(input: &str) -> Vec<u8> {
    input.trim().as_bytes().to_vec()
}

fn find(b: &[u8], n: usize) -> usize {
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

pub fn part1(input: &[u8]) -> impl std::fmt::Display + use<> {
    find(input, 4)
}

pub fn part2(input: &[u8]) -> impl std::fmt::Display + use<> {
    find(input, 14)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        assert_eq!(
            part1(&parse("mjqjpqmgbljsphdztnvjfqwrcgsmlb")).to_string(),
            "7"
        );
        assert_eq!(
            part1(&parse("bvwbjplbgvbhsrlpgdmjqwftvncz")).to_string(),
            "5"
        );
        assert_eq!(
            part1(&parse("zcfzfwzzqfrljwzlrfnpqdbhtmscgvjw")).to_string(),
            "11"
        );
        assert_eq!(
            part2(&parse("mjqjpqmgbljsphdztnvjfqwrcgsmlb")).to_string(),
            "19"
        );
        assert_eq!(
            part2(&parse("zcfzfwzzqfrljwzlrfnpqdbhtmscgvjw")).to_string(),
            "26"
        );
    }
}
