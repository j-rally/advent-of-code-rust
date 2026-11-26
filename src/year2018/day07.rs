//! # Day 7: The Sum of Its Parts
//!
//! Dependencies are stored as bitmasks. Part 1 repeatedly picks the alphabetically first
//! ready step; part 2 simulates the workers event by event.

fn read_input(input: &str) -> (u32, [u32; 26]) {
    let mut present = 0u32;
    let mut deps = [0u32; 26];
    for line in input.lines().filter(|l| l.len() > 36) {
        let b = line.as_bytes();
        let (before, after) = ((b[5] - b'A') as usize, (b[36] - b'A') as usize);
        present |= (1 << before) | (1 << after);
        deps[after] |= 1 << before;
    }
    (present, deps)
}

fn ready(todo: u32, done: u32, deps: &[u32; 26]) -> Option<usize> {
    (0..26).find(|&i| todo & (1 << i) != 0 && deps[i] & !done == 0)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> String {
    let (mut todo, deps) = read_input(input);
    let mut done = 0u32;
    let mut order = String::new();
    while let Some(next) = ready(todo, done, &deps) {
        todo &= !(1 << next);
        done |= 1 << next;
        order.push((b'A' + next as u8) as char);
    }
    order
}

fn schedule(input: &str, workers: usize, base: u32) -> u32 {
    let (mut todo, deps) = read_input(input);
    let mut done = 0u32;
    let mut time = 0;
    // (finish time, step)
    let mut active: Vec<(u32, usize)> = Vec::new();
    while todo != 0 || !active.is_empty() {
        while active.len() < workers {
            match ready(todo, done, &deps) {
                Some(step) => {
                    todo &= !(1 << step);
                    active.push((time + base + step as u32 + 1, step));
                }
                None => break,
            }
        }
        let next = active.iter().map(|a| a.0).min().unwrap();
        time = next;
        active.retain(|&(t, step)| {
            if t == next {
                done |= 1 << step;
                false
            } else {
                true
            }
        });
    }
    time
}

pub fn part2(input: &str) -> u32 {
    schedule(input, 5, 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Step C must be finished before step A can begin.
Step C must be finished before step F can begin.
Step A must be finished before step B can begin.
Step A must be finished before step D can begin.
Step B must be finished before step E can begin.
Step D must be finished before step E can begin.
Step F must be finished before step E can begin.
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE), "CABDFE");
        assert_eq!(schedule(EXAMPLE, 2, 0), 15);
    }
}
