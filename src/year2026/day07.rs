//! # Day 7: Lava Flows
//!
//! Works locations out forward, as soon as their inputs are known. Each rule counts how many of
//! its inputs are still unknown; locating a name lowers the count of every rule that uses it, and
//! a rule whose count reaches zero is ready to work out.
//!
//! The input defines many names more than once (where two of a name's rules can both be worked
//! out, they agree) and refers to many names it never defines. Working forward handles both: the
//! first rule to finish locates its name, and rules that can never finish just never run.
//!
//! Part 2's `X` is one of those never-defined names, and working forward (or even backward, one
//! rule at a time) never reaches it. Instead every rule is treated as an equation and they're all
//! solved together, which lets unknowns cancel: `HFMTW` is both `between RDJ and CM` and
//! `between X and CM`, so `X` is wherever `RDJ` is, even though `CM` is never located.

use crate::util::integer::gcd;
use crate::util::point::Point;
use rustc_hash::FxHashMap;
use std::collections::VecDeque;
use std::ops::{Add, Div, Mul, Sub};

/// One line: `name` is located `how`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rule<'a> {
    pub name: &'a str,
    pub how: How<'a>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How<'a> {
    /// `X is at 123,456`
    At(Point),
    /// `Y is -2,+8 from X`
    Offset(Point, &'a str),
    /// `Z is between X and Y`
    Between(&'a str, &'a str),
}

impl<'a> Rule<'a> {
    fn parse(line: &'a str) -> Self {
        let (name, rest) = line.split_once(" is ").unwrap();
        let how = if let Some(at) = rest.strip_prefix("at ") {
            How::At(point(at))
        } else if let Some(pair) = rest.strip_prefix("between ") {
            let (a, b) = pair.split_once(" and ").unwrap();
            How::Between(a, b)
        } else {
            let (offset, from) = rest.split_once(" from ").unwrap();
            How::Offset(point(offset), from)
        };
        Rule { name, how }
    }

    /// The names this rule needs located first, each once.
    fn inputs(&self) -> Vec<&'a str> {
        match self.how {
            How::At(_) => vec![],
            How::Offset(_, from) => vec![from],
            How::Between(a, b) if a == b => vec![a],
            How::Between(a, b) => vec![a, b],
        }
    }
}

/// `x,y`, where either number may have a `+` or `-` sign.
fn point(s: &str) -> Point {
    let (x, y) = s.split_once(',').unwrap();
    Point::new(x.parse().unwrap(), y.parse().unwrap())
}

pub fn parse(input: &str) -> Vec<Rule<'_>> {
    input
        .lines()
        .filter(|l| !l.is_empty())
        .map(Rule::parse)
        .collect()
}

/// The SHOVEL's coordinates, as `x,y`.
pub fn part1(rules: &[Rule]) -> String {
    let p = locate(rules, Some("SHOVEL"))["SHOVEL"];
    format!("{},{}", p.x, p.y)
}

/// The X's coordinates, as `x,y`.
pub fn part2(rules: &[Rule]) -> String {
    let p = solve(rules)["X"];
    format!("{},{}", p.x, p.y)
}

/// An exact fraction, kept in lowest terms with a positive denominator. Midpoints halve, and
/// eliminating unknowns can divide by other small numbers, so plain integers aren't enough and
/// floats could round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Ratio {
    num: i128,
    den: i128,
}

impl Ratio {
    const ZERO: Ratio = Ratio { num: 0, den: 1 };

    fn new(num: i128, den: i128) -> Self {
        let g = gcd(num.abs(), den.abs()).max(1) * den.signum();
        Ratio {
            num: num / g,
            den: den / g,
        }
    }

    fn int(n: i64) -> Self {
        Ratio::new(n.into(), 1)
    }
}

/// Zero as `0/1`. A derived `Default` would give `0/0`.
impl Default for Ratio {
    fn default() -> Self {
        Ratio::ZERO
    }
}

impl Add for Ratio {
    type Output = Ratio;
    fn add(self, o: Ratio) -> Ratio {
        Ratio::new(self.num * o.den + o.num * self.den, self.den * o.den)
    }
}

impl Sub for Ratio {
    type Output = Ratio;
    fn sub(self, o: Ratio) -> Ratio {
        Ratio::new(self.num * o.den - o.num * self.den, self.den * o.den)
    }
}

impl Mul for Ratio {
    type Output = Ratio;
    fn mul(self, o: Ratio) -> Ratio {
        Ratio::new(self.num * o.num, self.den * o.den)
    }
}

impl Div for Ratio {
    type Output = Ratio;
    fn div(self, o: Ratio) -> Ratio {
        Ratio::new(self.num * o.den, self.den * o.num)
    }
}

/// `sum(coefficient * name) = rhs`, applied to `x` and `y` alike. Names are numbered.
#[derive(Debug, Clone, Default)]
struct Equation {
    terms: FxHashMap<usize, Ratio>,
    rhs: [Ratio; 2],
}

