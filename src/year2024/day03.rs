//! # Day 3: Mull It Over
//!
//! Regex scanning for `mul(a,b)`; part 2 also matches `do()`/`don't()` to toggle whether
//! multiplications count.

/// The parts scan the corrupted memory with different regexes, so the raw text is shared.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    let mut count = 0;
    let re = regex::Regex::new(r"mul\((\d{1,3}),(\d{1,3})\)").unwrap();
    for cap in re.captures_iter(input) {
        let a = cap[1].parse::<u32>().unwrap();
        let b = cap[2].parse::<u32>().unwrap();
        count += a * b;
    }
    count
}

pub fn part2(input: &str) -> u32 {
    let mut count = 0;
    let re = regex::Regex::new(r"mul\((?P<a>\d+),(?P<b>\d+)\)|(?P<do>do\(\))|(?P<dont>don't\(\))")
        .unwrap();
    let mut enabled = true;

    for cap in re.captures_iter(input) {
        if cap.name("do").is_some() {
            enabled = true;
        }

        if cap.name("dont").is_some() {
            enabled = false;
        }

        if enabled && let (Some(a), Some(b)) = (cap.name("a"), cap.name("b")) {
            count += a.as_str().parse::<u32>().unwrap() * b.as_str().parse::<u32>().unwrap();
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let example = "xmul(2,4)%&mul[3,7]!@^do_not_mul(5,5)+mul(32,64]then(mul(11,8)mul(8,5))";
        assert_eq!(part1(parse(example)), 161);
    }

    #[test]
    fn part2_example() {
        let example = "xmul(2,4)&mul[3,7]!^don't()_mul(5,5)+mul(32,64](mul(11,8)undo()?mul(8,5))";
        assert_eq!(part2(parse(example)), 48);
    }
}
