//! # Day 25: The Halting Problem
//!
//! Parse the Turing machine blueprint into a transition table indexed by state and current
//! value, then run it on a tape that grows in either direction as needed.

use std::collections::VecDeque;

#[derive(Clone, Copy, Default)]
struct Action {
    write: u8,
    right: bool,
    next: usize,
}

fn last_word(line: &str) -> &str {
    line.split_whitespace()
        .last()
        .unwrap()
        .trim_end_matches(['.', ':'])
}

fn state_index(s: &str) -> usize {
    (s.as_bytes()[0] - b'A') as usize
}

pub struct Blueprint {
    start: usize,
    steps: usize,
    /// Indexed by state, then by the current tape value.
    table: Vec<[Action; 2]>,
}

pub fn parse(input: &str) -> Blueprint {
    let lines: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let start = state_index(last_word(lines[0]));
    let steps = lines[1]
        .split_whitespace()
        .find_map(|w| w.parse().ok())
        .unwrap();
    let mut table = Vec::new();
    // Each state block: header, then 2 x (condition, write, move, continue).
    for block in lines[2..].chunks(9) {
        let state = state_index(last_word(block[0]));
        if table.len() <= state {
            table.resize(state + 1, [Action::default(); 2]);
        }
        for half in block[1..].chunks(4) {
            let value: usize = last_word(half[0]).parse().unwrap();
            table[state][value] = Action {
                write: last_word(half[1]).parse().unwrap(),
                right: last_word(half[2]) == "right",
                next: state_index(last_word(half[3])),
            };
        }
    }
    Blueprint {
        start,
        steps,
        table,
    }
}

pub fn part1(blueprint: &Blueprint) -> usize {
    let Blueprint {
        start,
        steps,
        table,
    } = blueprint;
    let mut state = *start;
    let mut tape: VecDeque<u8> = VecDeque::from([0]);
    let mut pos = 0;
    for _ in 0..*steps {
        let action = table[state][tape[pos] as usize];
        tape[pos] = action.write;
        if action.right {
            pos += 1;
            if pos == tape.len() {
                tape.push_back(0);
            }
        } else if pos == 0 {
            tape.push_front(0);
        } else {
            pos -= 1;
        }
        state = action.next;
    }
    tape.iter().filter(|&&v| v == 1).count()
}

pub fn part2(_: &Blueprint) -> &'static str {
    "Merry Christmas!"
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Begin in state A.
Perform a diagnostic checksum after 6 steps.

In state A:
  If the current value is 0:
    - Write the value 1.
    - Move one slot to the right.
    - Continue with state B.
  If the current value is 1:
    - Write the value 0.
    - Move one slot to the left.
    - Continue with state B.

In state B:
  If the current value is 0:
    - Write the value 1.
    - Move one slot to the left.
    - Continue with state A.
  If the current value is 1:
    - Write the value 1.
    - Move one slot to the right.
    - Continue with state A.
";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 3);
        assert_eq!(part2(&parse(EXAMPLE)), "Merry Christmas!");
    }
}
