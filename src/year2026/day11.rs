//! # Day 11: Sprawling Warehouse
//!
//! A one-register computer: run each line in order, starting from the item number.
//!
//! Part 2 runs the program backwards. Starting from the set {2026}, each instruction (from the
//! last to the first) is undone: which values of `acc` before it could leave `acc` in the set
//! after it? Each instruction only adds a constant or negates, so a range of values maps back
//! to at most two ranges: the values where the condition was false and the instruction did
//! nothing, and the values where it ran. Merging overlapping ranges keeps the set small, and
//! the answer is how many integers the final ranges hold.

/// How an instruction changes the accumulator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    /// `acc = acc + X`
    Add(i64),
    /// `acc = X - acc`
    SubtractFrom(i64),
}

/// When an instruction runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Condition {
    Always,
    /// `if acc < Y`
    Below(i64),
    /// `if acc > Y`
    Above(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    op: Op,
    condition: Condition,
}

impl Instruction {
    /// The accumulator after this instruction.
    fn run(self, acc: i64) -> i64 {
        let runs = match self.condition {
            Condition::Always => true,
            Condition::Below(y) => acc < y,
            Condition::Above(y) => acc > y,
        };
        match self.op {
            _ if !runs => acc,
            Op::Add(x) => acc + x,
            Op::SubtractFrom(x) => x - acc,
        }
    }

    /// The values of `acc` the condition lets through, as an inclusive range.
    fn runs_for(self) -> Range {
        match self.condition {
            Condition::Always => (i128::MIN, i128::MAX),
            Condition::Below(y) => (i128::MIN, y as i128 - 1),
            Condition::Above(y) => (y as i128 + 1, i128::MAX),
        }
    }

    /// Every `acc` before this instruction that leaves it in `after` afterwards.
    fn undo(self, after: &[Range]) -> Vec<Range> {
        let runs = self.runs_for();
        let mut before = Vec::new();
        for &(lo, hi) in after {
            // The instruction did nothing, so `acc` was already in range, and the condition
            // was false: the parts of the range on either side of `runs`.
            before.push((lo, hi.min(runs.0.saturating_sub(1))));
            before.push((lo.max(runs.1.saturating_add(1)), hi));
            // The instruction ran: undo the op, then keep only values where it would run.
            let (lo, hi) = match self.op {
                Op::Add(x) => (lo.saturating_sub(x as i128), hi.saturating_sub(x as i128)),
                Op::SubtractFrom(x) => (
                    (x as i128).saturating_sub(hi),
                    (x as i128).saturating_sub(lo),
                ),
            };
            before.push((lo.max(runs.0), hi.min(runs.1)));
        }
        merge(before)
    }
}

/// An inclusive range of accumulator values. `i128` leaves room for the unbounded ends at
/// `i128::MIN` and `i128::MAX` without the arithmetic overflowing.
type Range = (i128, i128);

/// Drops empty ranges, sorts the rest, and joins any that overlap or touch.
fn merge(mut ranges: Vec<Range>) -> Vec<Range> {
    ranges.retain(|&(lo, hi)| lo <= hi);
    ranges.sort_unstable();
    let mut merged: Vec<Range> = Vec::with_capacity(ranges.len());
    for (lo, hi) in ranges {
        match merged.last_mut() {
            Some(last) if lo <= last.1.saturating_add(1) => last.1 = last.1.max(hi),
            _ => merged.push((lo, hi)),
        }
    }
    merged
}

pub fn parse(input: &str) -> Vec<Instruction> {
    input.lines().map(parse_line).collect()
}

/// Parses `acc = acc + X` or `acc = X - acc`, optionally followed by `if acc < Y` or
/// `if acc > Y`.
fn parse_line(line: &str) -> Instruction {
    let (op, condition) = line
        .split_once(" if ")
        .map_or((line, None), |(op, c)| (op, Some(c)));
    let op = op.strip_prefix("acc = ").expect("instructions set acc");
    let op = match (op.strip_prefix("acc + "), op.strip_suffix(" - acc")) {
        (Some(x), _) => Op::Add(x.parse().unwrap()),
        (_, Some(x)) => Op::SubtractFrom(x.parse().unwrap()),
        _ => panic!("unknown instruction: {line}"),
    };
    let condition = match condition.map(|c| c.split_at("acc < ".len())) {
        None => Condition::Always,
        Some(("acc < ", y)) => Condition::Below(y.parse().unwrap()),
        Some(("acc > ", y)) => Condition::Above(y.parse().unwrap()),
        Some(_) => panic!("unknown condition: {line}"),
    };
    Instruction { op, condition }
}

/// Runs every instruction once, top to bottom.
fn run(program: &[Instruction], item: i64) -> i64 {
    program
        .iter()
        .fold(item, |acc, &instruction| instruction.run(acc))
}

/// The location of item 2026.
pub fn part1(program: &[Instruction]) -> i64 {
    run(program, 2026)
}

/// How many location IDs the program turns into item 2026.
pub fn part2(program: &[Instruction]) -> i128 {
    let locations = locations_of(program, 2026);
    assert!(
        locations
            .iter()
            .all(|&(lo, hi)| lo > i128::MIN && hi < i128::MAX),
        "infinitely many locations"
    );
    locations.iter().map(|&(lo, hi)| hi - lo + 1).sum()
}

/// Every location ID the program turns into `item`, as sorted, separate ranges.
fn locations_of(program: &[Instruction], item: i64) -> Vec<Range> {
    let item = item as i128;
    program
        .iter()
        .rev()
        .fold(vec![(item, item)], |after, instruction| {
            instruction.undo(&after)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 3545);
    }

    /// The puzzle's walkthrough of single instructions.
    #[test]
    fn single_instructions() {
        assert_eq!(parse_line("acc = acc + -3").run(11), 8);
        assert_eq!(parse_line("acc = 93 - acc").run(8), 85);
        let capped = parse_line("acc = acc + 10 if acc < 100");
        assert_eq!(capped.run(90), 100);
        assert_eq!(capped.run(100), 100);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 40);
    }

    /// The puzzle lists the example's 40 location IDs.
    #[test]
    fn example_locations() {
        let listed = [
            412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450,
            455, 456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495,
            496, 497, 498, 503, 504, 507,
        ];
        let program = parse(EXAMPLE);
        let found: Vec<i128> = locations_of(&program, 2026)
            .into_iter()
            .flat_map(|(lo, hi)| lo..=hi)
            .collect();
        assert_eq!(found, listed);
        // And running forwards agrees.
        assert!(listed.iter().all(|&id| run(&program, id as i64) == 2026));
    }
}
