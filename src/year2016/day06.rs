//! # Day 6: Signals and Noise
//!
//! Count letter frequencies per column; part 1 takes the most common letter
//! and part 2 the least common.

fn counts(input: &str) -> Vec<[u32; 26]> {
    let mut cols: Vec<[u32; 26]> = Vec::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if cols.is_empty() {
            cols = vec![[0; 26]; line.len()];
        }
        for (i, b) in line.bytes().enumerate() {
            cols[i][(b - b'a') as usize] += 1;
        }
    }
    cols
}

fn decode(input: &str, most: bool) -> String {
    counts(input)
        .iter()
        .map(|c| {
            let i = (0..26)
                .filter(|&i| c[i] > 0)
                .max_by_key(|&i| if most { c[i] as i64 } else { -(c[i] as i64) })
                .unwrap();
            (b'a' + i as u8) as char
        })
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> String {
    decode(input, true)
}

pub fn part2(input: &str) -> String {
    decode(input, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "eedadn\ndrvtee\neandsr\nraavrd\natevrs\ntsrnev\nsdttsa\nrasrtv\nnssdts\nntnada\nsvetve\ntesnvt\nvntsnd\nvrdear\ndvrsen\nenarar\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EX), "easter");
        assert_eq!(part2(EX), "advent");
    }
}
