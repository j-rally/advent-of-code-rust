//! # Day 2: Bathroom Security
//!
//! Model each keypad as a grid of bytes with spaces for invalid cells and
//! only move when the destination is a real key.

fn solve(input: &str, pad: &[&[u8]], start: (usize, usize)) -> String {
    let (mut r, mut c) = start;
    let mut out = String::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        for b in line.bytes() {
            let (nr, nc) = match b {
                b'U' => (r.wrapping_sub(1), c),
                b'D' => (r + 1, c),
                b'L' => (r, c.wrapping_sub(1)),
                _ => (r, c + 1),
            };
            if pad
                .get(nr)
                .and_then(|row| row.get(nc))
                .is_some_and(|&k| k != b' ')
            {
                (r, c) = (nr, nc);
            }
        }
        out.push(pad[r][c] as char);
    }
    out
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> String {
    solve(input, &[b"123", b"456", b"789"], (1, 1))
}

pub fn part2(input: &str) -> String {
    solve(
        input,
        &[b"  1  ", b" 234 ", b"56789", b" ABC ", b"  D  "],
        (2, 0),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "ULL\nRRDDD\nLURDL\nUUUUD\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EX), "1985");
        assert_eq!(part2(EX), "5DB3");
    }
}
