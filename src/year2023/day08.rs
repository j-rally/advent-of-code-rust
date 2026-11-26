//! # Day 8: Haunted Wasteland
//!
//! Follow the left/right instructions through the node map. Part 2 walks each `..A` start to its
//! first `..Z` node and takes the least common multiple of those cycle lengths.
use regex::Regex;
use std::collections::HashMap;

pub struct Network {
    steps: Vec<Dir>,
    map: HashMap<String, (String, String)>,
}

enum Dir {
    Left,
    Right,
}

pub fn parse(input: &str) -> Network {
    let mut lines = input.lines();
    let steps = lines
        .next()
        .unwrap()
        .chars()
        .map(|c| if c == 'L' { Dir::Left } else { Dir::Right })
        .collect();

    let re = Regex::new(r"\w+").unwrap();
    let map = lines
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let mut iter = re.find_iter(l).map(|m| m.as_str().to_string());
            let key = iter.next().unwrap();
            let left = iter.next().unwrap();
            let right = iter.next().unwrap();
            (key, (left, right))
        })
        .collect();
    Network { steps, map }
}

pub fn part1(network: &Network) -> u32 {
    steps_until(network, "AAA", |key| key == "ZZZ")
}

pub fn part2(network: &Network) -> u128 {
    let counts: Vec<u128> = network
        .map
        .keys()
        .filter(|key| key.ends_with('A'))
        .map(|key| steps_until(network, key, |k| k.ends_with('Z')).into())
        .collect();
    lcm(&counts)
}

fn steps_until(network: &Network, start: &str, done: impl Fn(&str) -> bool) -> u32 {
    let mut key = start;
    let mut count = 0;
    for dir in network.steps.iter().cycle() {
        if done(key) {
            break;
        }
        let (left, right) = &network.map[key];
        key = match dir {
            Dir::Left => left,
            Dir::Right => right,
        };
        count += 1;
    }
    count
}

fn lcm(nums: &[u128]) -> u128 {
    if nums.len() == 1 {
        return nums[0];
    }
    let a = nums[0];
    let b = lcm(&nums[1..]);
    a * b / gcd_of_two_numbers(a, b)
}

fn gcd_of_two_numbers(a: u128, b: u128) -> u128 {
    if b == 0 {
        return a;
    }
    gcd_of_two_numbers(b, a % b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "LLR

AAA = (BBB, BBB)
BBB = (AAA, ZZZ)
ZZZ = (ZZZ, ZZZ)";
        assert_eq!(part1(&parse(input)), 6);
    }

    #[test]
    fn test_part2() {
        let input = "LR

11A = (11B, XXX)
11B = (XXX, 11Z)
11Z = (11B, XXX)
22A = (22B, XXX)
22B = (22C, 22C)
22C = (22Z, 22Z)
22Z = (22B, 22B)
XXX = (XXX, XXX)";
        assert_eq!(part2(&parse(input)), 6);
    }
}
