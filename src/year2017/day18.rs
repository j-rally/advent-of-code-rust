//! # Day 18: Duet
//!
//! A small interpreter. Part 1 stops at the first non-zero `rcv`. Part 2 runs two programs
//! alternately with message queues until both are blocked (deadlock) or finished.

use std::collections::VecDeque;

#[derive(Clone, Copy)]
enum Val {
    Reg(usize),
    Imm(i64),
}

#[derive(Clone, Copy)]
enum Ins {
    Snd(Val),
    Set(usize, Val),
    Add(usize, Val),
    Mul(usize, Val),
    Mod(usize, Val),
    Rcv(usize),
    Jgz(Val, Val),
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
                "snd" => Ins::Snd(val(t[1])),
                "set" => Ins::Set(reg(t[1]), val(t[2])),
                "add" => Ins::Add(reg(t[1]), val(t[2])),
                "mul" => Ins::Mul(reg(t[1]), val(t[2])),
                "mod" => Ins::Mod(reg(t[1]), val(t[2])),
                "rcv" => Ins::Rcv(reg(t[1])),
                "jgz" => Ins::Jgz(val(t[1]), val(t[2])),
                other => panic!("unknown instruction {other}"),
            }
        })
        .collect()
}

struct Program {
    regs: [i64; 26],
    pc: i64,
    inbox: VecDeque<i64>,
    sent: usize,
}

impl Program {
    fn new(id: i64) -> Self {
        let mut regs = [0; 26];
        regs[(b'p' - b'a') as usize] = id;
        Program {
            regs,
            pc: 0,
            inbox: VecDeque::new(),
            sent: 0,
        }
    }

    fn get(&self, v: Val) -> i64 {
        match v {
            Val::Reg(r) => self.regs[r],
            Val::Imm(n) => n,
        }
    }

    /// Executes until blocked on an empty inbox or terminated.
    /// Returns true if at least one instruction was executed.
    fn run(&mut self, prog: &[Ins], outbox: &mut VecDeque<i64>) -> bool {
        let mut progressed = false;
        while self.pc >= 0 && (self.pc as usize) < prog.len() {
            match prog[self.pc as usize] {
                Ins::Snd(x) => {
                    outbox.push_back(self.get(x));
                    self.sent += 1;
                }
                Ins::Set(r, y) => self.regs[r] = self.get(y),
                Ins::Add(r, y) => self.regs[r] += self.get(y),
                Ins::Mul(r, y) => self.regs[r] *= self.get(y),
                Ins::Mod(r, y) => self.regs[r] = self.regs[r].rem_euclid(self.get(y)),
                Ins::Rcv(r) => match self.inbox.pop_front() {
                    Some(v) => self.regs[r] = v,
                    None => return progressed,
                },
                Ins::Jgz(x, y) => {
                    if self.get(x) > 0 {
                        self.pc += self.get(y);
                        progressed = true;
                        continue;
                    }
                }
            }
            self.pc += 1;
            progressed = true;
        }
        progressed
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i64 {
    let prog = read_input(input);
    let mut p = Program::new(0);
    let mut sound = 0;
    while p.pc >= 0 && (p.pc as usize) < prog.len() {
        match prog[p.pc as usize] {
            Ins::Snd(x) => sound = p.get(x),
            Ins::Rcv(r) if p.regs[r] != 0 => return sound,
            Ins::Rcv(_) => {}
            Ins::Set(r, y) => p.regs[r] = p.get(y),
            Ins::Add(r, y) => p.regs[r] += p.get(y),
            Ins::Mul(r, y) => p.regs[r] *= p.get(y),
            Ins::Mod(r, y) => p.regs[r] = p.regs[r].rem_euclid(p.get(y)),
            Ins::Jgz(x, y) => {
                if p.get(x) > 0 {
                    p.pc += p.get(y);
                    continue;
                }
            }
        }
        p.pc += 1;
    }
    sound
}

pub fn part2(input: &str) -> usize {
    let prog = read_input(input);
    let mut a = Program::new(0);
    let mut b = Program::new(1);
    loop {
        let ran_a = a.run(&prog, &mut b.inbox);
        let ran_b = b.run(&prog, &mut a.inbox);
        if !ran_a && !ran_b {
            return b.sent;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let p1 = "set a 1\nadd a 2\nmul a a\nmod a 5\nsnd a\nset a 0\nrcv a\njgz a -1\nset a 1\njgz a -2\n";
        assert_eq!(part1(p1), 4);
        let p2 = "snd 1\nsnd 2\nsnd p\nrcv a\nrcv b\nrcv c\nrcv d\n";
        assert_eq!(part2(p2), 3);
    }
}
