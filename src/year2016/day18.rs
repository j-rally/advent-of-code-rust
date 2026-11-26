//! # Day 18: Like a Rogue
//!
//! Store each row as a `u128` bitmask of traps. All four trap rules reduce to
//! "left XOR right", so the next row is `(row << 1) ^ (row >> 1)` masked.

fn safe(input: &str, rows: usize) -> u32 {
    let line = input.trim();
    let width = line.len();
    let mask = if width == 128 {
        u128::MAX
    } else {
        (1u128 << width) - 1
    };
    let mut row = line
        .bytes()
        .fold(0u128, |acc, b| (acc << 1) | (b == b'^') as u128);
    let mut total = 0;
    for _ in 0..rows {
        total += width as u32 - row.count_ones();
        row = ((row << 1) ^ (row >> 1)) & mask;
    }
    total
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    safe(input, 40)
}

pub fn part2(input: &str) -> u32 {
    safe(input, 400_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(safe("..^^.", 3), 6);
        assert_eq!(safe(".^^.^.^^^^", 10), 38);
    }
}
