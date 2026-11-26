//! # Day 4: Repose Record
//!
//! Sort the log lexically (timestamps sort naturally), then build a per-guard histogram of
//! minutes asleep. Both strategies are simple queries on that histogram.
use crate::util::parse::*;
use rustc_hash::FxHashMap;

fn read_input(input: &str) -> FxHashMap<usize, [u32; 60]> {
    let mut lines: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    lines.sort_unstable();
    let mut guards: FxHashMap<usize, [u32; 60]> = FxHashMap::default();
    let mut guard = 0;
    let mut start = 0;
    for line in lines {
        let minute: usize = (&line[15..17]).unsigned();
        if line.contains("Guard") {
            guard = (&line[19..]).unsigned();
        } else if line.contains("falls") {
            start = minute;
        } else {
            let hist = guards.entry(guard).or_insert([0; 60]);
            for count in &mut hist[start..minute] {
                *count += 1;
            }
        }
    }
    guards
}

fn best_minute(hist: &[u32; 60]) -> usize {
    (0..60).max_by_key(|&m| hist[m]).unwrap()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let guards = read_input(input);
    let (id, hist) = guards
        .iter()
        .max_by_key(|(_, h)| h.iter().sum::<u32>())
        .unwrap();
    id * best_minute(hist)
}

pub fn part2(input: &str) -> usize {
    let guards = read_input(input);
    let (id, hist) = guards
        .iter()
        .max_by_key(|(_, h)| h.iter().max().copied())
        .unwrap();
    id * best_minute(hist)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
[1518-11-01 00:00] Guard #10 begins shift
[1518-11-01 00:05] falls asleep
[1518-11-01 00:25] wakes up
[1518-11-01 00:30] falls asleep
[1518-11-01 00:55] wakes up
[1518-11-01 23:58] Guard #99 begins shift
[1518-11-02 00:40] falls asleep
[1518-11-02 00:50] wakes up
[1518-11-03 00:05] Guard #10 begins shift
[1518-11-03 00:24] falls asleep
[1518-11-03 00:29] wakes up
[1518-11-04 00:02] Guard #99 begins shift
[1518-11-04 00:36] falls asleep
[1518-11-04 00:46] wakes up
[1518-11-05 00:03] Guard #99 begins shift
[1518-11-05 00:45] falls asleep
[1518-11-05 00:55] wakes up
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE), 240);
        assert_eq!(part2(EXAMPLE), 4455);
    }
}
