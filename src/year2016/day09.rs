//! # Day 9: Explosives in Cyberspace
//!
//! Compute the decompressed length without building the string. Part 2
//! recurses into each marker's data section and multiplies its length.

fn length(s: &[u8], recursive: bool) -> u64 {
    let mut total = 0;
    let mut i = 0;
    while i < s.len() {
        if s[i] == b'(' {
            let close = i + s[i..].iter().position(|&b| b == b')').unwrap();
            let marker = std::str::from_utf8(&s[i + 1..close]).unwrap();
            let (n, times) = marker.split_once('x').unwrap();
            let (n, times): (usize, u64) = (n.parse().unwrap(), times.parse().unwrap());
            let data = &s[close + 1..close + 1 + n];
            total += times
                * if recursive {
                    length(data, true)
                } else {
                    n as u64
                };
            i = close + 1 + n;
        } else {
            if !s[i].is_ascii_whitespace() {
                total += 1;
            }
            i += 1;
        }
    }
    total
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u64 {
    length(input.trim().as_bytes(), false)
}

pub fn part2(input: &str) -> u64 {
    length(input.trim().as_bytes(), true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("ADVENT"), 6);
        assert_eq!(part1("A(1x5)BC"), 7);
        assert_eq!(part1("(3x3)XYZ"), 9);
        assert_eq!(part1("A(2x2)BCD(2x2)EFG"), 11);
        assert_eq!(part1("(6x1)(1x3)A"), 6);
        assert_eq!(part1("X(8x2)(3x3)ABCY"), 18);
        assert_eq!(part2("(3x3)XYZ"), 9);
        assert_eq!(part2("X(8x2)(3x3)ABCY"), 20);
        assert_eq!(part2("(27x12)(20x12)(13x14)(7x10)(1x12)A"), 241920);
        assert_eq!(
            part2("(25x3)(3x3)ABC(2x3)XY(5x2)PQRSTX(18x9)(3x2)TWO(5x7)SEVEN"),
            445
        );
    }
}
