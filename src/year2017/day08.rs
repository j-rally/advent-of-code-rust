//! # Day 8: I Heard You Like Registers
//!
//! Interpret each conditional increment in order, tracking both the final maximum register
//! value (part 1) and the highest value ever held (part 2).

use rustc_hash::FxHashMap;

/// `reg += delta if cond_reg <cmp> value`, with `dec` already folded into the sign of `delta`.
pub struct Instruction<'a> {
    reg: &'a str,
    delta: i64,
    cond_reg: &'a str,
    cmp: &'a str,
    value: i64,
}

pub fn parse(input: &str) -> Vec<Instruction<'_>> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let t: Vec<&str> = line.split_whitespace().collect();
            let amount: i64 = t[2].parse().unwrap();
            Instruction {
                reg: t[0],
                delta: if t[1] == "inc" { amount } else { -amount },
                cond_reg: t[4],
                cmp: t[5],
                value: t[6].parse().unwrap(),
            }
        })
        .collect()
}

/// Returns the final largest register and the largest value ever held.
fn run(program: &[Instruction<'_>]) -> (i64, i64) {
    let mut regs: FxHashMap<&str, i64> = FxHashMap::default();
    let mut highest = 0;
    for ins in program {
        let cval = *regs.get(ins.cond_reg).unwrap_or(&0);
        let ok = match ins.cmp {
            "<" => cval < ins.value,
            "<=" => cval <= ins.value,
            ">" => cval > ins.value,
            ">=" => cval >= ins.value,
            "==" => cval == ins.value,
            "!=" => cval != ins.value,
            other => panic!("unknown comparison {other}"),
        };
        if ok {
            let r = regs.entry(ins.reg).or_insert(0);
            *r += ins.delta;
            highest = highest.max(*r);
        }
    }
    (regs.values().copied().max().unwrap_or(0), highest)
}

pub fn part1(program: &[Instruction<'_>]) -> i64 {
    run(program).0
}

pub fn part2(program: &[Instruction<'_>]) -> i64 {
    run(program).1
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "b inc 5 if a > 1
a inc 1 if b < 5
c dec -10 if a >= 1
c inc -20 if c == 10
";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 1);
        assert_eq!(part2(&parse(EXAMPLE)), 10);
    }
}
