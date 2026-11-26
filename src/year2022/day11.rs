//! # Day 11: Monkey in the Middle
//!
//! Direct simulation. Part 2 keeps worry levels modulo the product of all divisors.

enum Op {
    Add(u64),
    Mul(u64),
    Square,
}

struct Monkey {
    items: Vec<u64>,
    op: Op,
    div: u64,
    yes: usize,
    no: usize,
}

fn read_input(input: &str) -> Vec<Monkey> {
    let input = input.replace('\r', "");
    input
        .split("\n\n")
        .filter(|b| !b.trim().is_empty())
        .map(|block| {
            let lines: Vec<&str> = block.trim().lines().map(str::trim).collect();
            let last_num = |s: &str| s.split_whitespace().last().unwrap().parse::<u64>().unwrap();
            let items = lines[1]
                .split_once(':')
                .unwrap()
                .1
                .split(',')
                .map(|n| n.trim().parse().unwrap())
                .collect();
            let words: Vec<&str> = lines[2].split_whitespace().collect();
            let op = match (words[words.len() - 2], words[words.len() - 1]) {
                ("*", "old") => Op::Square,
                ("*", n) => Op::Mul(n.parse().unwrap()),
                (_, n) => Op::Add(n.parse().unwrap()),
            };
            Monkey {
                items,
                op,
                div: last_num(lines[3]),
                yes: last_num(lines[4]) as usize,
                no: last_num(lines[5]) as usize,
            }
        })
        .collect()
}

fn solve(input: &str, rounds: usize, relief: bool) -> u64 {
    let mut monkeys = read_input(input);
    let modulus: u64 = monkeys.iter().map(|m| m.div).product();
    let mut counts = vec![0u64; monkeys.len()];
    for _ in 0..rounds {
        for i in 0..monkeys.len() {
            let items = std::mem::take(&mut monkeys[i].items);
            counts[i] += items.len() as u64;
            for item in items {
                let m = &monkeys[i];
                let mut w = match m.op {
                    Op::Add(n) => item + n,
                    Op::Mul(n) => item * n,
                    Op::Square => item * item,
                };
                if relief {
                    w /= 3;
                } else {
                    w %= modulus;
                }
                let target = if w % m.div == 0 { m.yes } else { m.no };
                monkeys[target].items.push(w);
            }
        }
    }
    counts.sort_unstable_by(|a, b| b.cmp(a));
    counts[0] * counts[1]
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    solve(input, 20, true)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    solve(input, 10_000, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Monkey 0:
  Starting items: 79, 98
  Operation: new = old * 19
  Test: divisible by 23
    If true: throw to monkey 2
    If false: throw to monkey 3

Monkey 1:
  Starting items: 54, 65, 75, 74
  Operation: new = old + 6
  Test: divisible by 19
    If true: throw to monkey 2
    If false: throw to monkey 0

Monkey 2:
  Starting items: 79, 60, 97
  Operation: new = old * old
  Test: divisible by 13
    If true: throw to monkey 1
    If false: throw to monkey 3

Monkey 3:
  Starting items: 74
  Operation: new = old + 3
  Test: divisible by 17
    If true: throw to monkey 0
    If false: throw to monkey 1
";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE).to_string(), "10605");
        assert_eq!(part2(EXAMPLE).to_string(), "2713310158");
    }
}
