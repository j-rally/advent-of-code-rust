//! # Day 12: JSAbacusFramework.io
//!
//! Part 1 just sums every signed integer. Part 2 uses a tiny recursive JSON
//! parser that zeroes any object containing the value `"red"`.

use crate::util::parse::*;

/// Kept as text: part 1 only scans for numbers, part 2 walks the JSON structure.
pub fn parse(input: &str) -> &str {
    input.trim()
}

pub fn part1(json: &str) -> i64 {
    json.iter_signed::<i64>().sum()
}

pub fn part2(json: &str) -> i64 {
    let mut i = 0;
    sum_value(json.as_bytes(), &mut i).0
}

/// Sums the numbers in the JSON value starting at `i` (skipping objects with a `"red"` value),
/// advancing `i` past it. Also returns whether the value is the string `"red"`.
fn sum_value(b: &[u8], i: &mut usize) -> (i64, bool) {
    match b[*i] {
        b'{' | b'[' => {
            let object = b[*i] == b'{';
            let (mut sum, mut red) = (0, false);
            *i += 1;
            while b[*i] != b'}' && b[*i] != b']' {
                if object {
                    sum_value(b, i); // key
                    *i += 1; // ':'
                }
                let (s, r) = sum_value(b, i);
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
        assert_eq!(part1(parse("[1,2,3]")), 6);
        assert_eq!(part1(parse("{\"a\":2,\"b\":4}")), 6);
        assert_eq!(part1(parse("{\"a\":{\"b\":4},\"c\":-1}")), 3);
        assert_eq!(part1(parse("{\"a\":[-1,1]}")), 0);
        assert_eq!(part2(parse("[1,2,3]")), 6);
        assert_eq!(part2(parse("[1,{\"c\":\"red\",\"b\":2},3]")), 4);
        assert_eq!(part2(parse("{\"d\":\"red\",\"e\":[1,2,3,4],\"f\":5}")), 0);
        assert_eq!(part2(parse("[1,\"red\",5]")), 6);
    }
}
