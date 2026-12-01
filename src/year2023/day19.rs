//! # Day 19: Aplenty
//!
//! Part 1 runs every part through the workflows from `in`. Part 2 sends a range of ratings through
//! instead, splitting it at each condition, and counts the combinations that reach `A`.
use std::collections::HashMap;
use std::ops::RangeInclusive;

pub struct System {
    rules: HashMap<String, Rule>,
    parts: Vec<Part>,
}

/// The `x`, `m`, `a` and `s` ratings, in that order.
type Part = [u32; 4];

struct Rule {
    last: String,
    rule_options: Vec<RuleOption>,
}

struct RuleOption {
    value: u32,
    result: String,
    /// Index of the rating this option checks.
    category: usize,
    greater_than: bool,
}

pub fn parse(input: &str) -> System {
    let (rules, parts) = input.split_once("\n\n").unwrap();
    System {
        rules: rules.lines().map(parse_rule).collect(),
        parts: parts.lines().map(parse_part).collect(),
    }
}

fn parse_part(value: &str) -> Part {
    let mut part = [0; 4];
    for rating in value.trim_matches(['{', '}']).split(',') {
        let (key, val) = rating.split_once('=').unwrap();
        part[category(key)] = val.parse().unwrap();
    }
    part
}

fn parse_rule(value: &str) -> (String, Rule) {
    let (input, rest) = value.split_once('{').unwrap();
    let options = rest.trim_end_matches('}').split(',').collect::<Vec<&str>>();
    let (catch_all, options) = options.split_last().unwrap();
    let rule_options = options
        .iter()
        .map(|s| {
            let (name, value) = s.split_once(['<', '>']).unwrap();
            let (value, result) = value.split_once(':').unwrap();
            RuleOption {
                value: value.parse().unwrap(),
                result: result.to_string(),
                category: category(name),
                greater_than: s.contains('>'),
            }
        })
        .collect();
    let rule = Rule {
        last: catch_all.to_string(),
        rule_options,
    };
    (input.to_string(), rule)
}

fn category(name: &str) -> usize {
    "xmas".find(name).unwrap()
}

pub fn part1(system: &System) -> u32 {
    system
        .parts
        .iter()
        .filter(|part| simulate(&system.rules, part))
        .map(|part| part.iter().sum::<u32>())
        .sum()
}

pub fn part2(system: &System) -> u128 {
    simulate_two(
        "in",
        &system.rules,
        [1..=4000, 1..=4000, 1..=4000, 1..=4000],
    )
}

fn simulate(rules: &HashMap<String, Rule>, part: &Part) -> bool {
    let mut input = "in";
    loop {
        input = rule_matches(&rules[input], part);
        match input {
            "A" => return true,
            "R" => return false,
            _ => {}
        }
    }
}

fn rule_matches<'a>(rule: &'a Rule, part: &Part) -> &'a str {
    for rule_option in &rule.rule_options {
        let rating = part[rule_option.category];
        if rule_option.greater_than == (rating > rule_option.value) && rating != rule_option.value {
            return &rule_option.result;
        }
    }
    &rule.last
}

fn simulate_two(
    input: &str,
    rules: &HashMap<String, Rule>,
    mut range_left: [RangeInclusive<u32>; 4],
) -> u128 {
    if input == "A" {
        return get_combinations_count(&range_left);
    }
    if input == "R" {
        return 0;
    }

    let rule = &rules[input];
    let mut sum = 0;
    for r in &rule.rule_options {
        let mut good_range = range_left.clone();
        let (start, end) = range_left[r.category].clone().into_inner();
        if r.greater_than {
            good_range[r.category] = (r.value + 1)..=end;
            range_left[r.category] = start..=r.value;
        } else {
            good_range[r.category] = start..=(r.value - 1);
            range_left[r.category] = r.value..=end;
        }
        sum += simulate_two(&r.result, rules, good_range);
    }
    sum + simulate_two(&rule.last, rules, range_left)
}

fn get_combinations_count(ranges: &[RangeInclusive<u32>; 4]) -> u128 {
    ranges
        .iter()
        .map(|r| u128::from(r.end() - r.start() + 1))
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "px{a<2006:qkq,m>2090:A,rfg}
pv{a>1716:R,A}
lnx{m>1548:A,A}
rfg{s<537:gd,x>2440:R,A}
qs{s>3448:A,lnx}
qkq{x<1416:A,crn}
crn{x>2662:A,R}
in{s<1351:px,qqz}
qqz{s>2770:qs,m<1801:hdj,R}
gd{a>3333:R,R}
hdj{m>838:A,pv}

{x=787,m=2655,a=1222,s=2876}
{x=1679,m=44,a=2067,s=496}
{x=2036,m=264,a=79,s=2244}
{x=2461,m=1339,a=466,s=291}
{x=2127,m=1623,a=2188,s=1013}";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 19114);
    }

    #[test]
    fn test_parse_part() {
        assert_eq!(parse_part("{x=820,m=149,a=558,s=29}"), [820, 149, 558, 29]);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 167409079868000);
    }
}
