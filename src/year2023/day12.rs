//! # Day 12: Hot Springs
//!
//! Memoised recursion over the springs: a `?` branches into `.` and `#`, and a `#` must start a
//! whole damaged group. Part 2 unfolds each row five times first.
use cached::proc_macro::cached;

/// Each row's springs and damaged group sizes.
pub fn parse(input: &str) -> Vec<(&str, Vec<usize>)> {
    input
        .lines()
        .map(|line| {
            let (row, pattern) = line.split_once(' ').unwrap();
            (
                row,
                pattern.split(',').map(|s| s.parse().unwrap()).collect(),
            )
        })
        .collect()
}

pub fn part1(rows: &[(&str, Vec<usize>)]) -> usize {
    rows.iter()
        .map(|(row, groups)| arrangements(format!("{row}.").chars().collect(), groups.clone()))
        .sum()
}

pub fn part2(rows: &[(&str, Vec<usize>)]) -> usize {
    rows.iter()
        .map(|(row, groups)| {
            let unfolded = format!("{}.", [*row; 5].join("?"));
            arrangements(unfolded.chars().collect(), groups.repeat(5))
        })
        .sum()
}

/// `chars` always ends in `.`, so a group can be checked for a following operational spring.
#[cached]
fn arrangements(chars: Vec<char>, groups: Vec<usize>) -> usize {
    if chars.is_empty() {
        return if groups.is_empty() { 1 } else { 0 };
    }
    match chars[0] {
        '.' => arrangements(chars[1..].to_vec(), groups),
        '?' => {
            let mut one = chars.clone();
            one[0] = '.';
            let mut two = chars;
            two[0] = '#';
            arrangements(one, groups.clone()) + arrangements(two, groups)
        }
        '#' => {
            if groups.is_empty() || chars.len() < groups[0] {
                return 0;
            }
            if chars[..groups[0]].contains(&'.') {
                return 0;
            }
            // Group doesn't end in #
            if chars[groups[0]] == '#' {
                return 0;
            }
            arrangements(chars[(groups[0] + 1)..].to_vec(), groups[1..].to_vec())
        }
        c => panic!("unexpected spring {c:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "???.### 1,1,3
.??..??...?##. 1,1,3
?#?#?#?#?#?#?#? 1,3,1,6
????.#...#... 4,1,1
????.######..#####. 1,6,5
?###???????? 3,2,1";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 21);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 525152);
    }
}
