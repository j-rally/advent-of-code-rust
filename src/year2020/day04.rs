//! # Day 4: Passport Processing
//!
//! Passports are blank-line separated `key:value` groups; part 2 validates each field
//! against its rule.
/// A passport's `key:value` fields.
type Passport = Vec<(String, String)>;

pub fn parse(input: &str) -> Vec<Passport> {
    input
        .replace("\r\n", "\n")
        .trim()
        .split("\n\n")
        .map(|block| {
            block
                .split_ascii_whitespace()
                .filter_map(|kv| kv.split_once(':'))
                .map(|(k, v)| (k.to_string(), v.to_string()))
                .collect()
        })
        .collect()
}

const REQUIRED: [&str; 7] = ["byr", "iyr", "eyr", "hgt", "hcl", "ecl", "pid"];

fn has_fields(p: &[(String, String)]) -> bool {
    REQUIRED.iter().all(|r| p.iter().any(|(k, _)| k == r))
}

fn year(v: &str, lo: u32, hi: u32) -> bool {
    v.len() == 4 && v.parse::<u32>().is_ok_and(|y| (lo..=hi).contains(&y))
}

fn valid_field(k: &str, v: &str) -> bool {
    match k {
        "byr" => year(v, 1920, 2002),
        "iyr" => year(v, 2010, 2020),
        "eyr" => year(v, 2020, 2030),
        "hgt" => {
            if let Some(n) = v.strip_suffix("cm") {
                n.parse::<u32>().is_ok_and(|h| (150..=193).contains(&h))
            } else if let Some(n) = v.strip_suffix("in") {
                n.parse::<u32>().is_ok_and(|h| (59..=76).contains(&h))
            } else {
                false
            }
        }
        "hcl" => v.strip_prefix('#').is_some_and(|h| {
            h.len() == 6
                && h.bytes()
                    .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
        }),
        "ecl" => matches!(v, "amb" | "blu" | "brn" | "gry" | "grn" | "hzl" | "oth"),
        "pid" => v.len() == 9 && v.bytes().all(|c| c.is_ascii_digit()),
        _ => true,
    }
}

pub fn part1(passports: &[Passport]) -> usize {
    passports.iter().filter(|p| has_fields(p)).count()
}

pub fn part2(passports: &[Passport]) -> usize {
    passports
        .iter()
        .filter(|p| has_fields(p) && p.iter().all(|(k, v)| valid_field(k, v)))
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "ecl:gry pid:860033327 eyr:2020 hcl:#fffffd
byr:1937 iyr:2017 cid:147 hgt:183cm

iyr:2013 ecl:amb cid:350 eyr:2023 pid:028048884
hcl:#cfa07d byr:1929

hcl:#ae17e1 iyr:2013
eyr:2024
ecl:brn pid:760753108 byr:1931
hgt:179cm

hcl:#cfa07d eyr:2025 pid:166559648
iyr:2011 ecl:brn hgt:59in
";

    #[test]
    fn examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 2);
        assert_eq!(part1(&parse(&EXAMPLE.replace('\n', "\r\n"))), 2);
        assert_eq!(part2(&parse(EXAMPLE)), 2);
    }

    #[test]
    fn field_rules() {
        assert!(valid_field("byr", "2002"));
        assert!(!valid_field("byr", "2003"));
        assert!(valid_field("hgt", "60in"));
        assert!(valid_field("hgt", "190cm"));
        assert!(!valid_field("hgt", "190in"));
        assert!(!valid_field("hgt", "190"));
        assert!(valid_field("hcl", "#123abc"));
        assert!(!valid_field("hcl", "#123abz"));
        assert!(!valid_field("hcl", "123abc"));
        assert!(valid_field("ecl", "brn"));
        assert!(!valid_field("ecl", "wat"));
        assert!(valid_field("pid", "000000001"));
        assert!(!valid_field("pid", "0123456789"));
    }
}
