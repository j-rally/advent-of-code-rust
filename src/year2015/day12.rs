//! # Day 12: JSAbacusFramework.io
//!
//! Part 1 just sums every signed integer. Part 2 uses a tiny recursive JSON
//! parser that zeroes any object containing the value `"red"`.

use crate::util::parse::*;

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i64 {
    input.iter_signed::<i64>().sum()
}

pub fn part2(input: &str) -> i64 {
    let mut i = 0;
    read_input(input.trim().as_bytes(), &mut i).0
}

/// Returns the sum of numbers in the value at `i` and whether it is the string `"red"`.
fn read_input(b: &[u8], i: &mut usize) -> (i64, bool) {
    match b[*i] {
        b'{' | b'[' => {
            let object = b[*i] == b'{';
            let (mut sum, mut red) = (0, false);
            *i += 1;
            while b[*i] != b'}' && b[*i] != b']' {
                if object {
                    read_input(b, i); // key
                    *i += 1; // ':'
                }
                let (s, r) = read_input(b, i);
                sum += s;
                red |= object && r;
                if b[*i] == b',' {
                    *i += 1;
                }
            }
            *i += 1;
            (if red { 0 } else { sum }, false)
        }
        b'"' => {
            let start = *i + 1;
            *i = start;
            while b[*i] != b'"' {
                *i += 1;
            }
            *i += 1;
            (0, &b[start..*i - 1] == b"red")
        }
        _ => {
            let start = *i;
            *i += 1;
            while *i < b.len() && b[*i].is_ascii_digit() {
                *i += 1;
            }
            let s = std::str::from_utf8(&b[start..*i]).unwrap();
            (s.parse().unwrap(), false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("[1,2,3]"), 6);
        assert_eq!(part1("{\"a\":2,\"b\":4}"), 6);
        assert_eq!(part1("{\"a\":{\"b\":4},\"c\":-1}"), 3);
        assert_eq!(part1("{\"a\":[-1,1]}"), 0);
        assert_eq!(part2("[1,2,3]"), 6);
        assert_eq!(part2("[1,{\"c\":\"red\",\"b\":2},3]"), 4);
        assert_eq!(part2("{\"d\":\"red\",\"e\":[1,2,3,4],\"f\":5}"), 0);
        assert_eq!(part2("[1,\"red\",5]"), 6);
    }
}
