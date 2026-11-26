//! # Day 13: Point of Incidence
//!
//! Try every vertical then horizontal mirror line, counting cells that differ from their
//! reflection. Part 1 wants a perfect mirror; part 2 wants exactly one smudge.

pub fn parse(input: &str) -> Vec<Vec<&str>> {
    input
        .split("\n\n")
        .map(|pattern| pattern.lines().collect())
        .collect()
}

pub fn part1(patterns: &[Vec<&str>]) -> usize {
    summarize(patterns, 0)
}

pub fn part2(patterns: &[Vec<&str>]) -> usize {
    summarize(patterns, 1)
}

fn summarize(patterns: &[Vec<&str>], expected_wrong_count: usize) -> usize {
    patterns
        .iter()
        .map(|lines| {
            if let Some(x) = get_vertical_mirror_position(lines, expected_wrong_count) {
                x + 1
            } else {
                (get_horizontal_mirror_position(lines, expected_wrong_count).unwrap() + 1) * 100
            }
        })
        .sum()
}

fn get_horizontal_mirror_position(lines: &[&str], expected_wrong_count: usize) -> Option<usize> {
    (0..lines.len() - 1).find(|&row| {
        let count_wrong: usize = lines[..=row]
            .iter()
            .enumerate()
            .filter_map(|(y, s)| lines.get(get_mirror(y, row)).map(|m| (s, m)))
            .map(|(s, m)| s.bytes().zip(m.bytes()).filter(|(a, b)| a != b).count())
            .sum();
        count_wrong == expected_wrong_count
    })
}

fn get_vertical_mirror_position(lines: &[&str], expected_wrong_count: usize) -> Option<usize> {
    (0..lines[0].len() - 1).find(|&col| {
        let count_wrong: usize = lines
            .iter()
            .map(|s| {
                let s = s.as_bytes();
                (0..=col)
                    .filter(|&x| s.get(get_mirror(x, col)).is_some_and(|&m| m != s[x]))
                    .count()
            })
            .sum();
        count_wrong == expected_wrong_count
    })
}

/// Where `a` lands when reflected in the mirror just after `col_mirror`.
fn get_mirror(a: usize, col_mirror: usize) -> usize {
    col_mirror.abs_diff(a) + col_mirror + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "#.##..##.
..#.##.#.
##......#
##......#
..#.##.#.
..##..##.
#.##..##.

#...##..#
#....#..#
..##..###
#####.##.
#####.##.
..##..###
#....#..#";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 405);
    }

    #[test]
    fn get_col_mirror_test() {
        assert_eq!(get_mirror(3, 4), 6);
        assert_eq!(get_mirror(2, 4), 7);
        assert_eq!(get_mirror(1, 4), 8);
        assert_eq!(get_mirror(0, 4), 9);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 400);
    }
}
