//! # Day 11: Chronal Charge
//!
//! A summed-area table gives the power of any square in O(1), so all sizes can be checked
//! exhaustively (in parallel across sizes for part 2).
use crate::util::parse::*;
use rayon::prelude::*;

const N: usize = 300;

fn table(serial: i32) -> Vec<i32> {
    let mut sat = vec![0i32; (N + 1) * (N + 1)];
    for y in 1..=N {
        for x in 1..=N {
            let rack = x as i32 + 10;
            let power = ((rack * y as i32 + serial) * rack / 100) % 10 - 5;
            sat[y * (N + 1) + x] = power + sat[(y - 1) * (N + 1) + x] + sat[y * (N + 1) + x - 1]
                - sat[(y - 1) * (N + 1) + x - 1];
        }
    }
    sat
}

/// Best (power, x, y) for squares of the given size.
fn best(sat: &[i32], size: usize) -> (i32, usize, usize) {
    let w = N + 1;
    let mut result = (i32::MIN, 0, 0);
    for y in size..=N {
        for x in size..=N {
            let p = sat[y * w + x] - sat[(y - size) * w + x] - sat[y * w + x - size]
                + sat[(y - size) * w + x - size];
            if p > result.0 {
                result = (p, x - size + 1, y - size + 1);
            }
        }
    }
    result
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> String {
    let sat = table(input.signed());
    let (_, x, y) = best(&sat, 3);
    format!("{x},{y}")
}

pub fn part2(input: &str) -> String {
    let sat = table(input.signed());
    let (_, x, y, size) = (1..=N)
        .into_par_iter()
        .map(|size| {
            let (p, x, y) = best(&sat, size);
            (p, x, y, size)
        })
        .max_by_key(|&(p, x, y, size)| (p, std::cmp::Reverse((x, y, size))))
        .unwrap();
    format!("{x},{y},{size}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("18"), "33,45");
        assert_eq!(part1("42"), "21,61");
        assert_eq!(part2("18"), "90,269,16");
        assert_eq!(part2("42"), "232,251,12");
    }
}
