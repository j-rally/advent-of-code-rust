//! # Day 14: Restroom Redoubt
//!
//! Part 1 moves every robot 100 seconds at once with wrapping arithmetic. Part 2 steps second by
//! second until some robot is the tip of a filled triangle six rows tall: the tree's top.
use crate::util::grid::Grid;
use crate::util::point::Point;
use regex::Regex;

const WIDTH: i64 = 101;
const HEIGHT: i64 = 103;

pub struct Robot {
    position: Point,
    velocity: Point,
}

pub fn parse(input: &str) -> Vec<Robot> {
    let re = Regex::new(r"(-?\d+),(-?\d+) v=(-?\d+),(-?\d+)").unwrap();
    input
        .lines()
        .map(|line| {
            let caps = re.captures(line).unwrap();
            let n = |i: usize| caps[i].parse().unwrap();
            Robot {
                position: Point::new(n(1), n(2)),
                velocity: Point::new(n(3), n(4)),
            }
        })
        .collect()
}

pub fn part1(robots: &[Robot]) -> u32 {
    safety_factor(robots, WIDTH, HEIGHT)
}

pub fn part2(robots: &[Robot]) -> u32 {
    let mut grid = Grid::new(WIDTH, HEIGHT, false);
    for second in 1.. {
        grid.cells.fill(false);
        for robot in robots {
            grid[position_after(robot, second, WIDTH, HEIGHT)] = true;
        }
        // check if triangle exists with top 2 sides with length at least 6
        let occupied = |p: Point| grid.get(p) == Some(&true);
        let found = grid.points().any(|p| {
            (0..6).all(|i| {
                occupied(Point::new(p.x - i, p.y + i)) && occupied(Point::new(p.x + i, p.y + i))
            })
        });
        if found {
            return second as u32;
        }
    }
    unreachable!()
}

fn position_after(robot: &Robot, seconds: i64, width: i64, height: i64) -> Point {
    let p = robot.position + robot.velocity * seconds;
    Point::new(p.x.rem_euclid(width), p.y.rem_euclid(height))
}

/// Product of the robot counts in each quadrant after 100 seconds.
fn safety_factor(robots: &[Robot], width: i64, height: i64) -> u32 {
    let middle_x = width / 2;
    let middle_y = height / 2;
    let mut quadrant_counts = [0; 4];
    for robot in robots {
        let p = position_after(robot, 100, width, height);
        if p.x == middle_x || p.y == middle_y {
            continue;
        }
        let quadrant = usize::from(p.x > middle_x) + 2 * usize::from(p.y > middle_y);
        quadrant_counts[quadrant] += 1;
    }
    quadrant_counts.iter().product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
p=0,4 v=3,-3
p=6,3 v=-1,-3
p=10,3 v=-1,2
p=2,0 v=2,-1
p=0,0 v=1,3
p=3,0 v=-2,-2
p=7,6 v=-1,-3
p=3,0 v=-1,-2
p=9,3 v=2,3
p=7,3 v=-1,2
p=2,4 v=2,-3
p=9,5 v=-3,-3";

    #[test]
    fn part1_example() {
        // The example room is 11 by 7 rather than 101 by 103.
        assert_eq!(safety_factor(&parse(EXAMPLE), 11, 7), 12);
    }
}
