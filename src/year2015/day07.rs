//! # Day 7: Some Assembly Required
//!
//! Store each wire's expression and evaluate lazily with memoisation.
//! Part 2 overrides wire `b` with part 1's signal on `a` and re-evaluates.

use rustc_hash::FxHashMap;

struct Circuit<'a> {
    wires: FxHashMap<&'a str, Vec<&'a str>>,
    cache: FxHashMap<&'a str, u16>,
}

impl<'a> Circuit<'a> {
    fn new(input: &'a str) -> Self {
        let mut wires = FxHashMap::default();
        for line in input.lines() {
            if let Some((expr, target)) = line.split_once(" -> ") {
                wires.insert(target.trim(), expr.split_whitespace().collect());
            }
        }
        Circuit {
            wires,
            cache: FxHashMap::default(),
        }
    }

    fn value(&mut self, operand: &'a str) -> u16 {
        operand.parse().unwrap_or_else(|_| self.signal(operand))
    }

    fn signal(&mut self, wire: &'a str) -> u16 {
        if let Some(&v) = self.cache.get(wire) {
            return v;
        }
        let expr = self.wires[wire].clone();
        let v = match expr.as_slice() {
            [a] => self.value(a),
            ["NOT", a] => !self.value(a),
            [a, "AND", b] => self.value(a) & self.value(b),
            [a, "OR", b] => self.value(a) | self.value(b),
            [a, "LSHIFT", b] => self.value(a) << self.value(b),
            [a, "RSHIFT", b] => self.value(a) >> self.value(b),
            _ => panic!("bad expression {expr:?}"),
        };
        self.cache.insert(wire, v);
        v
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u16 {
    Circuit::new(input).signal("a")
}

pub fn part2(input: &str) -> u16 {
    let a = part1(input);
    let mut circuit = Circuit::new(input);
    circuit.cache.insert("b", a);
    circuit.signal("a")
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "123 -> x\n456 -> y\nx AND y -> d\nx OR y -> e\nx LSHIFT 2 -> f\ny RSHIFT 2 -> g\nNOT x -> h\nNOT y -> i\n";

    #[test]
    fn example() {
        let mut c = Circuit::new(EXAMPLE);
        let expected = [
            ("d", 72),
            ("e", 507),
            ("f", 492),
            ("g", 114),
            ("h", 65412),
            ("i", 65079),
            ("x", 123),
            ("y", 456),
        ];
        for (wire, v) in expected {
            assert_eq!(c.signal(wire), v);
        }
    }
}
