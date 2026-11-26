//! # Day 13: Shuttle Search
//!
//! Part 1 takes the bus with the smallest wait. Part 2 is the Chinese remainder theorem,
//! solved by sieving: once a bus lines up, step by the product of the aligned bus IDs.
/// The earliest departure time, and each bus as `(offset, id)`.
pub fn parse(input: &str) -> (u64, Vec<(u64, u64)>) {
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

pub fn part1((earliest, buses): &(u64, Vec<(u64, u64)>)) -> u64 {
    let (wait, id) = buses
        .iter()
        .map(|&(_, id)| ((id - earliest % id) % id, id))
        .min()
        .unwrap();
    wait * id
}

pub fn part2((_, buses): &(u64, Vec<(u64, u64)>)) -> u64 {
    let (mut t, mut step) = (0u64, 1u64);
    for &(offset, id) in buses {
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
        assert_eq!(part1(&parse(EXAMPLE)), 295);
        assert_eq!(part2(&parse(EXAMPLE)), 1068781);
        assert_eq!(part2(&parse("0\n1789,37,47,1889")), 1202161486);
    }
}
