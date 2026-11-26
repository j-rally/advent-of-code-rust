//! # Day 18: Operation Order
//!
//! A small recursive-descent evaluator. Part 1 treats `+` and `*` with equal precedence;
//! part 2 gives `+` higher precedence by parsing products of sums.
struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    add_first: bool,
}

impl Parser<'_> {
    fn peek(&mut self) -> Option<u8> {
        while self.bytes.get(self.pos) == Some(&b' ') {
            self.pos += 1;
        }
        self.bytes.get(self.pos).copied()
    }

    fn atom(&mut self) -> u64 {
        if self.peek() == Some(b'(') {
            self.pos += 1;
            let v = self.expr();
            self.peek();
            self.pos += 1; // ')'
            v
        } else {
            let mut v = 0;
            while let Some(&c) = self.bytes.get(self.pos).filter(|c| c.is_ascii_digit()) {
                v = v * 10 + u64::from(c - b'0');
                self.pos += 1;
            }
            v
        }
    }

    fn sum(&mut self) -> u64 {
        let mut v = self.atom();
        while self.peek() == Some(b'+') {
            self.pos += 1;
            v += self.atom();
        }
        v
    }

    fn expr(&mut self) -> u64 {
        if self.add_first {
            let mut v = self.sum();
            while self.peek() == Some(b'*') {
                self.pos += 1;
                v *= self.sum();
            }
            v
        } else {
            let mut v = self.atom();
            loop {
                match self.peek() {
                    Some(b'+') => {
                        self.pos += 1;
                        v += self.atom();
                    }
                    Some(b'*') => {
                        self.pos += 1;
                        v *= self.atom();
                    }
                    _ => return v,
                }
            }
        }
    }
}

fn eval(line: &str, add_first: bool) -> u64 {
    Parser {
        bytes: line.as_bytes(),
        pos: 0,
        add_first,
    }
    .expr()
}

fn total(input: &str, add_first: bool) -> u64 {
    input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(|l| eval(l, add_first))
        .sum()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    total(input, false)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    total(input, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let cases = [
            ("1 + 2 * 3 + 4 * 5 + 6", 71, 231),
            ("1 + (2 * 3) + (4 * (5 + 6))", 51, 51),
            ("2 * 3 + (4 * 5)", 26, 46),
            ("5 + (8 * 3 + 9 + 3 * 4 * 3)", 437, 1445),
            ("5 * 9 * (7 * 3 * 3 + 9 * 3 + (8 + 6 * 4))", 12240, 669060),
            (
                "((2 + 4 * 9) * (6 + 9 * 8 + 6) + 6) + 2 + 4 * 2",
                13632,
                23340,
            ),
        ];
        for (expr, p1, p2) in cases {
            assert_eq!(eval(expr, false), p1, "{expr}");
            assert_eq!(eval(expr, true), p2, "{expr}");
        }
    }
}
