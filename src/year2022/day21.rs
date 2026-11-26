//! # Day 21: Monkey Math
//!
//! Recursive evaluation. For part 2, `humn` appears on exactly one side of each
//! operation along its path, so invert the operations top-down to solve for it.

use rustc_hash::FxHashMap;

enum Job<'a> {
    Num(i64),
    Op(&'a str, u8, &'a str),
}

fn read_input(input: &str) -> FxHashMap<&str, Job<'_>> {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| {
            let (name, job) = l.split_once(": ").unwrap();
            let parts: Vec<&str> = job.split(' ').collect();
            let job = if parts.len() == 3 {
                Job::Op(parts[0], parts[1].as_bytes()[0], parts[2])
            } else {
                Job::Num(parts[0].parse().unwrap())
            };
            (name, job)
        })
        .collect()
}

fn eval(m: &FxHashMap<&str, Job>, name: &str) -> i64 {
    match m[name] {
        Job::Num(n) => n,
        Job::Op(a, op, b) => {
            let (a, b) = (eval(m, a), eval(m, b));
            match op {
                b'+' => a + b,
                b'-' => a - b,
                b'*' => a * b,
                _ => a / b,
            }
        }
    }
}

fn has_humn(m: &FxHashMap<&str, Job>, name: &str) -> bool {
    name == "humn"
        || match m[name] {
            Job::Num(_) => false,
            Job::Op(a, _, b) => has_humn(m, a) || has_humn(m, b),
        }
}

/// Returns the value `humn` must have so that `name` evaluates to `target`.
fn solve(m: &FxHashMap<&str, Job>, name: &str, target: i64) -> i64 {
    if name == "humn" {
        return target;
    }
    let Job::Op(a, op, b) = m[name] else {
        unreachable!()
    };
    if has_humn(m, a) {
        let vb = eval(m, b);
        let ta = match op {
            b'+' => target - vb,
            b'-' => target + vb,
            b'*' => target / vb,
            _ => target * vb,
        };
        solve(m, a, ta)
    } else {
        let va = eval(m, a);
        let tb = match op {
            b'+' => target - va,
            b'-' => va - target,
            b'*' => target / va,
            _ => va / target,
        };
        solve(m, b, tb)
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    eval(&read_input(input), "root")
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let m = read_input(input);
    let Job::Op(a, _, b) = m["root"] else {
        unreachable!()
    };
    if has_humn(&m, a) {
        solve(&m, a, eval(&m, b))
    } else {
        solve(&m, b, eval(&m, a))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "root: pppw + sjmn
dbpl: 5
cczh: sllz + lgvd
zczc: 2
ptdq: humn - dvpt
dvpt: 3
lfqf: 4
humn: 5
ljgn: 2
sjmn: drzm * dbpl
sllz: 4
pppw: cczh / lfqf
lgvd: ljgn * ptdq
drzm: hmdt - zczc
hmdt: 32
";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE).to_string(), "152");
        assert_eq!(part2(EXAMPLE).to_string(), "301");
    }
}
