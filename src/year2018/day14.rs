//! # Day 14: Chocolate Charts
//!
//! Grow the scoreboard as a byte vector. Part 2 checks the tail of the board against the
//! target digits after every appended recipe.

fn extend(board: &mut Vec<u8>, a: &mut usize, b: &mut usize) {
    let sum = board[*a] + board[*b];
    if sum >= 10 {
        board.push(1);
    }
    board.push(sum % 10);
    *a = (*a + 1 + board[*a] as usize) % board.len();
    *b = (*b + 1 + board[*b] as usize) % board.len();
}

/// The puzzle input as a list of digits.
pub fn parse(input: &str) -> Vec<u8> {
    input.trim().bytes().map(|b| b - b'0').collect()
}

pub fn part1(digits: &[u8]) -> String {
    let n = digits.iter().fold(0, |n, &d| n * 10 + d as usize);
    let mut board = vec![3, 7];
    let (mut a, mut b) = (0, 1);
    while board.len() < n + 10 {
        extend(&mut board, &mut a, &mut b);
    }
    board[n..n + 10]
        .iter()
        .map(|&d| (b'0' + d) as char)
        .collect()
}

pub fn part2(target: &[u8]) -> usize {
    let mut board = Vec::with_capacity(32_000_000);
    board.extend([3, 7]);
    let (mut a, mut b) = (0, 1);
    let mut checked = 0;
    loop {
        extend(&mut board, &mut a, &mut b);
        while checked + target.len() <= board.len() {
            if board[checked..checked + target.len()] == *target {
                return checked;
            }
            checked += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(&parse("9")), "5158916779");
        assert_eq!(part1(&parse("5")), "0124515891");
        assert_eq!(part1(&parse("18")), "9251071085");
        assert_eq!(part1(&parse("2018")), "5941429882");
        assert_eq!(part2(&parse("51589")), 9);
        assert_eq!(part2(&parse("01245")), 5);
        assert_eq!(part2(&parse("92510")), 18);
        assert_eq!(part2(&parse("59414")), 2018);
    }
}
