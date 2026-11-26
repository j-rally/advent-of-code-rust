//! # Day 6: Probably a Fire Hazard
//!
//! Apply every instruction directly to a 1000x1000 grid, one row slice at a
//! time, which the compiler vectorises well.

use crate::util::parse::*;

#[derive(Clone, Copy)]
pub enum Op {
    On,
    Off,
    Toggle,
}

/// An operation applied to the inclusive rectangle `[x1, y1, x2, y2]`.
pub struct Instruction {
    op: Op,
    rect: [usize; 4],
}

pub fn parse(input: &str) -> Vec<Instruction> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let op = if line.starts_with("turn on") {
                Op::On
            } else if line.starts_with("turn off") {
                Op::Off
            } else {
                Op::Toggle
            };
            let n: Vec<usize> = line.iter_unsigned().collect();
            Instruction {
                op,
                rect: [n[0], n[1], n[2], n[3]],
            }
        })
        .collect()
}

pub fn part1(instructions: &[Instruction]) -> u32 {
    run(instructions, |op, v| match op {
        Op::On => *v = 1,
        Op::Off => *v = 0,
        Op::Toggle => *v ^= 1,
    })
}

pub fn part2(instructions: &[Instruction]) -> u32 {
    run(instructions, |op, v| match op {
        Op::On => *v += 1,
        Op::Off => *v = v.saturating_sub(1),
        Op::Toggle => *v += 2,
    })
}

/// Applies every instruction with `apply` and returns the total brightness.
fn run(instructions: &[Instruction], apply: fn(Op, &mut u32)) -> u32 {
    let mut grid = vec![0u32; 1_000_000];
    for &Instruction { op, rect } in instructions {
        let [x1, y1, x2, y2] = rect;
        for y in y1..=y2 {
            grid[y * 1000 + x1..=y * 1000 + x2]
                .iter_mut()
                .for_each(|v| apply(op, v));
        }
    }
    grid.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let ex = "turn on 0,0 through 999,999\ntoggle 0,0 through 999,0\nturn off 499,499 through 500,500";
        assert_eq!(part1(&parse(ex)), 1_000_000 - 1000 - 4);
        assert_eq!(part2(&parse("turn on 0,0 through 0,0")), 1);
        assert_eq!(part2(&parse("toggle 0,0 through 999,999")), 2_000_000);
    }
}
