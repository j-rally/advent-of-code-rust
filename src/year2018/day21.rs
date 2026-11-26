//! # Day 21: Chronal Conversion
//!
//! The program is a hash generator: each outer iteration produces a value that is compared
//! with register 0. We extract the seed and multiplier constants from the elfcode and run
//! the generator natively. Part 1 is the first value, part 2 the last before a repeat.
use super::day16::{parse_program, Program, NAMES};
use rustc_hash::FxHashSet;

fn op(name: &str) -> usize {
    NAMES.iter().position(|&n| n == name).unwrap()
}

/// Returns (seed, multiplier) of the hash loop.
fn constants(program: &Program) -> (usize, usize) {
    let bori = program
        .code
        .iter()
        .position(|i| i[0] == op("bori") && i[2] == 65536)
        .unwrap();
    let seed = program.code[bori + 1][1];
    let mult = program.code.iter().find(|i| i[0] == op("muli")).unwrap()[2];
    (seed, mult)
}

/// Iterator over the successive values compared against register 0.
fn values(seed: usize, mult: usize) -> impl Iterator<Item = usize> {
    let mut r = 0usize;
    std::iter::from_fn(move || {
        let mut bits = r | 65536;
        r = seed;
        loop {
            r = (((r + (bits & 255)) & 0xffffff) * mult) & 0xffffff;
            if bits < 256 {
                break;
            }
            bits /= 256;
        }
        Some(r)
    })
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> usize {
    let (seed, mult) = constants(&parse_program(input));
    values(seed, mult).next().unwrap()
}

pub fn part2(input: &str) -> usize {
    let (seed, mult) = constants(&parse_program(input));
    let mut seen = FxHashSet::default();
    let mut last = 0;
    for v in values(seed, mult) {
        if !seen.insert(v) {
            return last;
        }
        last = v;
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::year2018::day19::run;

    /// A real-format program (constants vary between inputs).
    const PROGRAM: &str = "\
#ip 2
seti 123 0 1
bani 1 456 1
eqri 1 72 1
addr 1 2 2
seti 0 0 2
seti 0 9 1
bori 1 65536 4
seti 16298264 8 1
bani 4 255 5
addr 1 5 1
bani 1 16777215 1
muli 1 65899 1
bani 1 16777215 1
gtir 256 4 5
addr 5 2 2
addi 2 1 2
seti 27 1 2
seti 0 3 5
addi 5 1 3
muli 3 256 3
gtrr 3 4 3
addr 3 2 2
addi 2 1 2
seti 25 4 2
addi 5 1 5
seti 17 1 2
setr 5 3 4
seti 7 7 2
eqrr 1 0 5
addr 5 2 2
seti 5 3 2
";

    #[test]
    fn generator_matches_elfcode() {
        // Interpret the elfcode and collect the first few values compared at `eqrr`.
        let program = parse_program(PROGRAM);
        let eqrr = program
            .code
            .iter()
            .position(|i| i[0] == op("eqrr"))
            .unwrap();
        let reg = program.code[eqrr][1];
        let mut seen = Vec::new();
        run(&program, [usize::MAX, 0, 0, 0, 0, 0], |ip, regs| {
            if ip == eqrr {
                seen.push(regs[reg]);
            }
            seen.len() == 5
        });
        let (seed, mult) = constants(&program);
        let expected: Vec<usize> = values(seed, mult).take(5).collect();
        assert_eq!(seen, expected);
    }
}
