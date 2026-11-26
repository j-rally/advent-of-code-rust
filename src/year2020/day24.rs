//! # Day 24: Lobby Layout
//!
//! Hex tiles use axial coordinates. Part 2 runs the automaton on a dense grid large enough
//! for 100 days of growth, scattering neighbour counts from the black tiles each day.
const DAYS: usize = 100;

fn initial(input: &str) -> Vec<(i32, i32)> {
    let mut black: Vec<(i32, i32)> = Vec::new();
    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (mut q, mut r) = (0, 0);
        let mut bytes = line.bytes();
        while let Some(c) = bytes.next() {
            let (dq, dr) = match c {
                b'e' => (1, 0),
                b'w' => (-1, 0),
                b'n' => match bytes.next() {
                    Some(b'e') => (1, -1),
                    _ => (0, -1),
                },
                _ => match bytes.next() {
                    Some(b'e') => (0, 1),
                    _ => (-1, 1),
                },
            };
            q += dq;
            r += dr;
        }
        if let Some(i) = black.iter().position(|&t| t == (q, r)) {
            black.swap_remove(i);
        } else {
            black.push((q, r));
        }
    }
    black
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    initial(input).len()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let start = initial(input);
    let reach = start
        .iter()
        .map(|&(q, r)| q.abs().max(r.abs()))
        .max()
        .unwrap_or(0) as usize;
    let half = reach + DAYS + 2;
    let size = 2 * half + 1;
    let neighbours: [isize; 6] = [
        1,
        -1,
        -(size as isize),
        size as isize,
        1 - size as isize,
        size as isize - 1,
    ];

    let mut state = vec![false; size * size];
    let mut counts = vec![0u8; size * size];
    let mut black: Vec<usize> = start
        .iter()
        .map(|&(q, r)| (r + half as i32) as usize * size + (q + half as i32) as usize)
        .collect();
    for &i in &black {
        state[i] = true;
    }
    for _ in 0..DAYS {
        for &i in &black {
            for &o in &neighbours {
                counts[(i as isize + o) as usize] += 1;
            }
        }
        black.clear();
        for i in 0..size * size {
            let c = counts[i];
            let on = if state[i] { c == 1 || c == 2 } else { c == 2 };
            state[i] = on;
            counts[i] = 0;
            if on {
                black.push(i);
            }
        }
    }
    black.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "sesenwnenenewseeswwswswwnenewsewsw
neeenesenwnwwswnenewnwwsewnenwseswesw
seswneswswsenwwnwse
nwnwneseeswswnenewneswwnewseswneseene
swweswneswnenwsewnwneneseenw
eesenwseswswnenwswnwnwsewwnwsene
sewnenenenesenwsewnenwwwse
wenwwweseeeweswwwnwwe
wsweesenenewnwwnwsenewsenwwsesesenwne
neeswseenwwswnwswswnw
nenwswwsewswnenenewsenwsenwnesesenew
enewnwewneswsewnwswenweswnenwsenwsw
sweneswneswneneenwnewenewwneswswnese
swwesenesewenwneswnwwneseswwne
enesenwswwswneneswsenwnewswseenwsese
wnwnesenesenenwwnenwsewesewsesesew
nenewswnwewswnenesenwnesewesw
eneswnwswnwsenenwnwnwwseeswneewsenese
neswnwewnwnwseenwseesewsenwsweewe
wseweeenwnesenwwwswnew
";

    #[test]
    fn examples() {
        assert_eq!(initial("nwwswee"), vec![(0, 0)]);
        assert_eq!(part1(EXAMPLE).to_string(), "10");
        assert_eq!(part2(EXAMPLE).to_string(), "2208");
    }
}
