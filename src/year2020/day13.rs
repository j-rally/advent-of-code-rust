//! # Day 13: Shuttle Search
//!
//! Part 1 takes the bus with the smallest wait. Part 2 is the Chinese remainder theorem,
//! solved by sieving: once a bus lines up, step by the product of the aligned bus IDs.
fn read_input(input: &str) -> (u64, Vec<(u64, u64)>) {
    let mut lines = input.split_ascii_whitespace();
    let earliest = lines.next().unwrap().parse().unwrap();
    let buses = lines
        .next()
        .unwrap()
        .split(',')
        .enumerate()
        .filter_map(|(i, s)| s.parse().ok().map(|id| (i as u64, id)))
        .collect();
    (earliest, buses)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let (earliest, buses) = read_input(input);
    let (wait, id) = buses
        .iter()
        .map(|&(_, id)| ((id - earliest % id) % id, id))
        .min()
        .unwrap();
    wait * id
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let (_, buses) = read_input(input);
    let (mut t, mut step) = (0u64, 1u64);
    for (offset, id) in buses {
        while (t + offset) % id != 0 {
            t += step;
        }
        step *= id;
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "939\n7,13,x,x,59,x,31,19\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "295");
        assert_eq!(part2(EXAMPLE).to_string(), "1068781");
        assert_eq!(part2("0\n1789,37,47,1889").to_string(), "1202161486");
    }
}
