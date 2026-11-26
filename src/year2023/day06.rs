//! # Day 6: Wait For It
//!
//! Try every hold time and count those that beat the record. Part 2 reads each line as one number
//! by concatenating the digits of the part 1 numbers.

pub struct Race {
    time: u64,
    record: u64,
}

impl Race {
    fn ways_to_win(&self) -> u64 {
        (0..self.time)
            .filter(|&held_time| held_time * (self.time - held_time) > self.record)
            .count() as u64
    }
}

pub fn parse(input: &str) -> Vec<Race> {
    let mut lines = input.lines().map(|line| {
        line.split_whitespace()
            .skip(1)
            .map(|x| x.parse().unwrap())
            .collect::<Vec<u64>>()
    });
    let times = lines.next().unwrap();
    let records = lines.next().unwrap();
    times
        .into_iter()
        .zip(records)
        .map(|(time, record)| Race { time, record })
        .collect()
}

pub fn part1(races: &[Race]) -> u64 {
    races.iter().map(Race::ways_to_win).product()
}

pub fn part2(races: &[Race]) -> u64 {
    let join = |f: fn(&Race) -> u64| -> u64 {
        races
            .iter()
            .map(|r| f(r).to_string())
            .collect::<String>()
            .parse()
            .unwrap()
    };
    let race = Race {
        time: join(|r| r.time),
        record: join(|r| r.record),
    };
    race.ways_to_win()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Time:      7  15   30
Distance:  9  40  200";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 288);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 71503);
    }
}
