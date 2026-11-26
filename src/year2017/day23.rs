//! # Day 23: Coprocessor Conflagration
//!
//! Part 1 interprets the program counting `mul`s. Part 2 is reverse-engineered: the program
//! counts composite numbers `b, b+step, ..., c`. We run the setup prefix to obtain `b` and
//! `c`, read the step from the final `sub b` and count composites directly.

#[derive(Clone, Copy)]
enum Val {
    Reg(usize),
    Imm(i64),
}

#[derive(Clone, Copy)]
enum Ins {
    Set(usize, Val),
    Sub(usize, Val),
    Mul(usize, Val),
    Jnz(Val, Val),
}

fn val(s: &str) -> Val {
    match s.parse() {
        Ok(n) => Val::Imm(n),
        Err(_) => Val::Reg((s.as_bytes()[0] - b'a') as usize),
    }
}

fn reg(s: &str) -> usize {
    (s.as_bytes()[0] - b'a') as usize
}

fn read_input(input: &str) -> Vec<Ins> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let t: Vec<&str> = l.split_whitespace().collect();
            match t[0] {
                "set" => Ins::Set(reg(t[1]), val(t[2])),
                "sub" => Ins::Sub(reg(t[1]), val(t[2])),
                "mul" => Ins::Mul(reg(t[1]), val(t[2])),
                "jnz" => Ins::Jnz(val(t[1]), val(t[2])),
                other => panic!("unknown instruction {other}"),
            }
        })
        .collect()
}

/// Runs until the program counter leaves `0..stop`. Returns (registers, mul count).
fn execute(prog: &[Ins], a: i64, stop: usize) -> ([i64; 8], usize) {
    let mut regs = [0i64; 8];
    regs[0] = a;
    let get = |regs: &[i64; 8], v: Val| match v {
        Val::Reg(r) => regs[r],
        Val::Imm(n) => n,
    };
    let mut pc: i64 = 0;
    let mut muls = 0;
    while pc >= 0 && (pc as usize) < stop {
        match prog[pc as usize] {
            Ins::Set(r, y) => regs[r] = get(&regs, y),
            Ins::Sub(r, y) => regs[r] -= get(&regs, y),
            Ins::Mul(r, y) => {
                regs[r] *= get(&regs, y);
                muls += 1;
            }
            Ins::Jnz(x, y) => {
                if get(&regs, x) != 0 {
                    pc += get(&regs, y);
                    continue;
                }
            }
        }
        pc += 1;
    }
    (regs, muls)
}

fn is_prime(n: i64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 1;
    }
    true
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let prog = read_input(input);
    execute(&prog, 0, prog.len()).1
}

pub fn part2(input: &str) -> usize {
    let prog = read_input(input);
    // The setup ends at the first "set f 1", which starts the outer loop.
    let setup = prog
        .iter()
        .position(|ins| matches!(ins, Ins::Set(5, Val::Imm(1))))
        .unwrap();
    let (regs, _) = execute(&prog, 1, setup);
    let (b, c) = (regs[1], regs[2]);
    let step = prog
        .iter()
        .rev()
        .find_map(|ins| match ins {
            Ins::Sub(1, Val::Imm(n)) => Some(-n),
            _ => None,
        })
        .unwrap();
    (b..=c)
        .step_by(step as usize)
        .filter(|&n| !is_prime(n))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primes() {
        let primes: Vec<i64> = (0..30).filter(|&n| is_prime(n)).collect();
        assert_eq!(primes, [2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
    }

    #[test]
    fn mul_counting() {
        // b = 3 iterations of a loop containing one mul each.
        let prog = "set b 3\nmul c 2\nsub b 1\njnz b -2\n";
        assert_eq!(part1(prog), 3);
    }
}
