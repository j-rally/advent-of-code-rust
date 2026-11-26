//! # Day 24: Arithmetic Logic Unit
//!
//! The program is 14 near-identical blocks acting on `z` as a base-26 stack: `div z 1` blocks
//! push `w + B`, `div z 26` blocks pop and must satisfy `w_i = w_j + B_j + A_i`. Each matched
//! pair of digits is then chosen independently to maximise or minimise the model number.

/// `(j, i, diff)` for each matched push/pop pair of digits: `w_i = w_j + diff`.
pub fn parse(input: &str) -> Vec<(usize, usize, i64)> {
    let lines: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let arg = |l: &str| -> i64 { l.rsplit(' ').next().unwrap().parse().unwrap() };
    let mut stack = Vec::new();
    let mut pairs = Vec::new();
    for (i, block) in lines.chunks(18).enumerate() {
        let pops = arg(block[4]) == 26;
        let a = arg(block[5]);
        let b = arg(block[15]);
        if pops {
            let (j, bj) = stack.pop().unwrap();
            pairs.push((j, i, bj + a));
        } else {
            stack.push((i, b));
        }
    }
    pairs
}

fn model(constraints: &[(usize, usize, i64)], largest: bool) -> String {
    let mut digits = [0i64; 14];
    for &(j, i, diff) in constraints {
        let wj = if largest {
            9.min(9 - diff)
        } else {
            1.max(1 - diff)
        };
        digits[j] = wj;
        digits[i] = wj + diff;
    }
    digits.iter().map(|d| d.to_string()).collect()
}

pub fn part1(input: &[(usize, usize, i64)]) -> impl std::fmt::Display + use<> {
    model(input, true)
}

pub fn part2(input: &[(usize, usize, i64)]) -> impl std::fmt::Display + use<> {
    model(input, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run the ALU program on a model number, returning the final `z`.
    fn run(program: &str, digits: &str) -> i64 {
        let mut regs = [0i64; 4];
        let mut input = digits.bytes().map(|b| (b - b'0') as i64);
        let reg = |s: &str| (s.as_bytes()[0] - b'w') as usize;
        for line in program.lines().filter(|l| !l.trim().is_empty()) {
            let t: Vec<&str> = line.split_whitespace().collect();
            let a = reg(t[1]);
            if t[0] == "inp" {
                regs[a] = input.next().unwrap();
                continue;
            }
            let b = t[2].parse().unwrap_or_else(|_| regs[reg(t[2])]);
            regs[a] = match t[0] {
                "add" => regs[a] + b,
                "mul" => regs[a] * b,
                "div" => regs[a] / b,
                "mod" => regs[a] % b,
                "eql" => (regs[a] == b) as i64,
                _ => unreachable!(),
            };
        }
        regs[3]
    }

    /// Build a synthetic program of the standard shape from (div, A, B) triples.
    fn synthetic() -> String {
        let params = [
            (1, 11, 6),
            (1, 13, 14),
            (1, 15, 14),
            (26, -8, 10),
            (1, 13, 9),
            (1, 15, 12),
            (26, -11, 8),
            (26, -4, 13),
            (26, -15, 12),
            (1, 14, 6),
            (1, 14, 9),
            (26, -1, 15),
            (26, -8, 4),
            (26, -14, 10),
        ];
        params
            .iter()
            .map(|(d, a, b)| {
                format!(
                    "inp w\nmul x 0\nadd x z\nmod x 26\ndiv z {d}\nadd x {a}\neql x w\neql x 0\n\
                     mul y 0\nadd y 25\nmul y x\nadd y 1\nmul z y\nmul y 0\nadd y w\nadd y {b}\n\
                     mul y x\nadd z y\n"
                )
            })
            .collect()
    }

    #[test]
    fn synthetic_program() {
        let program = synthetic();
        let hi = part1(&parse(&program)).to_string();
        let lo = part2(&parse(&program)).to_string();
        assert_eq!(run(&program, &hi), 0);
        assert_eq!(run(&program, &lo), 0);
        assert!(lo <= hi);
        assert!(!hi.contains('0') && !lo.contains('0'));
    }
}
