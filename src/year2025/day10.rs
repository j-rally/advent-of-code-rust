//! # Day 10: Factory
//!
//! Part 1 tries every subset of buttons (each is pressed at most once). Part 2 enumerates the
//! joltage pattern of every button subset, then recursively matches the target's parity with a
//! pattern and halves the remainder, memoising on the remaining target.
use itertools::Itertools;
use rustc_hash::FxHashMap;

/// One machine: its indicator light diagram, buttons, and joltage requirements.
#[derive(Debug)]
pub struct Puzzle {
    lights: Vec<bool>,
    buttons: Vec<Vec<usize>>,
    target_joltage: Vec<usize>,
}

pub fn parse(input: &str) -> Vec<Puzzle> {
    input.lines().map(parse_line).collect()
}

pub fn part1(puzzles: &[Puzzle]) -> usize {
    puzzles.iter().map(solve_puzzle).sum()
}

pub fn part2(puzzles: &[Puzzle]) -> usize {
    puzzles.iter().map(solve_joltage).sum()
}

fn parse_line(line: &str) -> Puzzle {
    let parse_between = |start_char, end_char| {
        line.find(start_char)
            .and_then(|s| line[s..].find(end_char).map(|e| &line[s + 1..s + e]))
    };

    let lights = parse_between('[', ']')
        .map(|s| s.chars().map(|c| c == '#').collect())
        .unwrap_or_default();

    let buttons = line
        .match_indices('(')
        .filter_map(|(i, _)| {
            line[i..].find(')').map(|j| {
                line[i + 1..i + j]
                    .split(',')
                    .filter_map(|s| s.trim().parse().ok())
                    .collect()
            })
        })
        .collect();

    let target_joltage = parse_between('{', '}')
        .map(|s| s.split(',').filter_map(|s| s.trim().parse().ok()).collect())
        .unwrap_or_default();

    Puzzle {
        lights,
        buttons,
        target_joltage,
    }
}

fn solve_puzzle(puzzle: &Puzzle) -> usize {
    (0..(1 << puzzle.buttons.len()))
        .filter_map(|mask| {
            let mut state = vec![false; puzzle.lights.len()];
            let mut presses = 0;

            for (i, button) in puzzle.buttons.iter().enumerate() {
                if (mask >> i) & 1 == 1 {
                    presses += 1;
                    for &idx in button {
                        if idx < state.len() {
                            state[idx] = !state[idx];
                        }
                    }
                }
            }

            (state == puzzle.lights).then_some(presses)
        })
        .min()
        .unwrap_or(usize::MAX)
}

fn generate_patterns(buttons: &[Vec<usize>], num_indices: usize) -> Vec<(Vec<usize>, usize)> {
    let mut patterns = Vec::new();

    for len in 0..=buttons.len() {
        for combo in (0..buttons.len()).combinations(len) {
            let mut pattern = vec![0; num_indices];
            for i in combo {
                for &idx in &buttons[i] {
                    if idx < num_indices {
                        pattern[idx] += 1;
                    }
                }
            }
            patterns.push((pattern, len));
        }
    }
    patterns
}

fn solve_recursive(
    patterns: &[(Vec<usize>, usize)],
    goal: Vec<usize>,
    cache: &mut FxHashMap<Vec<usize>, usize>,
) -> usize {
    if goal.iter().all(|&x| x == 0) {
        return 0;
    }

    if let Some(&result) = cache.get(&goal) {
        return result;
    }

    let result = patterns
        .iter()
        .filter(|(p, _)| p.iter().zip(&goal).all(|(p, g)| p <= g && p % 2 == g % 2))
        .filter_map(|(p, cost)| {
            let new_goal: Vec<_> = p.iter().zip(&goal).map(|(p, g)| (g - p) / 2).collect();
            let sub_result = solve_recursive(patterns, new_goal, cache);
            (sub_result != usize::MAX).then(|| cost + 2 * sub_result)
        })
        .min()
        .unwrap_or(usize::MAX);

    cache.insert(goal, result);
    result
}

fn solve_joltage(puzzle: &Puzzle) -> usize {
    let patterns = generate_patterns(&puzzle.buttons, puzzle.target_joltage.len());
    let mut cache = FxHashMap::default();
    solve_recursive(&patterns, puzzle.target_joltage.clone(), &mut cache)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 7);
    }

    #[test]
    fn test_parse() {
        let puzzle = parse_line("[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}");
        assert_eq!(puzzle.lights, vec![false, true, true, false]);
        assert_eq!(
            puzzle.buttons,
            vec![
                vec![3],
                vec![1, 3],
                vec![2],
                vec![2, 3],
                vec![0, 2],
                vec![0, 1]
            ]
        );
        assert_eq!(puzzle.target_joltage, vec![3, 5, 4, 7]);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 33);
    }
}
