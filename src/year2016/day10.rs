//! # Day 10: Balance Bots
//!
//! Parse the rules, then repeatedly let any bot holding two chips hand them
//! on, recording which bot compared the target pair and the output bins.

use rustc_hash::FxHashMap;

#[derive(Clone, Copy)]
enum Dest {
    Bot(u32),
    Output(u32),
}

/// Where each bot sends its low and high chips, and the chips each bot starts with.
pub struct Factory {
    rules: FxHashMap<u32, (Dest, Dest)>,
    bots: FxHashMap<u32, Vec<u32>>,
}

pub fn parse(input: &str) -> Factory {
    let mut rules = FxHashMap::default();
    let mut bots: FxHashMap<u32, Vec<u32>> = FxHashMap::default();
    let dest = |kind: &str, n: &str| {
        let n = n.parse().unwrap();
        if kind == "bot" {
            Dest::Bot(n)
        } else {
            Dest::Output(n)
        }
    };
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w[0] == "value" {
            bots.entry(w[5].parse().unwrap())
                .or_default()
                .push(w[1].parse().unwrap());
        } else {
            rules.insert(
                w[1].parse().unwrap(),
                (dest(w[5], w[6]), dest(w[10], w[11])),
            );
        }
    }
    Factory { rules, bots }
}

pub fn part1(factory: &Factory) -> u32 {
    simulate(factory, (61, 17)).0
}

pub fn part2(factory: &Factory) -> u32 {
    let out = simulate(factory, (61, 17)).1;
    out[&0] * out[&1] * out[&2]
}

/// Runs the factory to completion. Returns the bot that compared the `want` chips and the
/// contents of every output bin.
fn simulate(factory: &Factory, want: (u32, u32)) -> (u32, FxHashMap<u32, u32>) {
    let mut bots = factory.bots.clone();
    let want = (want.0.min(want.1), want.0.max(want.1));
    let mut outputs = FxHashMap::default();
    let mut comparer = u32::MAX;
    let mut queue: Vec<u32> = bots
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(&k, _)| k)
        .collect();
    while let Some(bot) = queue.pop() {
        let chips = std::mem::take(bots.get_mut(&bot).unwrap());
        let (lo, hi) = (chips[0].min(chips[1]), chips[0].max(chips[1]));
        if (lo, hi) == want {
            comparer = bot;
        }
        let (dl, dh) = factory.rules[&bot];
        for (d, v) in [(dl, lo), (dh, hi)] {
            match d {
                Dest::Output(o) => {
                    outputs.insert(o, v);
                }
                Dest::Bot(b) => {
                    let e = bots.entry(b).or_default();
                    e.push(v);
                    if e.len() == 2 {
                        queue.push(b);
                    }
                }
            }
        }
    }
    (comparer, outputs)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EX: &str = "value 5 goes to bot 2\nbot 2 gives low to bot 1 and high to bot 0\nvalue 3 goes to bot 1\nbot 1 gives low to output 1 and high to bot 0\nbot 0 gives low to output 2 and high to output 0\nvalue 2 goes to bot 2\n";

    #[test]
    fn examples() {
        let (bot, out) = simulate(&parse(EX), (5, 2));
        assert_eq!(bot, 2);
        assert_eq!((out[&0], out[&1], out[&2]), (5, 2, 3));
    }
}
