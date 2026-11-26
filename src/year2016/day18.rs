//! # Day 18: Like a Rogue
//!
//! Store each row as a `u128` bitmask of traps. All four trap rules reduce to
//! "left XOR right", so the next row is `(row << 1) ^ (row >> 1)` masked.

/// The first row as a trap bitmask, and its width.
pub struct Row {
    traps: u128,
    width: u32,
}

pub fn parse(input: &str) -> Row {
    let line = input.trim();
    Row {
        traps: line
            .bytes()
            .fold(0u128, |acc, b| (acc << 1) | (b == b'^') as u128),
        width: line.len() as u32,
    }
}

pub fn part1(row: &Row) -> u32 {
    safe(row, 40)
}

pub fn part2(row: &Row) -> u32 {
    safe(row, 400_000)
}

/// Number of safe tiles in the first `rows` rows.
fn safe(&Row { traps, width }: &Row, rows: usize) -> u32 {
    let mask = if width == 128 {
        u128::MAX
    } else {
        (1u128 << width) - 1
    };
    let mut row = traps;
    let mut total = 0;
    for _ in 0..rows {
        total += width - row.count_ones();
        row = ((row << 1) ^ (row >> 1)) & mask;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(safe(&parse("..^^."), 3), 6);
        assert_eq!(safe(&parse(".^^.^.^^^^"), 10), 38);
    }
}
