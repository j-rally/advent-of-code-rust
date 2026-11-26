//! # Day 19: Monster Messages
//!
//! A backtracking matcher that returns every possible end position of a rule, so the
//! looping rules of part 2 (`8: 42 | 42 8`, `11: 42 31 | 42 11 31`) need no special casing.
enum Rule {
    Char(u8),
    Alt(Vec<Vec<usize>>),
}

fn read_input(input: &str) -> (Vec<Rule>, Vec<&str>) {
    let mut rules = Vec::new();
    let mut messages = Vec::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let Some((id, body)) = line.split_once(": ") else {
            messages.push(line);
            continue;
        };
        let id: usize = id.parse().unwrap();
        let rule = if let Some(c) = body.strip_prefix('"') {
            Rule::Char(c.as_bytes()[0])
        } else {
            Rule::Alt(
                body.split(" | ")
                    .map(|seq| {
                        seq.split_ascii_whitespace()
                            .map(|n| n.parse().unwrap())
                            .collect()
                    })
                    .collect(),
            )
        };
        if rules.len() <= id {
            rules.resize_with(id + 1, || Rule::Alt(Vec::new()));
        }
        rules[id] = rule;
    }
    (rules, messages)
}

/// All positions at which `rule` can finish when started at `pos`.
fn ends(rules: &[Rule], rule: usize, msg: &[u8], pos: usize) -> Vec<usize> {
    match &rules[rule] {
        Rule::Char(c) => {
            if msg.get(pos) == Some(c) {
                vec![pos + 1]
            } else {
                vec![]
            }
        }
        Rule::Alt(alts) => {
            let mut result = Vec::new();
            for seq in alts {
                let mut positions = vec![pos];
                for &r in seq {
                    let mut next = Vec::new();
                    for p in positions {
                        if p < msg.len() {
                            next.extend(ends(rules, r, msg, p));
                        }
                    }
                    positions = next;
                    if positions.is_empty() {
                        break;
                    }
                }
                result.extend(positions);
            }
            result
        }
    }
}

fn count(rules: &[Rule], messages: &[&str]) -> usize {
    messages
        .iter()
        .filter(|m| ends(rules, 0, m.as_bytes(), 0).contains(&m.len()))
        .count()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let (rules, messages) = read_input(input);
    count(&rules, &messages)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let (mut rules, messages) = read_input(input);
    if rules.len() < 12 {
        rules.resize_with(12, || Rule::Alt(Vec::new()));
    }
    rules[8] = Rule::Alt(vec![vec![42], vec![42, 8]]);
    rules[11] = Rule::Alt(vec![vec![42, 31], vec![42, 11, 31]]);
    count(&rules, &messages)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"0: 4 1 5
1: 2 3 | 3 2
2: 4 4 | 5 5
3: 4 5 | 5 4
4: "a"
5: "b"

ababbb
bababa
abbbab
aaabbb
aaaabbb
"#;

    // Rules 8 and 11 are recursive here, exercising the same paths part 2 relies on.
    const LOOPING: &str = r#"0: 8 11
8: 42 | 42 8
11: 42 31 | 42 11 31
42: "a"
31: "b"

ab
aab
aabb
aaabb
abab
b
"#;

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "2");
        assert_eq!(part1(&EXAMPLE.replace('\n', "\r\n")).to_string(), "2");
        // Matches a^n b^k with n > k >= 1: only `aab` and `aaabb`.
        assert_eq!(part1(LOOPING).to_string(), "2");
        assert_eq!(part2(LOOPING).to_string(), "2");
    }
}
