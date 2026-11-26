//! # Day 10: Knot Hash
//!
//! The list is kept rotated so the current position is always index 0, turning each
//! reversal into a plain prefix reverse. `knot_hash` is shared with day 14.

/// Runs `rounds` rounds of the knot algorithm on a list of `size` elements.
pub(crate) fn knot_rounds(lengths: &[usize], size: usize, rounds: usize) -> Vec<u8> {
    let mut list: Vec<u8> = (0..size).map(|i| i as u8).collect();
    let mut rotation = 0;
    let mut skip = 0;
    for _ in 0..rounds {
        for &len in lengths {
            list[..len].reverse();
            let shift = (len + skip) % size;
            list.rotate_left(shift);
            rotation = (rotation + shift) % size;
            skip += 1;
        }
    }
    list.rotate_right(rotation);
    list
}

/// Full 64 round knot hash, returning the 16 byte dense hash.
pub(crate) fn knot_hash(input: &str) -> [u8; 16] {
    let lengths: Vec<usize> = input
        .bytes()
        .map(|b| b as usize)
        .chain([17, 31, 73, 47, 23])
        .collect();
    let sparse = knot_rounds(&lengths, 256, 64);
    let mut dense = [0; 16];
    for (d, chunk) in dense.iter_mut().zip(sparse.chunks(16)) {
        *d = chunk.iter().fold(0, |a, b| a ^ b);
    }
    dense
}

fn product(input: &str, size: usize) -> u32 {
    let lengths: Vec<usize> = input
        .split(',')
        .map(|n| n.trim().parse().unwrap())
        .collect();
    let list = knot_rounds(&lengths, size, 1);
    list[0] as u32 * list[1] as u32
}

/// Trims the input only: part 1 reads it as numbers, part 2 hashes its raw bytes.
pub fn parse(input: &str) -> &str {
    input.trim()
}

pub fn part1(input: &str) -> u32 {
    product(input, 256)
}

pub fn part2(input: &str) -> String {
    knot_hash(input)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(product(parse("3,4,1,5"), 5), 12);
        assert_eq!(part2(parse("")), "a2582a3a0e66e6e86e3812dcb672a272");
        assert_eq!(part2(parse("AoC 2017")), "33efeb34ea91902bb2f59c9920caa6cd");
        assert_eq!(part2(parse("1,2,3")), "3efbe78a8d82f29979031a4aa0b16a9d");
        assert_eq!(part2(parse("1,2,4")), "63960835bcdc130f0b66d7ff4f6a5a8e");
    }
}
