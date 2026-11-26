//! # Day 19: Go With The Flow
//!
//! The program computes the sum of divisors of a number set up by an initialisation block.
//! We run the elfcode until it first jumps back to instruction 1 (the main loop), take the
//! largest register as that number, and sum its divisors directly.
use super::day16::{execute, parse_program, Program};

/// Runs the program from scratch with the given registers until `stop` returns true or it
/// halts. Returns the registers.
pub(crate) fn run(
    program: &Program,
    mut regs: [usize; 6],
    mut stop: impl FnMut(usize, &[usize; 6]) -> bool,
) -> [usize; 6] {
    let mut ip = 0;
    while ip < program.code.len() {
        if stop(ip, &regs) {
            break;
        }
        regs[program.ip] = ip;
        let [op, a, b, c] = program.code[ip];
        execute(op, a, b, c, &mut regs);
        ip = regs[program.ip] + 1;
    }
    regs
}

fn divisor_sum(n: usize) -> usize {
    let mut sum = 0;
    let mut d = 1;
    while d * d <= n {
        if n % d == 0 {
            sum += d;
            if d * d != n {
                sum += n / d;
            }
        }
        d += 1;
    }
    sum
}

fn solve(input: &str, r0: usize) -> usize {
    let program = parse_program(input);
    let mut steps = 0;
    let mut reached_loop = false;
    let regs = run(&program, [r0, 0, 0, 0, 0, 0], |ip, _| {
        steps += 1;
        reached_loop = steps > 1 && ip == 1;
        reached_loop
    });
    if reached_loop {
        divisor_sum(*regs.iter().max().unwrap())
    } else {
        regs[0]
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    solve(input, 0)
}

pub fn part2(input: &str) -> usize {
    solve(input, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
#ip 0
seti 5 0 1
seti 6 0 2
addi 0 1 0
addr 1 2 3
setr 1 0 0
seti 8 0 4
seti 9 0 5
";

    #[test]
    fn example() {
        let program = parse_program(EXAMPLE);
        let regs = run(&program, [0; 6], |_, _| false);
        assert_eq!(regs, [6, 5, 6, 0, 0, 9]);
        assert_eq!(divisor_sum(12), 28);
        assert_eq!(divisor_sum(1), 1);
    }
}