impl Equation {
    /// Adds `factor * other` to this equation, dropping terms that cancel to zero.
    fn add_scaled(&mut self, other: &Equation, factor: Ratio) {
        for (&name, &c) in &other.terms {
            let sum = *self.terms.get(&name).unwrap_or(&Ratio::ZERO) + factor * c;
            if sum == Ratio::ZERO {
                self.terms.remove(&name);
            } else {
                self.terms.insert(name, sum);
            }
        }
        for axis in 0..2 {
            self.rhs[axis] = self.rhs[axis] + factor * other.rhs[axis];
        }
    }
}

/// Every name whose location the rules pin down, found by solving them all as one system of
/// equations (Gauss–Jordan elimination, done one equation at a time):
///
/// - `X is at 123,456` is `X = (123, 456)`
/// - `Y is -2,+8 from X` is `Y - X = (-2, 8)`
/// - `Z is between X and Y` is `2Z - X - Y = 0`
///
/// Each solved name keeps an equation `name + (other unsolved names) = rhs`, and every new
/// equation has the solved names substituted out, then solves for one of its remaining names.
/// That name is then substituted out of all the earlier solved equations too. At the end, a name
/// is located if its equation has no other names left in it.
fn solve<'a>(rules: &[Rule<'a>]) -> FxHashMap<&'a str, Point> {
    let mut ids: FxHashMap<&str, usize> = FxHashMap::default();
    let mut names = Vec::new();
    let mut id = |name: &'a str| {
        *ids.entry(name).or_insert_with(|| {
            names.push(name);
            names.len() - 1
        })
    };

    // The solved equation for each name, if any, with that name's coefficient as 1.
    let mut solved: FxHashMap<usize, Equation> = FxHashMap::default();

    for rule in rules {
        let mut eq = Equation::default();
        let mut add = |name: &'a str, c: i64, eq: &mut Equation| {
            let entry = eq.terms.entry(id(name)).or_insert(Ratio::ZERO);
            *entry = *entry + Ratio::int(c);
        };
        match rule.how {
            How::At(p) => {
                add(rule.name, 1, &mut eq);
                eq.rhs = [Ratio::int(p.x), Ratio::int(p.y)];
            }
            How::Offset(d, from) => {
                add(rule.name, 1, &mut eq);
                add(from, -1, &mut eq);
                eq.rhs = [Ratio::int(d.x), Ratio::int(d.y)];
            }
            How::Between(a, b) => {
                add(rule.name, 2, &mut eq);
                add(a, -1, &mut eq);
                add(b, -1, &mut eq);
            }
        }
        eq.terms.retain(|_, c| *c != Ratio::ZERO);

        // Substitute out every name that's already solved.
        let known: Vec<usize> = eq
            .terms
            .keys()
            .copied()
            .filter(|n| solved.contains_key(n))
            .collect();
        for name in known {
            let c = eq.terms[&name];
            eq.add_scaled(&solved[&name], Ratio::ZERO - c);
        }

        // Nothing new left: it agrees with what's known already (the input never contradicts
        // itself).
        let Some((&pivot, &c)) = eq.terms.iter().min_by_key(|&(&n, _)| n) else {
            continue;
        };
        // Scale so the pivot's coefficient is 1.
        let mut scaled = Equation::default();
        scaled.add_scaled(&eq, Ratio::new(1, 1) / c);

        // Substitute the new pivot out of every earlier solved equation.
        for other in solved.values_mut() {
            if let Some(&c) = other.terms.get(&pivot) {
                other.add_scaled(&scaled, Ratio::ZERO - c);
            }
        }
        solved.insert(pivot, scaled);
    }

    // A few of the extra names solve to half coordinates. None the puzzle asks about do, so
    // those are left out rather than rounded.
    solved
        .into_iter()
        .filter(|(_, eq)| eq.terms.len() == 1)
        .filter(|(_, eq)| eq.rhs.iter().all(|r| r.den == 1))
        .map(|(name, eq)| {
            let [x, y] = eq.rhs;
            (names[name], Point::new(x.num as i64, y.num as i64))
        })
        .collect()
}

