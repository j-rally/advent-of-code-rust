//! # Day 21: Keypad Conundrum
//!
//! Memoised recursion on `(moves, level)`: each pair of consecutive buttons is expanded into the
//! shortest path on the keypad (preferring the fewest direction changes), then costed one level
//! further up the chain of robots.
use cached::proc_macro::cached;

const NUM_PAD: [&str; 4] = ["789", "456", "123", " 0A"];
const DIR_PAD: [&str; 2] = [" ^A", "<v>"];

/// Each door code, with its numeric part.
pub fn parse(input: &str) -> Vec<(String, usize)> {
    input
        .lines()
        .map(|line| (line.trim().to_string(), line[..3].parse().unwrap()))
        .collect()
}

pub fn part1(codes: &[(String, usize)]) -> usize {
    codes
        .iter()
        .map(|(code, number)| solve(code.clone(), 0, 2) * number)
        .sum()
}

pub fn part2(codes: &[(String, usize)]) -> usize {
    codes
        .iter()
        .map(|(code, number)| solve(code.clone(), 0, 25) * number)
        .sum()
}

fn find(pad: &[&str], key: char) -> (usize, usize) {
    pad.iter()
        .enumerate()
        .flat_map(|(y, row)| row.chars().enumerate().map(move |(x, c)| (x, y, c)))
        .find(|&(_, _, c)| c == key)
        .map(|(x, y, _)| (x, y))
        .unwrap()
}

fn generate_paths(
    pad: &[&str],
    (x, y): (usize, usize),
    target: (usize, usize),
    path: String,
) -> Vec<String> {
    let mut results = Vec::new();
    if (x, y) == target {
        results.push(path.clone() + "A");
    }
    let (target_x, target_y) = target;
    let directions = [
        (target_x < x && x > 0, x.wrapping_sub(1), y, "<"),
        (target_y < y && y > 0, x, y.wrapping_sub(1), "^"),
        (target_y > y && y < pad.len() - 1, x, y + 1, "v"),
        (target_x > x && x < pad[0].len() - 1, x + 1, y, ">"),
    ];
    for &(condition, new_x, new_y, dir) in &directions {
        if condition && pad[new_y].as_bytes()[new_x] != b' ' {
            results.extend(generate_paths(
                pad,
                (new_x, new_y),
                target,
                path.clone() + dir,
            ));
        }
    }
    results
}

fn path(pad: &[&str], from: char, to: char) -> String {
    // find the minimum direction changes so that we dont have to move
    generate_paths(pad, find(pad, from), find(pad, to), String::new())
        .into_iter()
        .min_by_key(|path| {
            path.chars()
                .zip(path.chars().skip(1))
                .filter(|(a, b)| a != b)
                .count()
        })
        .unwrap()
}

#[cached]
fn solve(sequence: String, level: usize, limit: u8) -> usize {
    if level > limit as usize {
        return sequence.len();
    }
    let pad: &[&str] = if level == 0 { &NUM_PAD } else { &DIR_PAD };
    ('A'.to_string() + &*sequence)
        .chars()
        .zip(sequence.chars())
        .map(|(from, to)| solve(path(pad, from, to), level + 1, limit))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
029A
980A
179A
456A
379A";

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 126384);
    }
}
