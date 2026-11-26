//! # Day 10: Syntax Scoring
//!
//! Push expected closers onto a stack. A mismatch makes the line corrupted; otherwise whatever
//! remains on the stack (popped in reverse) is the completion string.

enum Line {
    Corrupted(u64),
    Incomplete(u64),
}

fn check(line: &str) -> Line {
    let mut stack = Vec::new();
    for c in line.bytes() {
        match c {
            b'(' => stack.push(b')'),
            b'[' => stack.push(b']'),
            b'{' => stack.push(b'}'),
            b'<' => stack.push(b'>'),
            _ => {
                if stack.pop() != Some(c) {
                    return Line::Corrupted(match c {
                        b')' => 3,
                        b']' => 57,
                        b'}' => 1197,
                        _ => 25137,
                    });
                }
            }
        }
    }
    let score = stack.iter().rev().fold(0, |acc, c| {
        acc * 5
            + match c {
                b')' => 1,
                b']' => 2,
                b'}' => 3,
                _ => 4,
            }
    });
    Line::Incomplete(score)
}

fn lines(input: &str) -> impl Iterator<Item = Line> + '_ {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(check)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    lines(input)
        .map(|l| match l {
            Line::Corrupted(s) => s,
            Line::Incomplete(_) => 0,
        })
        .sum::<u64>()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let mut scores: Vec<u64> = lines(input)
        .filter_map(|l| match l {
            Line::Incomplete(s) => Some(s),
            Line::Corrupted(_) => None,
        })
        .collect();
    scores.sort_unstable();
    scores[scores.len() / 2]
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "[({(<(())[]>[[{[]{<()<>>
[(()[<>])]({[<{<<[]>>(
{([(<{}[<>[]}>{[]{[(<()>
(((({<>}<{<{<>}{[]{[]{}
[[<[([]))<([[{}[[()]]]
[{[{({}]{}}([{[{{{}}([]
{<[[]]>}<{[{[{[]{()[[[]
[<(<(<(<{}))><([]([]()
<{([([[(<>()){}]>(<<{{
<{([{{}}[<[[[<>{}]]]>[]]
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "26397");
        assert_eq!(part2(EXAMPLE).to_string(), "288957");
    }
}
