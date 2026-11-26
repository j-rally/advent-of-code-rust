//! # Day 4: Giant Squid
//!
//! Map each drawn number to the turn it was called. A board wins at the earliest turn where some
//! row or column is complete (the minimum over lines of the line's maximum call time).

fn scores(input: &str) -> Vec<(usize, u32)> {
    let input = input.replace('\r', "");
    let mut blocks = input.trim().split("\n\n");
    let draws: Vec<u32> = blocks
        .next()
        .unwrap()
        .split(',')
        .map(|s| s.trim().parse().unwrap())
        .collect();
    let mut turn = vec![usize::MAX; 1000];
    for (i, &d) in draws.iter().enumerate() {
        if turn[d as usize] == usize::MAX {
            turn[d as usize] = i;
        }
    }

    blocks
        .map(|block| {
            let board: Vec<u32> = block
                .split_ascii_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();
            let t = |r: usize, c: usize| turn[board[r * 5 + c] as usize];
            let mut win = usize::MAX;
            for i in 0..5 {
                win = win.min((0..5).map(|j| t(i, j)).max().unwrap());
                win = win.min((0..5).map(|j| t(j, i)).max().unwrap());
            }
            let unmarked: u32 = board.iter().filter(|&&n| turn[n as usize] > win).sum();
            (win, unmarked * draws[win])
        })
        .collect()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    scores(input).into_iter().min().unwrap().1
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    scores(input).into_iter().max().unwrap().1
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "7,4,9,5,11,17,23,2,0,14,21,24,10,16,13,6,15,25,12,22,18,20,8,19,3,26,1

22 13 17 11  0
 8  2 23  4 24
21  9 14 16  7
 6 10  3 18  5
 1 12 20 15 19

 3 15  0  2 22
 9 18 13 17  5
19  8  7 25 23
20 11 10 24  4
14 21 16 12  6

14 21 17 24  4
10 16 15  9 19
18  8 23 26 20
22 11 13  6  5
 2  0 12  3  7
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "4512");
        assert_eq!(part2(EXAMPLE).to_string(), "1924");
    }
}
