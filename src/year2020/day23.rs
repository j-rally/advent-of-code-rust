//! # Day 23: Crab Cups
//!
//! The circle is a linked list stored as a flat `Vec<u32>` where `next[cup]` is the cup
//! clockwise of `cup`, making every move O(1) (10 million moves for part 2).
fn play(input: &str, total: usize, moves: usize) -> Vec<u32> {
    let start: Vec<u32> = input.trim().bytes().map(|b| u32::from(b - b'0')).collect();
    let mut next = vec![0u32; total + 1];
    let order = start
        .iter()
        .copied()
        .chain(start.len() as u32 + 1..=total as u32);
    let mut prev = *start.last().unwrap_or(&0);
    if total > start.len() {
        prev = total as u32;
    }
    for cup in order {
        next[prev as usize] = cup;
        prev = cup;
    }

    let max = total as u32;
    let mut current = start[0];
    for _ in 0..moves {
        let a = next[current as usize];
        let b = next[a as usize];
        let c = next[b as usize];
        next[current as usize] = next[c as usize];
        let mut dest = if current == 1 { max } else { current - 1 };
        while dest == a || dest == b || dest == c {
            dest = if dest == 1 { max } else { dest - 1 };
        }
        next[c as usize] = next[dest as usize];
        next[dest as usize] = a;
        current = next[current as usize];
    }
    next
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let n = input.trim().len();
    let next = play(input, n, 100);
    let mut s = String::new();
    let mut cup = next[1];
    while cup != 1 {
        s.push(char::from(b'0' + cup as u8));
        cup = next[cup as usize];
    }
    s
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let next = play(input, 1_000_000, 10_000_000);
    let a = next[1] as u64;
    a * next[a as usize] as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("389125467\n").to_string(), "67384529");
        assert_eq!(part2("389125467").to_string(), "149245887792");
    }
}
