//! # Day 9: Stream Processing
//!
//! A single pass state machine: track group depth for the score, and count non-cancelled
//! characters inside garbage for part 2.

fn solve(input: &str) -> (u32, u32) {
    let mut bytes = input.trim().bytes();
    let (mut depth, mut score, mut garbage_count) = (0, 0, 0);
    let mut garbage = false;
    while let Some(b) = bytes.next() {
        if garbage {
            match b {
                b'!' => {
                    bytes.next();
                }
                b'>' => garbage = false,
                _ => garbage_count += 1,
            }
        } else {
            match b {
                b'{' => {
                    depth += 1;
                    score += depth;
                }
                b'}' => depth -= 1,
                b'<' => garbage = true,
                _ => {}
            }
        }
    }
    (score, garbage_count)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    solve(input).0
}

pub fn part2(input: &str) -> u32 {
    solve(input).1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("{}"), 1);
        assert_eq!(part1("{{{}}}"), 6);
        assert_eq!(part1("{{},{}}"), 5);
        assert_eq!(part1("{{<ab>},{<ab>},{<ab>},{<ab>}}"), 9);
        assert_eq!(part1("{{<!!>},{<!!>},{<!!>},{<!!>}}"), 9);
        assert_eq!(part1("{{<a!>},{<a!>},{<a!>},{<ab>}}"), 3);
        assert_eq!(part2("<>"), 0);
        assert_eq!(part2("<random characters>"), 17);
        assert_eq!(part2("<<<<>"), 3);
        assert_eq!(part2("<{!>}>"), 2);
        assert_eq!(part2("<!!>"), 0);
        assert_eq!(part2("<!!!>>"), 0);
        assert_eq!(part2("<{o\"i!a,<{i<a>"), 10);
    }
}
