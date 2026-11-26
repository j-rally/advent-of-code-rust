//! # Day 16: Chronal Classification
//!
//! Each sample yields a bitmask of opcodes consistent with it. Part 2 intersects the masks
//! per opcode number and resolves the mapping by repeatedly fixing singletons.
//! Also hosts the shared elfcode instruction set used by days 19 and 21.
use crate::util::parse::*;

pub(crate) const NAMES: [&str; 16] = [
    "addr", "addi", "mulr", "muli", "banr", "bani", "borr", "bori", "setr", "seti", "gtir", "gtri",
    "gtrr", "eqir", "eqri", "eqrr",
];

/// Executes opcode `op` (index into [`NAMES`]) on the registers.
#[inline]
pub(crate) fn execute(op: usize, a: usize, b: usize, c: usize, r: &mut [usize]) {
    r[c] = match op {
        0 => r[a] + r[b],
        1 => r[a] + b,
        2 => r[a] * r[b],
        3 => r[a] * b,
        4 => r[a] & r[b],
        5 => r[a] & b,
        6 => r[a] | r[b],
        7 => r[a] | b,
        8 => r[a],
        9 => a,
        10 => (a > r[b]) as usize,
        11 => (r[a] > b) as usize,
        12 => (r[a] > r[b]) as usize,
        13 => (a == r[b]) as usize,
        14 => (r[a] == b) as usize,
        15 => (r[a] == r[b]) as usize,
        _ => unreachable!(),
    };
}

/// An elfcode program: instruction pointer register and `[op, a, b, c]` instructions.
pub struct Program {
    pub(crate) ip: usize,
    pub(crate) code: Vec<[usize; 4]>,
}

pub(crate) fn parse_program(input: &str) -> Program {
    let mut ip = 0;
    let mut code = Vec::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(rest) = line.strip_prefix("#ip") {
            ip = rest.unsigned();
        } else {
            let op = NAMES.iter().position(|&n| n == &line[..4]).unwrap();
            let v: Vec<usize> = (&line[4..]).iter_unsigned().collect();
            code.push([op, v[0], v[1], v[2]]);
        }
    }
    Program { ip, code }
}

type Sample = ([usize; 4], [usize; 4], [usize; 4]);

/// The samples from the first section and the test program from the second.
pub struct Manual {
    samples: Vec<Sample>,
    program: Vec<[usize; 4]>,
}

pub fn parse(input: &str) -> Manual {
    let mut samples = Vec::new();
    let mut program = Vec::new();
    let lines: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let quad = |s: &str| {
        let v: Vec<usize> = s.iter_unsigned().collect();
        [v[0], v[1], v[2], v[3]]
    };
    let mut i = 0;
    while i < lines.len() {
        if lines[i].starts_with("Before") {
            samples.push((quad(lines[i]), quad(lines[i + 1]), quad(lines[i + 2])));
            i += 3;
        } else {
            program.push(quad(lines[i]));
            i += 1;
        }
    }
    Manual { samples, program }
}

fn candidates((before, [_, a, b, c], after): &Sample) -> u16 {
    (0..16)
        .filter(|&op| {
            if *c >= 4 {
                return false;
            }
            let reads_a = !matches!(op, 9 | 10 | 13);
            let reads_b = matches!(op, 0 | 2 | 4 | 6 | 10 | 12 | 13 | 15);
            if (reads_a && *a >= 4) || (reads_b && *b >= 4) {
                return false;
            }
            let mut r = *before;
            execute(op, *a, *b, *c, &mut r);
            r == *after
        })
        .fold(0, |mask, op| mask | (1 << op))
}

pub fn part1(manual: &Manual) -> usize {
    manual
        .samples
        .iter()
        .filter(|s| candidates(s).count_ones() >= 3)
        .count()
}

pub fn part2(manual: &Manual) -> usize {
    let mut possible = [0xffffu16; 16];
    for s in &manual.samples {
        possible[s.1[0]] &= candidates(s);
    }
    let mut mapping = [usize::MAX; 16];
    while let Some(num) =
        (0..16).find(|&n| mapping[n] == usize::MAX && possible[n].count_ones() == 1)
    {
        let op = possible[num].trailing_zeros() as usize;
        mapping[num] = op;
        for p in &mut possible {
            *p &= !(1 << op);
        }
    }
    let mut r = [0; 4];
    for &[num, a, b, c] in &manual.program {
        execute(mapping[num], a, b, c, &mut r);
    }
    r[0]
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Before: [3, 2, 1, 1]\n9 2 1 2\nAfter:  [3, 2, 2, 1]\n";

    #[test]
    fn examples() {
        let manual = parse(EXAMPLE);
        assert_eq!(part1(&manual), 1);
        let mask = candidates(&manual.samples[0]);
        assert_eq!(mask.count_ones(), 3);
        assert_eq!(mask, (1 << 1) | (1 << 2) | (1 << 9)); // addi, mulr, seti
    }
}
