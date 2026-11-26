//! # Day 19: A Series of Tubes
//!
//! Follow the path from the `|` in the top row, going straight until a `+`, where we turn
//! to whichever perpendicular neighbour is not blank. Letters are collected, steps counted.

fn walk(input: &str) -> (String, usize) {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let get = |x: i64, y: i64| -> u8 {
        if x < 0 || y < 0 {
            return b' ';
        }
        grid.get(y as usize)
            .and_then(|row| row.get(x as usize))
            .copied()
            .unwrap_or(b' ')
    };
    let start = grid[0].iter().position(|&c| c == b'|').unwrap();
    let (mut x, mut y) = (start as i64, 0i64);
    let (mut dx, mut dy) = (0i64, 1i64);
    let mut letters = String::new();
    let mut steps = 0;
    loop {
        let c = get(x, y);
        if c == b' ' {
            break;
        }
        steps += 1;
        if c.is_ascii_alphabetic() {
            letters.push(c as char);
        } else if c == b'+' {
            for (ndx, ndy) in [(dy, dx), (-dy, -dx)] {
                if get(x + ndx, y + ndy) != b' ' {
                    (dx, dy) = (ndx, ndy);
                    break;
                }
            }
        }
        x += dx;
        y += dy;
    }
    (letters, steps)
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> String {
    walk(input).0
}

pub fn part2(input: &str) -> usize {
    walk(input).1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let example = [
            "     |          ",
            "     |  +--+    ",
            "     A  |  C    ",
            " F---|----E|--+ ",
            "     |  |  |  D ",
            "     +B-+  +--+ ",
            "",
        ]
        .join("\n");
        assert_eq!(part1(&example), "ABCDEF");
        assert_eq!(part2(&example), 38);
    }
}
