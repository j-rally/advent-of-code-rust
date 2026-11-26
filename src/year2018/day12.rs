//! # Day 12: Subterranean Sustainability
//!
//! Simulate the pots with an offset-tracked vector. The pattern eventually becomes a glider
//! that shifts by a constant amount per generation, so part 2 extrapolates linearly.

/// The initial pots, and the rule outcome for each 5-pot window read as a binary number.
pub fn parse(input: &str) -> (Vec<bool>, [bool; 32]) {
    let mut lines = input.lines().map(str::trim);
    let initial = lines.next().unwrap().trim_start_matches("initial state: ");
    let state = initial.bytes().map(|b| b == b'#').collect();
    let mut rules = [false; 32];
    for line in lines.filter(|l| l.len() >= 10) {
        let b = line.as_bytes();
        let idx = b[..5]
            .iter()
            .fold(0, |acc, &c| (acc << 1) | (c == b'#') as usize);
        rules[idx] = b[9] == b'#';
    }
    (state, rules)
}

/// Advances one generation. Returns the new state (trimmed) and its new offset.
fn step(state: &[bool], offset: i64, rules: &[bool; 32]) -> (Vec<bool>, i64) {
    let mut next = Vec::with_capacity(state.len() + 4);
    let mut window = 0usize;
    // Output index i corresponds to pot offset - 2 + i.
    for i in 0..state.len() + 4 {
        let incoming = state.get(i).copied().unwrap_or(false) as usize;
        window = ((window << 1) | incoming) & 31;
        next.push(rules[window]);
    }
    let mut offset = offset - 2;
    let first = next.iter().position(|&p| p).unwrap_or(next.len());
    let last = next.iter().rposition(|&p| p).map_or(first, |i| i + 1);
    offset += first as i64;
    (next[first..last].to_vec(), offset)
}

fn sum(state: &[bool], offset: i64) -> i64 {
    state
        .iter()
        .enumerate()
        .filter(|&(_, &p)| p)
        .map(|(i, _)| i as i64 + offset)
        .sum()
}

fn run((initial, rules): &(Vec<bool>, [bool; 32]), generations: i64) -> i64 {
    let mut state = initial.clone();
    let mut offset = 0;
    for r#gen in 0..generations {
        let (next, next_offset) = step(&state, offset, rules);
        if next == state {
            let remaining = generations - r#gen;
            let count = state.iter().filter(|&&p| p).count() as i64;
            return sum(&state, offset) + remaining * (next_offset - offset) * count;
        }
        state = next;
        offset = next_offset;
    }
    sum(&state, offset)
}

pub fn part1(input: &(Vec<bool>, [bool; 32])) -> i64 {
    run(input, 20)
}

pub fn part2(input: &(Vec<bool>, [bool; 32])) -> i64 {
    run(input, 50_000_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
initial state: #..#.#..##......###...###

...## => #
..#.. => #
.#... => #
.#.#. => #
.#.## => #
.##.. => #
.#### => #
#.#.# => #
#.### => #
##.#. => #
##.## => #
###.. => #
###.# => #
####. => #
";

    #[test]
    fn examples() {
        let input = parse(EXAMPLE);
        assert_eq!(part1(&input), 325);
        // Brute force and extrapolation must agree.
        let (mut state, rules) = input.clone();
        let mut offset = 0;
        for _ in 0..300 {
            (state, offset) = step(&state, offset, &rules);
        }
        assert_eq!(run(&input, 300), sum(&state, offset));
    }
}
