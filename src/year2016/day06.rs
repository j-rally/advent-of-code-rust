//! # Day 6: Signals and Noise
//!
//! Count letter frequencies per column; part 1 takes the most common letter
//! and part 2 the least common.

/// Letter frequencies for each column of the messages.
pub fn parse(input: &str) -> Vec<[u32; 26]> {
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

pub fn part1(counts: &[[u32; 26]]) -> String {
    decode(counts, true)
}

pub fn part2(counts: &[[u32; 26]]) -> String {
    decode(counts, false)
}

/// Picks the most (or least) common letter that appears in each column.
fn decode(counts: &[[u32; 26]], most: bool) -> String {
    counts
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

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "eedadn\ndrvtee\neandsr\nraavrd\natevrs\ntsrnev\nsdttsa\nrasrtv\nnssdts\nntnada\nsvetve\ntesnvt\nvntsnd\nvrdear\ndvrsen\nenarar\n";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EX)), "easter");
        assert_eq!(part2(&parse(EX)), "advent");
    }
}
