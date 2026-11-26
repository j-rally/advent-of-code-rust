//! # Day 12: The N-Body Problem
//!
//! Simulates the moons directly. The axes are independent, so part 2 finds each axis's
//! cycle length separately and returns their least common multiple.

type Axis = ([i64; 4], [i64; 4]);

fn read_input(input: &str) -> [Axis; 3] {
    let mut axes = [([0; 4], [0; 4]); 3];
    for (i, line) in input.lines().filter(|l| !l.trim().is_empty()).enumerate() {
        let nums: Vec<i64> = line
            .split(|c: char| !(c.is_ascii_digit() || c == '-'))
            .filter(|s| !s.is_empty())
            .map(|s| s.parse().unwrap())
            .collect();
        for (a, axis) in axes.iter_mut().enumerate() {
            axis.0[i] = nums[a];
        }
    }
    axes
}

fn step(axis: &mut Axis) {
    let (pos, vel) = axis;
    for i in 0..4 {
        for j in 0..4 {
            vel[i] += (pos[j] - pos[i]).signum();
        }
    }
    for i in 0..4 {
        pos[i] += vel[i];
    }
}

pub fn energy(input: &str, steps: usize) -> i64 {
    let mut axes = read_input(input);
    for axis in axes.iter_mut() {
        for _ in 0..steps {
            step(axis);
        }
    }
    (0..4)
        .map(|i| {
            let pot: i64 = axes.iter().map(|a| a.0[i].abs()).sum();
            let kin: i64 = axes.iter().map(|a| a.1[i].abs()).sum();
            pot * kin
        })
        .sum()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i64 {
    energy(input, 1000)
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

pub fn part2(input: &str) -> u64 {
    read_input(input)
        .iter()
        .map(|&start| {
            // The motion is reversible, so the first repeated state is the initial one.
            let mut axis = start;
            let mut n = 0u64;
            loop {
                step(&mut axis);
                n += 1;
                if axis == start {
                    return n;
                }
            }
        })
        .fold(1, |acc, n| acc / gcd(acc, n) * n)
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "<x=-1, y=0, z=2>\n<x=2, y=-10, z=-7>\n<x=4, y=-8, z=8>\n<x=3, y=5, z=-1>";
    const B: &str = "<x=-8, y=-10, z=0>\n<x=5, y=5, z=10>\n<x=2, y=-7, z=3>\n<x=9, y=-8, z=-3>";

    #[test]
    fn examples() {
        assert_eq!(energy(A, 10), 179);
        assert_eq!(energy(B, 100), 1940);
        assert_eq!(part2(A), 2772);
        assert_eq!(part2(B), 4686774924);
    }
}
