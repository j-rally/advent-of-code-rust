//! # Day 5: A Maze of Twisty Trampolines, All Alike
//!
//! Direct simulation of the jump list; part 2 decrements offsets of three or more.

pub fn parse(input: &str) -> Vec<i32> {
    input
        .split_whitespace()
        .map(|n| n.parse().unwrap())
        .collect()
}

fn run(jumps: &[i32], strange: bool) -> usize {
    let mut jumps = jumps.to_vec();
    let mut pc: i32 = 0;
    let mut steps = 0;
    while pc >= 0 && (pc as usize) < jumps.len() {
        let j = &mut jumps[pc as usize];
        let offset = *j;
        if strange && offset >= 3 {
            *j -= 1;
        } else {
            *j += 1;
        }
        pc += offset;
        steps += 1;
    }
    steps
}

pub fn part1(jumps: &[i32]) -> usize {
    run(jumps, false)
}

pub fn part2(jumps: &[i32]) -> usize {
    run(jumps, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(&parse("0\n3\n0\n1\n-3\n")), 5);
        assert_eq!(part2(&parse("0\n3\n0\n1\n-3\n")), 10);
    }
}
