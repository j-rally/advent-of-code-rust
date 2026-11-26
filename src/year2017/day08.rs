//! # Day 8: I Heard You Like Registers
//!
//! Interpret each conditional increment in order, tracking both the final maximum register
//! value (part 1) and the highest value ever held (part 2).

use rustc_hash::FxHashMap;

fn solve(input: &str) -> (i64, i64) {
    let mut regs: FxHashMap<&str, i64> = FxHashMap::default();
    let mut highest = 0;
    for line in input.lines().filter(|l| !l.trim().is_empty()) {
        let t: Vec<&str> = line.split_whitespace().collect();
        // reg op amount if creg cmp value
        let cval = *regs.get(t[4]).unwrap_or(&0);
        let value: i64 = t[6].parse().unwrap();
        let ok = match t[5] {
            "<" => cval < value,
            "<=" => cval <= value,
            ">" => cval > value,
            ">=" => cval >= value,
            "==" => cval == value,
            "!=" => cval != value,
            other => panic!("unknown comparison {other}"),
        };
        if ok {
            let amount: i64 = t[2].parse().unwrap();
            let r = regs.entry(t[0]).or_insert(0);
            if t[1] == "inc" {
                *r += amount;
            } else {
                *r -= amount;
            }
            highest = highest.max(*r);
        }
    }
    (regs.values().copied().max().unwrap_or(0), highest)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i64 {
    solve(input).0
}

pub fn part2(input: &str) -> i64 {
    solve(input).1
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "b inc 5 if a > 1
a inc 1 if b < 5
c dec -10 if a >= 1
c inc -20 if c == 10
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE), 1);
        assert_eq!(part2(EXAMPLE), 10);
    }
}
