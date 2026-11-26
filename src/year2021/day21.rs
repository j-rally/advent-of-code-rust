//! # Day 21: Dirac Dice
//!
//! Part 1 simulates the deterministic die. Part 2 memoises win counts on (current position,
//! other position, current score, other score), branching over the 7 distinct three-roll sums
//! weighted by how many of the 27 universes produce them.

fn read_input(input: &str) -> (u64, u64) {
    let mut it = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.trim().rsplit(' ').next().unwrap().parse().unwrap());
    (it.next().unwrap(), it.next().unwrap())
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let (a, b) = read_input(input);
    let mut pos = [a - 1, b - 1];
    let mut score = [0u64; 2];
    let mut rolls = 0;
    let mut player = 0;
    loop {
        let total = 3 * (rolls % 100) + 6;
        rolls += 3;
        pos[player] = (pos[player] + total) % 10;
        score[player] += pos[player] + 1;
        if score[player] >= 1000 {
            return score[1 - player] * rolls;
        }
        player = 1 - player;
    }
}

const SPLITS: [(u64, u64); 7] = [(3, 1), (4, 3), (5, 6), (6, 7), (7, 6), (8, 3), (9, 1)];

fn wins(p1: usize, p2: usize, s1: usize, s2: usize, memo: &mut [Option<(u64, u64)>]) -> (u64, u64) {
    let key = ((p1 * 10 + p2) * 21 + s1) * 21 + s2;
    if let Some(v) = memo[key] {
        return v;
    }
    let (mut w1, mut w2) = (0, 0);
    for &(roll, n) in &SPLITS {
        let np = (p1 + roll as usize) % 10;
        let ns = s1 + np + 1;
        if ns >= 21 {
            w1 += n;
        } else {
            let (o2, o1) = wins(p2, np, s2, ns, memo);
            w1 += n * o1;
            w2 += n * o2;
        }
    }
    memo[key] = Some((w1, w2));
    (w1, w2)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let (a, b) = read_input(input);
    let mut memo = vec![None; 10 * 10 * 21 * 21];
    let (w1, w2) = wins(a as usize - 1, b as usize - 1, 0, 0, &mut memo);
    w1.max(w2)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Player 1 starting position: 4\nPlayer 2 starting position: 8\n";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "739785");
        assert_eq!(part2(EXAMPLE).to_string(), "444356092776315");
    }
}
