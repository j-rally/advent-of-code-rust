//! # Day 17: Spinlock
//!
//! Part 1 builds the buffer directly. For part 2, value 0 always stays at index 0, so only
//! the current position is tracked, skipping runs of inserts that cannot wrap to index 1.

fn read_input(input: &str) -> usize {
    input.trim().parse().unwrap()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    let step = read_input(input);
    let mut buffer = vec![0u32];
    let mut pos = 0;
    for value in 1..=2017 {
        pos = (pos + step) % buffer.len() + 1;
        buffer.insert(pos, value);
    }
    buffer[(pos + 1) % buffer.len()]
}

/// Value immediately after 0 once `limit` values have been inserted.
fn after_zero(step: usize, limit: usize) -> usize {
    let mut pos = 0;
    let mut answer = 0;
    let mut n = 1; // current buffer length, which is also the next value to insert
    while n <= limit {
        pos = (pos + step) % n + 1;
        if pos == 1 {
            answer = n;
        }
        // The next `skip` inserts all happen without wrapping, so none land at index 1.
        let skip = (n - pos) / step.max(1);
        pos += skip * (step + 1);
        n += skip + 1;
    }
    answer
}

pub fn part2(input: &str) -> usize {
    after_zero(read_input(input), 50_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("3"), 638);
    }

    #[test]
    fn after_zero_matches_buffer() {
        for step in [1, 3, 7, 348] {
            let mut buffer = vec![0usize];
            let mut p = 0;
            for value in 1..=3000 {
                p = (p + step) % buffer.len() + 1;
                buffer.insert(p, value);
                assert_eq!(after_zero(step, value), buffer[1]);
            }
        }
    }
}
