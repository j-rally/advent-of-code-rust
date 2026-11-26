//! # Day 8: Seven Segment Search
//!
//! Each digit is identified by (segment count, overlap with "4", overlap with "1"); patterns are
//! stored as 7-bit masks so segment order is irrelevant.

fn mask(s: &str) -> u8 {
    s.bytes().fold(0, |m, b| m | 1 << (b - b'a'))
}

/// `(ten patterns, four output digits)` per entry, as segment masks.
pub fn parse(input: &str) -> Vec<(Vec<u8>, Vec<u8>)> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (a, b) = l.split_once('|').unwrap();
            (
                a.split_ascii_whitespace().map(mask).collect(),
                b.split_ascii_whitespace().map(mask).collect(),
            )
        })
        .collect()
}

pub fn part1(input: &[(Vec<u8>, Vec<u8>)]) -> impl std::fmt::Display + use<> {
    input
        .iter()
        .flat_map(|(_, out)| out)
        .filter(|m| matches!(m.count_ones(), 2 | 3 | 4 | 7))
        .count()
}

pub fn part2(input: &[(Vec<u8>, Vec<u8>)]) -> impl std::fmt::Display + use<> {
    input
        .iter()
        .map(|(patterns, out)| {
            let one = *patterns.iter().find(|m| m.count_ones() == 2).unwrap();
            let four = *patterns.iter().find(|m| m.count_ones() == 4).unwrap();
            out.iter().fold(0u32, |acc, &m| {
                let d = match (
                    m.count_ones(),
                    (m & four).count_ones(),
                    (m & one).count_ones(),
                ) {
                    (2, _, _) => 1,
                    (3, _, _) => 7,
                    (4, _, _) => 4,
                    (7, _, _) => 8,
                    (5, 2, _) => 2,
                    (5, 3, 2) => 3,
                    (5, 3, 1) => 5,
                    (6, 4, _) => 9,
                    (6, 3, 2) => 0,
                    (6, 3, 1) => 6,
                    _ => unreachable!(),
                };
                acc * 10 + d
            })
        })
        .sum::<u32>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str =
        "be cfbegad cbdgef fgaecd cgeb fdcge agebfd fecdb fabcd edb | fdgacbe cefdb cefbgd gcbe
edbfga begcd cbg gc gcadebf fbgde acbgfd abcde gfcbed gfec | fcgedb cgb dgebacf gc
fgaebd cg bdaec gdafb agbcfd gdcbef bgcad gfac gcb cdgabef | cg cg fdcagb cbg
fbegcd cbd adcefb dageb afcb bc aefdc ecdab fgdeca fcdbega | efabcd cedba gadfec cb
aecbfdg fbg gf bafeg dbefa fcge gcbea fcaegb dgceab fcbdga | gecf egdcabf bgf bfgea
fgeab ca afcebg bdacfeg cfaedg gcfdb baec bfadeg bafgc acf | gebdcfa ecba ca fadegcb
dbcfg fgd bdegcaf fgec aegbdf ecdfab fbedc dacgb gdcebf gf | cefg dcbef fcge gbcadfe
bdfegc cbegaf gecbf dfcage bdacg ed bedf ced adcbefg gebcd | ed bcgafe cdgba cbgef
egadfb cdbfeg cegd fecab cgb gbdefca cg fgcdab egfdb bfceg | gbdfcae bgc cg cgb
gcafb gcf dcaebfg ecagb gf abcdeg gaef cafbge fdbac fegbdc | fgae cfgab fg bagce
";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "26");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "61229");
    }
}