#[cfg(test)]
/// Draws the points to stderr, scaled to `width` columns. Terminal characters are about twice as
/// tall as they are wide, so rows are scaled to half that to keep the shape's proportions. The
/// SHOVEL is drawn as `S`; several points in one character are drawn as `#`.
fn print_points(points: &FxHashMap<&str, Point>, width: i64) {
    let (min_x, max_x) = (
        points.values().map(|p| p.x).min().unwrap(),
        points.values().map(|p| p.x).max().unwrap(),
    );
    let (min_y, max_y) = (
        points.values().map(|p| p.y).min().unwrap(),
        points.values().map(|p| p.y).max().unwrap(),
    );
    let span_x = (max_x - min_x).max(1);
    let span_y = (max_y - min_y).max(1);
    let height = (span_y * width / span_x / 2).max(1);

    let mut grid = vec![vec![b' '; width as usize]; height as usize];
    for (&name, p) in points {
        let col = (p.x - min_x) * (width - 1) / span_x;
        let row = (p.y - min_y) * (height - 1) / span_y;
        let cell = &mut grid[row as usize][col as usize];
        *cell = if name == "SHOVEL" { b'S' } else { b'#' };
    }

    eprintln!(
        "{} points, x {min_x}..={max_x}, y {min_y}..={max_y}, one character ≈ {} x {}",
        points.len(),
        span_x / width,
        span_y / height,
    );
    for row in grid {
        eprintln!("{}", String::from_utf8(row).unwrap().trim_end());
    }
}

/// Every name that can be located, stopping early once `target` is (if given).
fn locate<'a>(rules: &[Rule<'a>], target: Option<&str>) -> FxHashMap<&'a str, Point> {
    // For each name, the rules that need it as an input.
    let mut users: FxHashMap<&str, Vec<usize>> = FxHashMap::default();
    // For each rule, how many of its inputs are still unknown.
    let mut waiting = Vec::with_capacity(rules.len());
    // Rules whose inputs are all known, ready to work out.
    let mut ready = VecDeque::new();

    for (i, rule) in rules.iter().enumerate() {
        let inputs = rule.inputs();
        for &input in &inputs {
            users.entry(input).or_default().push(i);
        }
        waiting.push(inputs.len());
        if inputs.is_empty() {
            ready.push_back(i);
        }
    }

    let mut known: FxHashMap<&str, Point> = FxHashMap::default();
    while let Some(i) = ready.pop_front() {
        let rule = rules[i];
        // Another rule for this name finished first. They agree, so this one adds nothing.
        if known.contains_key(rule.name) {
            continue;
        }

        let p = match rule.how {
            How::At(p) => p,
            How::Offset(offset, from) => known[from] + offset,
            How::Between(a, b) => {
                let (a, b) = (known[a], known[b]);
                // Midpoints in the input always come out whole.
                Point::new((a.x + b.x) / 2, (a.y + b.y) / 2)
            }
        };
        known.insert(rule.name, p);
        if target == Some(rule.name) {
            break;
        }

        // Each name is located once, so each rule hears about each of its inputs once.
        for &user in users.get(rule.name).into_iter().flatten() {
            waiting[user] -= 1;
            if waiting[user] == 0 {
                ready.push_back(user);
            }
        }
    }
    known
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), "10185,13797");
    }

    /// The steps the puzzle walks through. G depends on H, which is never defined, so it's never
    /// located.
    #[test]
    fn locates_each_step() {
        let known = locate(&parse(EXAMPLE), None);
        assert_eq!(known["B"], Point::new(10623, 13546));
        assert_eq!(known["D"], Point::new(10501, 13717));
        assert_eq!(known["C"], Point::new(10410, 13777));
        assert_eq!(known["SHOVEL"], Point::new(10185, 13797));
        assert!(!known.contains_key("G"));
    }

    /// The case from the real input: `CM` is never located, but it cancels out, so `X` must be
    /// wherever `RDJ` is.
    #[test]
    fn unknowns_cancel() {
        let rules = parse(
            "HFMTW is between RDJ and CM\nHFMTW is between X and CM\nRDJ is -1,-262 from FTH\nFTH is at 10,300\n",
        );
        assert_eq!(part2(&rules), "9,38");
        assert!(!solve(&rules).contains_key("CM"));
    }

    /// Solving everything at once agrees with working forward wherever forward gets an answer.
    #[test]
    fn solve_agrees_with_locate() {
        let rules = parse(EXAMPLE);
        let solved = solve(&rules);
        for (name, p) in locate(&rules, None) {
            assert_eq!(solved[name], p, "{name}");
        }
    }

    /// Prints every point the forward search locates in the real input, scaled to the terminal:
    /// `cargo test --lib year2026::day07::tests::print_grid -- --ignored --nocapture`
    #[test]
    #[ignore = "prints a picture; run by hand"]
    fn print_grid() {
        let input = std::fs::read_to_string("input/year2026/day07.txt").unwrap();
        print_points(&locate(&parse(&input), None), 150);
    }

    #[test]
    fn parses_each_kind() {
        let rules = parse("X is at 123,456\nY is -2,+8 from X\nZ is between X and Y\n");
        assert_eq!(rules[0].how, How::At(Point::new(123, 456)));
        assert_eq!(rules[1].how, How::Offset(Point::new(-2, 8), "X"));
        assert_eq!(rules[2].how, How::Between("X", "Y"));
        let known = locate(&rules, None);
        assert_eq!(known["Y"], Point::new(121, 464));
        assert_eq!(known["Z"], Point::new(122, 460));
    }
}
