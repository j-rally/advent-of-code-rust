//! # Day 25: Clock Signal
//!
//! Try `a = 1, 2, ...` on the day 12 assembunny interpreter and accept the
//! first value whose first 64 outputs alternate 0, 1, 0, 1, ...

use super::day12::{Ins, run};

/// The assembunny program, parsed by day 12.
pub fn parse(input: &str) -> Vec<Ins> {
    super::day12::parse(input)
}

pub fn part1(prog: &[Ins]) -> i64 {
    (1..).find(|&a| clock(prog, a)).unwrap()
}

pub fn part2(_: &[Ins]) -> &'static str {
    "Merry Christmas!"
}

/// Does starting with register `a` produce 64 alternating 0, 1 outputs?
fn clock(prog: &[Ins], a: i64) -> bool {
    let mut prog = prog.to_vec();
    let mut regs = [a, 0, 0, 0];
    let mut count = 0;
    let mut ok = true;
    run(&mut prog, &mut regs, |v| {
        if v != count % 2 {
            ok = false;
            return false;
        }
        count += 1;
        count < 64
    });
    ok && count == 64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        // Toy program that alternates 0, 1 only when started with a = 0.
        let prog = parse("out a\ninc a\nout a\ndec a\njnz 1 -4\n");
        assert!(clock(&prog, 0));
        assert!(!clock(&prog, 1));
        assert_eq!(part2(&prog), "Merry Christmas!");
    }
}
