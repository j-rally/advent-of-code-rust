//! # Day 5: Supply Stacks
//!
//! Parse the drawing column by column (leading spaces matter), then replay moves
//! either one crate at a time (reversed) or as a block.

pub struct Crane {
    stacks: Vec<Vec<u8>>,
    /// `(count, from, to)` with zero-based stack indices.
    moves: Vec<(usize, usize, usize)>,
}

pub fn parse(input: &str) -> Crane {
    let lines: Vec<&str> = input.lines().map(|l| l.trim_end_matches('\r')).collect();
    let split = lines.iter().position(|l| l.trim().is_empty()).unwrap();
    let drawing = &lines[..split - 1];
    let count = lines[split - 1].split_whitespace().count();
    let mut stacks: Vec<Vec<u8>> = vec![Vec::new(); count];
    for row in drawing.iter().rev() {
        let b = row.as_bytes();
        for (i, stack) in stacks.iter_mut().enumerate() {
            if let Some(&c) = b.get(1 + 4 * i)
                && c.is_ascii_alphabetic()
            {
                stack.push(c);
            }
        }
    }
    let moves = lines[split + 1..]
        .iter()
        .filter_map(|line| {
            let nums: Vec<usize> = line
                .split_whitespace()
                .filter_map(|w| w.parse().ok())
                .collect();
            (nums.len() == 3).then(|| (nums[0], nums[1] - 1, nums[2] - 1))
        })
        .collect();
    Crane { stacks, moves }
}

fn solve(crane: &Crane, reverse: bool) -> String {
    let mut stacks = crane.stacks.clone();
    for &(n, from, to) in &crane.moves {
        let len = stacks[from].len();
        let mut moved: Vec<u8> = stacks[from].drain(len - n..).collect();
        if reverse {
            moved.reverse();
        }
        stacks[to].extend(moved);
    }
    stacks
        .iter()
        .filter_map(|s| s.last().map(|&c| c as char))
        .collect()
}

pub fn part1(input: &Crane) -> impl std::fmt::Display + use<> {
    solve(input, true)
}

pub fn part2(input: &Crane) -> impl std::fmt::Display + use<> {
    solve(input, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "    [D]    
[N] [C]    
[Z] [M] [P]
 1   2   3 

move 1 from 2 to 1
move 3 from 1 to 3
move 2 from 2 to 1
move 1 from 1 to 2
";

    #[test]
    fn example() {
        assert_eq!(part1(&parse(EXAMPLE)).to_string(), "CMZ");
        assert_eq!(part2(&parse(EXAMPLE)).to_string(), "MCD");
    }
}
