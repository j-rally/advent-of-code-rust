//! # Day 3: Crossed Wires
//!
//! Traces each wire cell by cell, recording the step count at which it first reaches each
//! point; the crossings are the points both wires visit.
use crate::util::point::{ORIGIN, Point};
use std::collections::HashMap;

/// For each wire, the number of steps taken to first reach every point it visits.
pub struct Wires([HashMap<Point, u32>; 2]);

pub fn parse(input: &str) -> Wires {
    let mut lines = input.lines();
    Wires([0, 1].map(|_| trace(lines.next().unwrap())))
}

fn trace(line: &str) -> HashMap<Point, u32> {
    let mut costs = HashMap::new();
    let mut position = ORIGIN;
    let mut cost = 0;
    for step in line.trim().split(',') {
        let direction = Point::from_direction(step.as_bytes()[0]).expect("invalid direction");
        let distance: u32 = step[1..].parse().unwrap();
        for _ in 0..distance {
            costs.entry(position).or_insert(cost);
            position += direction;
            cost += 1;
        }
    }
    costs
}

/// Points visited by both wires, excluding the shared origin.
fn crossings(wires: &Wires) -> impl Iterator<Item = (Point, u32)> + '_ {
    let [first, second] = &wires.0;
    first
        .iter()
        .filter(|&(&p, _)| p != ORIGIN)
        .filter_map(|(p, cost)| second.get(p).map(|other| (*p, cost + other)))
}

pub fn part1(wires: &Wires) -> i64 {
    crossings(wires)
        .map(|(p, _)| ORIGIN.manhattan_distance(&p))
        .min()
        .unwrap()
}

pub fn part2(wires: &Wires) -> u32 {
    crossings(wires).map(|(_, cost)| cost).min().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "R75,D30,R83,U83,L12,D49,R71,U7,L72
U62,R66,U55,R34,D71,R55,D58,R83";

    #[test]
    fn part1_test() {
        assert_eq!(part1(&parse("R8,U5,L5,D3\nU7,R6,D4,L4")), 6);
        assert_eq!(part1(&parse(EXAMPLE)), 159);
    }

    #[test]
    fn part2_test() {
        assert_eq!(part2(&parse("R8,U5,L5,D3\nU7,R6,D4,L4")), 30);
        assert_eq!(part2(&parse(EXAMPLE)), 610);
    }
}
