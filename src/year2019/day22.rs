//! # Day 22: Slam Shuffle
//!
//! Every technique maps a card's position linearly (`p -> a*p + b mod n`), so the whole
//! shuffle is one linear function. Part 2 raises it to a huge power by squaring and inverts it.

/// Linear map `p -> a*p + b (mod n)`.
#[derive(Clone, Copy)]
struct Linear {
    a: i128,
    b: i128,
    n: i128,
}

impl Linear {
    fn compose(self, other: Linear) -> Linear {
        // Apply self first, then other.
        Linear {
            a: other.a * self.a % self.n,
            b: (other.a * self.b + other.b) % self.n,
            n: self.n,
        }
    }

    fn apply(self, p: i128) -> i128 {
        (self.a * p + self.b).rem_euclid(self.n)
    }

    fn pow(self, mut e: u64) -> Linear {
        let mut result = Linear {
            a: 1,
            b: 0,
            n: self.n,
        };
        let mut base = self;
        while e > 0 {
            if e & 1 == 1 {
                result = result.compose(base);
            }
            base = base.compose(base);
            e >>= 1;
        }
        result
    }
}

fn mod_pow(mut b: i128, mut e: i128, m: i128) -> i128 {
    let mut r = 1;
    b = b.rem_euclid(m);
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % m;
        }
        b = b * b % m;
        e >>= 1;
    }
    r
}

fn shuffle(input: &str, n: i128) -> Linear {
    let mut f = Linear { a: 1, b: 0, n };
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let last = line.rsplit(' ').next().unwrap();
        let g = if line == "deal into new stack" {
            Linear { a: -1, b: -1, n }
        } else if line.starts_with("cut") {
            Linear {
                a: 1,
                b: -last.parse::<i128>().unwrap(),
                n,
            }
        } else {
            Linear {
                a: last.parse::<i128>().unwrap(),
                b: 0,
                n,
            }
        };
        f = f.compose(g);
    }
    Linear {
        a: f.a.rem_euclid(n),
        b: f.b.rem_euclid(n),
        n,
    }
}

/// Final deck order for a small deck (used by the tests).
pub fn deck(input: &str, n: i128) -> Vec<i128> {
    let f = shuffle(input, n);
    let mut out = vec![0; n as usize];
    for card in 0..n {
        out[f.apply(card) as usize] = card;
    }
    out
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> i128 {
    shuffle(input, 10007).apply(2019)
}

pub fn part2(input: &str) -> i128 {
    let n = 119_315_717_514_047;
    let f = shuffle(input, n).pow(101_741_582_076_661);
    // Invert p = a*c + b to find card c at position 2020 (n is prime).
    let inv = mod_pow(f.a, n - 2, n);
    ((2020 - f.b) * inv).rem_euclid(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let d = |s: &str| deck(s, 10);
        assert_eq!(
            d("deal with increment 7\ndeal into new stack\ndeal into new stack"),
            vec![0, 3, 6, 9, 2, 5, 8, 1, 4, 7]
        );
        assert_eq!(
            d("cut 6\ndeal with increment 7\ndeal into new stack"),
            vec![3, 0, 7, 4, 1, 8, 5, 2, 9, 6]
        );
        assert_eq!(
            d("deal into new stack\ncut -2\ndeal with increment 7\ncut 8\ncut -4\ndeal with increment 7\ncut 3\ndeal with increment 9\ndeal with increment 3\ncut -1"),
            vec![9, 2, 5, 8, 1, 4, 7, 0, 3, 6]
        );
    }

    #[test]
    fn inverse_matches_forward() {
        // Part 2 machinery on the part 1 deck: invert the forward position of card 2019.
        let n = 10007;
        let input = "deal with increment 7\ncut -3\ndeal into new stack";
        let f = shuffle(input, n).pow(5);
        let p = f.apply(2019);
        let inv = mod_pow(f.a, n - 2, n);
        assert_eq!(((p - f.b) * inv).rem_euclid(n), 2019);
    }
}
