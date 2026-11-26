//! # Day 12: Leonardo's Monorail
//!
//! A shared assembunny interpreter (also used by days 23 and 25). Common
//! addition and multiplication loops are recognised and executed in one step.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Arg {
    Reg(usize),
    Val(i64),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Ins {
    Cpy(Arg, Arg),
    Inc(Arg),
    Dec(Arg),
    Jnz(Arg, Arg),
    Tgl(Arg),
    Out(Arg),
}

use Arg::*;
use Ins::*;

fn arg(s: &str) -> Arg {
    match s.as_bytes()[0] {
        b @ b'a'..=b'd' => Reg((b - b'a') as usize),
        _ => Val(s.parse().unwrap()),
    }
}

pub(crate) fn read_input(input: &str) -> Vec<Ins> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|line| {
            let w: Vec<&str> = line.split_whitespace().collect();
            match w[0] {
                "cpy" => Cpy(arg(w[1]), arg(w[2])),
                "inc" => Inc(arg(w[1])),
                "dec" => Dec(arg(w[1])),
                "jnz" => Jnz(arg(w[1]), arg(w[2])),
                "tgl" => Tgl(arg(w[1])),
                "out" => Out(arg(w[1])),
                _ => panic!("unknown instruction {line}"),
            }
        })
        .collect()
}

/// Runs the program until it halts or `out` returns `false`.
pub(crate) fn run(prog: &mut [Ins], regs: &mut [i64; 4], mut out: impl FnMut(i64) -> bool) {
    let val = |regs: &[i64; 4], a: Arg| match a {
        Reg(r) => regs[r],
        Val(v) => v,
    };
    let mut pc = 0i64;
    while pc >= 0 && (pc as usize) < prog.len() {
        let p = pc as usize;
        // Multiplication: cpy s c; inc a; dec c; jnz c -2; dec d; jnz d -5
        if let [Cpy(s, Reg(c)), Inc(Reg(a)), Dec(Reg(c2)), Jnz(Reg(c3), Val(-2)), Dec(Reg(d)), Jnz(Reg(d2), Val(-5)), ..] =
            prog[p..]
        {
            let sv = val(regs, s);
            if c == c2
                && c == c3
                && d == d2
                && a != c
                && a != d
                && c != d
                && s != Reg(c)
                && s != Reg(d)
                && sv > 0
                && regs[d] > 0
            {
                regs[a] += sv * regs[d];
                regs[c] = 0;
                regs[d] = 0;
                pc += 6;
                continue;
            }
        }
        // Addition: inc a; dec c; jnz c -2 (either order of inc/dec)
        if let [x, y, Jnz(Reg(c), Val(-2)), ..] = prog[p..] {
            let pair = match (x, y) {
                (Inc(Reg(a)), Dec(Reg(c2))) | (Dec(Reg(c2)), Inc(Reg(a))) => Some((a, c2)),
                _ => None,
            };
            if let Some((a, c2)) = pair {
                if c == c2 && a != c && regs[c] > 0 {
                    regs[a] += regs[c];
                    regs[c] = 0;
                    pc += 3;
                    continue;
                }
            }
        }
        match prog[p] {
            Cpy(x, Reg(r)) => regs[r] = val(regs, x),
            Inc(Reg(r)) => regs[r] += 1,
            Dec(Reg(r)) => regs[r] -= 1,
            Jnz(x, y) => {
                if val(regs, x) != 0 {
                    pc += val(regs, y);
                    continue;
                }
            }
            Tgl(x) => {
                let t = pc + val(regs, x);
                if t >= 0 && (t as usize) < prog.len() {
                    let t = t as usize;
                    prog[t] = match prog[t] {
                        Inc(a) => Dec(a),
                        Dec(a) | Tgl(a) | Out(a) => Inc(a),
                        Jnz(a, b) => Cpy(a, b),
                        Cpy(a, b) => Jnz(a, b),
                    };
                }
            }
            Out(x) => {
                if !out(val(regs, x)) {
                    return;
                }
            }
            // Invalid instructions created by `tgl` are skipped.
            _ => {}
        }
        pc += 1;
    }
}

fn execute(input: &str, c: i64) -> i64 {
    let mut prog = read_input(input);
    let mut regs = [0, 0, c, 0];
    run(&mut prog, &mut regs, |_| true);
    regs[0]
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i64 {
    execute(input, 0)
}

pub fn part2(input: &str) -> i64 {
    execute(input, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let ex = "cpy 41 a\ninc a\ninc a\ndec a\njnz a 2\ndec a\n";
        assert_eq!(part1(ex), 42);
    }
}
