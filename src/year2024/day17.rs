//! # Day 17: Chronospatial Computer
//!
//! Part 1 interprets the program. Part 2 relies on the program consuming `A` three bits per
//! output: it builds `A` octal digit by octal digit, keeping candidates whose output matches the
//! tail of the program.
use std::collections::HashMap;

pub fn parse(input: &str) -> Program {
    let mut registers = HashMap::new();
    let mut instructions = Vec::new();

    for line in input.lines() {
        if line.starts_with("Register") {
            let (name, value) = line.split_once(':').unwrap();
            let register = name.chars().last().unwrap();
            registers.insert(register, value.trim().parse().unwrap());
        } else if let Some(program) = line.strip_prefix("Program:") {
            instructions = program
                .trim()
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect();
        }
    }

    Program {
        registers,
        pointer: 0,
        instructions,
        output: Vec::new(),
    }
}

pub fn part1(program: &Program) -> String {
    let mut program = program.clone();
    let result = program.run();
    result
        .iter()
        .map(|i| i.to_string())
        .collect::<Vec<String>>()
        .join(",")
}

pub fn part2(program: &Program) -> i128 {
    let mut program = program.clone();
    let prog = program
        .instructions
        .iter()
        .map(|&i| i as i64)
        .collect::<Vec<i64>>();

    let mut todo = vec![(1, 0)];
    let mut lowest = i128::MAX;
    while let Some((i, a)) = todo.pop() {
        for a in a..a + 8 {
            program.clear();
            program.registers.insert('A', a);
            let start = prog.len() as i128 - i;
            if !(0..=16).contains(&start) {
                continue;
            }

            if program.run() == prog[start as usize..] {
                todo.push((i + 1, a * 8));
                if i == prog.len() as i128 {
                    lowest = lowest.min(a);
                }
            }
        }
    }
    lowest
}

/// The machine state: registers by name, instruction pointer, program and output so far.
#[derive(Clone)]
pub struct Program {
    registers: HashMap<char, i128>,
    pointer: usize,
    instructions: Vec<usize>,
    output: Vec<i64>,
}

impl Program {
    fn clear(&mut self) {
        self.registers.insert('A', 0);
        self.registers.insert('B', 0);
        self.registers.insert('C', 0);
        self.pointer = 0;
        self.output.clear();
    }

    fn run(&mut self) -> Vec<i64> {
        while self.pointer < self.instructions.len() {
            self.process();
        }
        self.output.clone()
    }

    fn combo_operand(&self, id: usize) -> usize {
        match id {
            0..=3 => id,
            4 => self.registers[&'A'] as usize,
            5 => self.registers[&'B'] as usize,
            6 => self.registers[&'C'] as usize,
            _ => unreachable!("Invalid operand id: {}", id),
        }
    }

    fn process(&mut self) {
        let opcode = self.instructions[self.pointer];
        let operand = self.instructions[self.pointer + 1];
        let mut increment_pc = true;
        let divide = |s: &Self| s.registers[&'A'] / 2i128.pow(s.combo_operand(operand) as u32);
        match opcode {
            0 => {
                self.registers.insert('A', divide(self));
            }
            1 => {
                self.registers
                    .insert('B', self.registers[&'B'] ^ operand as i128);
            }
            2 => {
                self.registers
                    .insert('B', (self.combo_operand(operand) % 8) as i128);
            }
            3 => {
                if self.registers[&'A'] != 0 {
                    self.pointer = operand;
                    increment_pc = false;
                }
            }
            4 => {
                self.registers
                    .insert('B', self.registers[&'B'] ^ self.registers[&'C']);
            }
            5 => {
                self.output.push((self.combo_operand(operand) % 8) as i64);
            }
            6 => {
                self.registers.insert('B', divide(self));
            }
            7 => {
                self.registers.insert('C', divide(self));
            }
            _ => {
                unreachable!("Invalid opcode: {}", opcode);
            }
        }

        if increment_pc {
            self.pointer += 2;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let example = "\
Register A: 729
Register B: 0
Register C: 0

Program: 0,1,5,4,3,0";
        assert_eq!(part1(&parse(example)), "4,6,3,5,6,3,5,2,1,0");
    }

    #[test]
    fn part2_example() {
        let example = "\
Register A: 2024
Register B: 0
Register C: 0

Program: 0,3,5,4,3,0";
        assert_eq!(part2(&parse(example)), 117440);
    }
}
