//! # Day 8: Handheld Halting
//!
//! Run the program until an instruction repeats. Part 2 tries flipping each `jmp`/`nop`
//! in turn until the program runs off the end.
#[derive(Clone, Copy)]
enum Op {
    Acc(i32),
    Jmp(i32),
    Nop(i32),
}

fn read_input(input: &str) -> Vec<Op> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            let (op, n) = l.split_once(' ').unwrap();
            let n = n.parse().unwrap();
            match op {
                "acc" => Op::Acc(n),
                "jmp" => Op::Jmp(n),
                _ => Op::Nop(n),
            }
        })
        .collect()
}

/// Returns `(terminated, accumulator)`.
fn run(prog: &[Op]) -> (bool, i32) {
    let mut seen = vec![false; prog.len()];
    let (mut pc, mut acc) = (0i32, 0);
    loop {
        let Some(&op) = prog.get(pc as usize) else {
            return (true, acc);
        };
        if pc < 0 || seen[pc as usize] {
            return (false, acc);
        }
        seen[pc as usize] = true;
        match op {
            Op::Acc(n) => {
                acc += n;
                pc += 1;
            }
            Op::Jmp(n) => pc += n,
            Op::Nop(_) => pc += 1,
        }
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    run(&read_input(input)).1
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let mut prog = read_input(input);
    for i in 0..prog.len() {
        let original = prog[i];
        prog[i] = match original {
            Op::Jmp(n) => Op::Nop(n),
            Op::Nop(n) => Op::Jmp(n),
            Op::Acc(_) => continue,
        };
        let (done, acc) = run(&prog);
        if done {
            return acc;
        }
        prog[i] = original;
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str =
        "nop +0\nacc +1\njmp +4\nacc +3\njmp -3\nacc -99\nacc +1\njmp -4\nacc +6\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "5");
        assert_eq!(part2(EXAMPLE).to_string(), "8");
    }
}
