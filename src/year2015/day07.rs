//! # Day 7: Some Assembly Required
//!
//! Store each wire's expression and evaluate lazily with memoisation.
//! Part 2 overrides wire `b` with part 1's signal on `a` and re-evaluates.

use rustc_hash::FxHashMap;

/// Each wire's driving expression, split into tokens.
type Wires<'a> = FxHashMap<&'a str, Vec<&'a str>>;

pub fn parse(input: &str) -> Wires<'_> {
    input
        .lines()
        .filter_map(|line| line.split_once(" -> "))
        .map(|(expr, target)| (target.trim(), expr.split_whitespace().collect()))
        .collect()
}

pub fn part1(wires: &Wires<'_>) -> u16 {
    Circuit::new(wires).signal("a")
}

pub fn part2(wires: &Wires<'_>) -> u16 {
    let a = part1(wires);
    let mut circuit = Circuit::new(wires);
    circuit.cache.insert("b", a);
    circuit.signal("a")
}

struct Circuit<'a, 'w> {
    wires: &'w Wires<'a>,
    cache: FxHashMap<&'a str, u16>,
}

impl<'a, 'w> Circuit<'a, 'w> {
    fn new(wires: &'w Wires<'a>) -> Self {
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
        let expr: &'w [&'a str] = &self.wires[wire];
        let v = match *expr {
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

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "123 -> x\n456 -> y\nx AND y -> d\nx OR y -> e\nx LSHIFT 2 -> f\ny RSHIFT 2 -> g\nNOT x -> h\nNOT y -> i\n";

    #[test]
    fn example() {
        let wires = parse(EXAMPLE);
        let mut c = Circuit::new(&wires);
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
