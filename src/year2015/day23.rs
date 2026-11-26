//! # Day 23: Opening the Turing Lock
//!
//! A tiny two-register interpreter. Part 1 starts with `a = 0`, part 2 with
//! `a = 1`; both report register `b` when the program halts.

#[derive(Clone, Copy)]
enum Instr {
    Hlf(usize),
    Tpl(usize),
    Inc(usize),
    Jmp(i64),
    Jie(usize, i64),
    Jio(usize, i64),
}

fn read_input(input: &str) -> Vec<Instr> {
    let reg = |s: &str| (s.trim_end_matches(',') != "a") as usize;
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let t: Vec<&str> = line.split_whitespace().collect();
            let off = |s: &str| s.parse::<i64>().unwrap();
            match t[0] {
                "hlf" => Instr::Hlf(reg(t[1])),
                "tpl" => Instr::Tpl(reg(t[1])),
                "inc" => Instr::Inc(reg(t[1])),
                "jmp" => Instr::Jmp(off(t[1])),
                "jie" => Instr::Jie(reg(t[1]), off(t[2])),
                "jio" => Instr::Jio(reg(t[1]), off(t[2])),
                _ => panic!("unknown instruction {line}"),
            }
        })
        .collect()
}

fn run(program: &[Instr], a: u64) -> [u64; 2] {
    let mut r = [a, 0];
    let mut pc = 0i64;
    while let Some(&instr) = usize::try_from(pc).ok().and_then(|i| program.get(i)) {
        pc += match instr {
            Instr::Hlf(x) => {
                r[x] /= 2;
                1
            }
            Instr::Tpl(x) => {
                r[x] *= 3;
                1
            }
            Instr::Inc(x) => {
                r[x] += 1;
                1
            }
            Instr::Jmp(o) => o,
            Instr::Jie(x, o) => {
                if r[x] % 2 == 0 {
                    o
                } else {
                    1
                }
            }
            Instr::Jio(x, o) => {
                if r[x] == 1 {
                    o
                } else {
                    1
                }
            }
        };
    }
    r
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u64 {
    run(&read_input(input), 0)[1]
}

pub fn part2(input: &str) -> u64 {
    run(&read_input(input), 1)[1]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let program = read_input("inc a\njio a, +2\ntpl a\ninc a\n");
        assert_eq!(run(&program, 0), [2, 0]);
    }
}
