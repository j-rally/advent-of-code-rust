//! # Day 2: Inventory Management System
//!
//! Part 1 counts letter frequencies per ID. Part 2 compares every pair of IDs looking for
//! the pair differing in exactly one position.

pub fn parse(input: &str) -> Vec<&[u8]> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::as_bytes)
        .collect()
}

pub fn part1(ids: &[&[u8]]) -> usize {
    let (mut twos, mut threes) = (0, 0);
    for id in ids {
        let mut counts = [0u8; 26];
        for &b in *id {
            counts[(b - b'a') as usize] += 1;
        }
        twos += counts.contains(&2) as usize;
        threes += counts.contains(&3) as usize;
    }
    twos * threes
}

pub fn part2(ids: &[&[u8]]) -> String {
    for (i, a) in ids.iter().enumerate() {
        for b in &ids[i + 1..] {
            if a.len() == b.len() && a.iter().zip(b.iter()).filter(|(x, y)| x != y).count() == 1 {
                return a
                    .iter()
                    .zip(b.iter())
                    .filter(|(x, y)| x == y)
                    .map(|(&x, _)| x as char)
                    .collect();
            }
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(
            part1(&parse(
                "abcdef\nbababc\nabbcde\nabcccd\naabcdd\nabcdee\nababab\n"
            )),
            12
        );
        assert_eq!(
            part2(&parse("abcde\nfghij\nklmno\npqrst\nfguij\naxcye\nwvxyz\n")),
            "fgij"
        );
    }
}
