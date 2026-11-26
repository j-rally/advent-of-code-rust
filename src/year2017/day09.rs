//! # Day 9: Stream Processing
//!
//! A single pass state machine: track group depth for the score, and count non-cancelled
//! characters inside garbage for part 2.

/// Scans the stream once, returning the total group score and the garbage character count.
pub fn parse(input: &str) -> (u32, u32) {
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

pub fn part1(&(score, _): &(u32, u32)) -> u32 {
    score
}

pub fn part2(&(_, garbage): &(u32, u32)) -> u32 {
    garbage
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(&parse("{}")), 1);
        assert_eq!(part1(&parse("{{{}}}")), 6);
        assert_eq!(part1(&parse("{{},{}}")), 5);
        assert_eq!(part1(&parse("{{<ab>},{<ab>},{<ab>},{<ab>}}")), 9);
        assert_eq!(part1(&parse("{{<!!>},{<!!>},{<!!>},{<!!>}}")), 9);
        assert_eq!(part1(&parse("{{<a!>},{<a!>},{<a!>},{<ab>}}")), 3);
        assert_eq!(part2(&parse("<>")), 0);
        assert_eq!(part2(&parse("<random characters>")), 17);
        assert_eq!(part2(&parse("<<<<>")), 3);
        assert_eq!(part2(&parse("<{!>}>")), 2);
        assert_eq!(part2(&parse("<!!>")), 0);
        assert_eq!(part2(&parse("<!!!>>")), 0);
        assert_eq!(part2(&parse("<{o\"i!a,<{i<a>")), 10);
    }
}
