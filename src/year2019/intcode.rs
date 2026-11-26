//! # IntCode virtual machine
//!
//! Shared by days 02, 05, 07, 09, 11, 13, 15, 17, 19, 21, 23 and 25. Supports position,
//! immediate and relative addressing, a queued input, growable memory, and pauses whenever
//! it produces an output or needs an input that is not available yet.
use std::collections::VecDeque;

/// Why the VM stopped running.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Input,
    Output(i64),
    Halted,
}

#[derive(Clone)]
pub struct IntCode {
    pub memory: Vec<i64>,
    ip: usize,
    base: i64,
    input: VecDeque<i64>,
}

/// Parse comma separated IntCode source.
pub fn parse(input: &str) -> Vec<i64> {
    input
        .trim()
        .split(',')
        .map(|x| x.trim().parse().unwrap())
        .collect()
}

impl IntCode {
    /// Build a VM from comma separated source text.
    pub fn new(input: &str) -> Self {
        Self::from_code(&parse(input))
    }

    pub fn from_code(code: &[i64]) -> Self {
        IntCode {
            memory: code.to_vec(),
            ip: 0,
            base: 0,
            input: VecDeque::new(),
        }
    }

    pub fn input(&mut self, value: i64) {
        self.input.push_back(value);
    }

    pub fn input_ascii(&mut self, text: &str) {
        self.input.extend(text.bytes().map(|b| b as i64));
    }

    pub fn has_input(&self) -> bool {
        !self.input.is_empty()
    }

    /// Run until an output is produced, more input is required, or the program halts.
    pub fn run(&mut self) -> State {
        loop {
            let op = self.memory[self.ip];
            match op % 100 {
                1 => {
                    let v = self.arg(op, 1) + self.arg(op, 2);
                    self.store(op, 3, v);
                    self.ip += 4;
                }
                2 => {
                    let v = self.arg(op, 1) * self.arg(op, 2);
                    self.store(op, 3, v);
                    self.ip += 4;
                }
                3 => {
                    let Some(v) = self.input.pop_front() else {
                        return State::Input;
                    };
                    self.store(op, 1, v);
                    self.ip += 2;
                }
                4 => {
                    let v = self.arg(op, 1);
                    self.ip += 2;
                    return State::Output(v);
                }
                5 => {
                    if self.arg(op, 1) != 0 {
                        self.ip = self.arg(op, 2) as usize;
                    } else {
                        self.ip += 3;
                    }
                }
                6 => {
                    if self.arg(op, 1) == 0 {
                        self.ip = self.arg(op, 2) as usize;
                    } else {
                        self.ip += 3;
                    }
                }
                7 => {
                    let v = (self.arg(op, 1) < self.arg(op, 2)) as i64;
                    self.store(op, 3, v);
                    self.ip += 4;
                }
                8 => {
                    let v = (self.arg(op, 1) == self.arg(op, 2)) as i64;
                    self.store(op, 3, v);
                    self.ip += 4;
                }
                9 => {
                    self.base += self.arg(op, 1);
                    self.ip += 2;
                }
                99 => return State::Halted,
                other => panic!("Invalid opcode {other} at {}", self.ip),
            }
        }
    }

    /// Run to completion, collecting every output. Panics if input runs out.
    pub fn run_all(&mut self) -> Vec<i64> {
        let mut out = Vec::new();
        loop {
            match self.run() {
                State::Output(v) => out.push(v),
                State::Halted => return out,
                State::Input => panic!("IntCode program needs more input"),
            }
        }
    }

    /// Run until input is needed or the program halts, collecting outputs.
    /// The flag is `true` when the program halted.
    pub fn run_until_input(&mut self) -> (Vec<i64>, bool) {
        let mut out = Vec::new();
        loop {
            match self.run() {
                State::Output(v) => out.push(v),
                State::Halted => return (out, true),
                State::Input => return (out, false),
            }
        }
    }

    pub fn read(&self, addr: usize) -> i64 {
        self.memory.get(addr).copied().unwrap_or(0)
    }

    pub fn write(&mut self, addr: usize, value: i64) {
        if addr >= self.memory.len() {
            self.memory.resize(addr + 1, 0);
        }
        self.memory[addr] = value;
    }

    fn address(&self, op: i64, i: usize) -> usize {
        let mode = op / [0, 100, 1000, 10000][i] % 10;
        let raw = self.read(self.ip + i);
        match mode {
            0 => raw as usize,
            1 => self.ip + i,
            2 => (self.base + raw) as usize,
            _ => panic!("Invalid mode {mode}"),
        }
    }

    fn arg(&self, op: i64, i: usize) -> i64 {
        self.read(self.address(op, i))
    }

    fn store(&mut self, op: i64, i: usize, value: i64) {
        let addr = self.address(op, i);
        self.write(addr, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quine() {
        let src = "109,1,204,-1,1001,100,1,100,1008,100,16,101,1006,101,0,99";
        assert_eq!(IntCode::new(src).run_all(), parse(src));
    }

    #[test]
    fn large_numbers() {
        let mut vm = IntCode::new("1102,34915192,34915192,7,4,7,99,0");
        assert_eq!(vm.run_all()[0].to_string().len(), 16);
        assert_eq!(
            IntCode::new("104,1125899906842624,99").run_all(),
            vec![1125899906842624]
        );
    }
}
