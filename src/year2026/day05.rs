//! # Day 5: Rhythmic Factory
//!
//! Tries every button on every number, round by round, keeping a set of everything reached.
//! Most buttons are easiest to apply to the number's decimal digits as a string.

use rustc_hash::FxHashSet;

/// One microwave button.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Button {
    /// `[A]`: append the digits of `A` (replacing a displayed 0).
    Append(String),
    /// `[*A]`
    Mul(u64),
    /// `[/A]`, rounded down.
    Div(u64),
    /// `[A->B]`: replace every `A` in the displayed digits with `B`.
    Replace(String, String),
    /// `[oct]`: the octal digits, read as a decimal number.
    Oct,
    /// `[bksp]`: drop the last digit.
    Bksp,
}

impl Button {
    fn parse(token: &str) -> Self {
        let label = token.trim_start_matches('[').trim_end_matches(']');
        if label == "oct" {
            Button::Oct
        } else if label == "bksp" {
            Button::Bksp
        } else if let Some(a) = label.strip_prefix('*') {
            Button::Mul(a.parse().unwrap())
        } else if let Some(a) = label.strip_prefix('/') {
            Button::Div(a.parse().unwrap())
        } else if let Some((a, b)) = label.split_once("->") {
            Button::Replace(a.to_string(), b.to_string())
        } else {
            Button::Append(label.to_string())
        }
    }

    /// The displayed value after pressing this button on `value`, or `None` if it's too big
    /// for a `u64` (which is always over any screen limit).
    fn press(&self, value: u64) -> Option<u64> {
        match self {
            Button::Append(digits) if value == 0 => digits.parse().ok(),
            Button::Append(digits) => format!("{value}{digits}").parse().ok(),
            Button::Mul(a) => value.checked_mul(*a),
            Button::Div(a) => Some(value / a),
            // `0` is the string "0", so `[0->8]` on 0 gives 8. Leading zeros such as "000" parse
            // back to 0.
            Button::Replace(a, b) => value.to_string().replace(a, b).parse().ok(),
            Button::Oct => format!("{value:o}").parse().ok(),
            // A single digit becomes 0, as required.
            Button::Bksp => Some(value / 10),
        }
    }
}

pub fn parse(input: &str) -> Vec<Button> {
    input.split_whitespace().map(Button::parse).collect()
}

/// Three presses, no screen limit.
pub fn part1(buttons: &[Button]) -> u64 {
    reachable(buttons, 3, u64::MAX).iter().sum()
}

/// Any number of presses, but the screen shows at most four digits. A press that would go past
/// 9999 does nothing, so its result is never reached and never pressed from.
pub fn part2(buttons: &[Button]) -> u64 {
    reachable(buttons, usize::MAX, 9999).iter().sum()
}

/// Every number reachable from 0 in at most `presses` presses without ever exceeding `max`,
/// 0 included.
///
/// Only numbers first reached in the last round are pressed again: a number seen earlier was
/// already expanded from the round it first appeared in, which reaches at least as much. With
/// `max` set, there are only `max + 1` possible numbers, so the rounds run out of new ones and
/// stop even when `presses` is unlimited.
fn reachable(buttons: &[Button], presses: usize, max: u64) -> FxHashSet<u64> {
    let mut seen = FxHashSet::from_iter([0]);
    let mut frontier = vec![0];
    for _ in 0..presses {
        if frontier.is_empty() {
            break;
        }
        let mut next = Vec::new();
        for &value in &frontier {
            for button in buttons {
                // A press past `max` does nothing: the screen keeps `value`, already in `seen`.
                if let Some(result) = button.press(value).filter(|&r| r <= max)
                    && seen.insert(result)
                {
                    next.push(result);
                }
            }
        }
        frontier = next;
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"[9] [*9] [/2] [1->9] [oct] [bksp]
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 4268);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 35332647);
    }

    /// The four-digit screen: 4096 * 2 fits, 8192 * 2 is over 9999 and does nothing.
    #[test]
    fn screen_limit() {
        let buttons = parse("[*2]");
        assert_eq!(buttons[0].press(4096).filter(|&r| r <= 9999), Some(8192));
        assert_eq!(buttons[0].press(8192).filter(|&r| r <= 9999), None);
    }

    /// The puzzle's examples for each button.
    #[test]
    fn buttons() {
        let press = |button: &str, value| Button::parse(button).press(value).unwrap();
        assert_eq!(press("[3]", 0), 3);
        assert_eq!(press("[3]", 3), 33);
        assert_eq!(press("[*11]", 0), 0);
        assert_eq!(press("[*11]", 123), 1353);
        assert_eq!(press("[/7]", 118), 16);
        assert_eq!(press("[/7]", 16), 2);
        assert_eq!(press("[1->8]", 101), 808);
        assert_eq!(press("[0->8]", 0), 8);
        assert_eq!(press("[oct]", 123), 173);
        assert_eq!(press("[oct]", 173), 255);
        assert_eq!(press("[bksp]", 26), 2);
        assert_eq!(press("[bksp]", 2), 0);
        assert_eq!(press("[bksp]", 0), 0);
    }

    /// Every number the puzzle lists as reachable in the example.
    #[test]
    fn reachable_example() {
        let mut numbers: Vec<u64> = reachable(&parse(EXAMPLE), 3, u64::MAX)
            .into_iter()
            .collect();
        numbers.sort_unstable();
        assert_eq!(
            numbers,
            [
                0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891,
                999
            ]
        );
    }
}
