//! # Day 2: Fulminating Farmland

/// The program: one color per instruction.
pub fn parse(input: &str) -> Vec<char> {
    input.trim().chars().collect()
}

pub fn part1(program: &[char]) -> usize {
    let mut curr = 'r';
    program
        .iter()
        .map(|&next| {
            let d = distance(curr, next);
            curr = next;
            d
        })
        .sum()
}

/// Waypoints repeat `roygbv`; the robot moves forward to the next waypoint of the given color.
/// Going to the same color is a full lap of 6.
fn distance(curr: char, next: char) -> usize {
    (position(next) + 5 - position(curr)) % 6 + 1
}

fn position(color: char) -> usize {
    "roygbv".find(color).unwrap()
}

/// The furthest move is always the color you're on (a full lap of 6), then the one just behind
/// it. So the best order uses up each color before moving to the color behind it: starting on
/// red, that's r, v, b, g, y, o. Each group costs one move to reach it plus 6 per extra copy.
pub fn part2(program: &[char]) -> usize {
    let mut counts = [0; 6];
    for &color in program {
        counts[position(color)] += 1;
    }

    let mut curr = 'r';
    let mut total = 0;
    for next in "rvbgyo".chars() {
        let n = counts[position(next)];
        if n > 0 {
            total += distance(curr, next) + 6 * (n - 1);
            curr = next;
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_examples() {
        assert_eq!(part1(&parse("obbvb")), 16);
        assert_eq!(part1(&parse("roygbv")), 11);
        assert_eq!(part1(&parse("vbgyor")), 30);
        assert_eq!(part1(&parse("vvvvvv")), 35);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2(&parse("rybryb")), 32);
        assert_eq!(part2(&parse("vrvbvg")), 33);
        assert_eq!(part2(&parse("groovyyoyo")), 55);
        assert_eq!(part2(&parse("roygbvroygbvroygbv")), 103);
    }
}
