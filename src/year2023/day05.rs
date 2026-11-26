//! # Day 5: If You Give A Seed A Fertilizer
//!
//! Part 1 pushes every seed forward through the maps. Part 2 searches locations upwards from 0,
//! mapping each back to a seed until one falls inside a seed range.

pub struct Almanac {
    seeds: Vec<u64>,
    maps: Vec<Vec<Map>>,
}

struct Map {
    source: u64,
    destination: u64,
    length: u64,
}

impl Map {
    fn get_source(&self, dest: u64) -> Option<u64> {
        (self.destination..self.destination + self.length)
            .contains(&dest)
            .then(|| dest - self.destination + self.source)
    }

    fn get_dest(&self, source: u64) -> Option<u64> {
        (self.source..self.source + self.length)
            .contains(&source)
            .then(|| source - self.source + self.destination)
    }
}

pub fn parse(input: &str) -> Almanac {
    let mut sections = input.split("\n\n");
    let seeds = sections
        .next()
        .unwrap()
        .split_whitespace()
        .skip(1)
        .map(|s| s.parse().unwrap())
        .collect();
    let maps = sections.map(parse_map).collect();
    Almanac { seeds, maps }
}

fn parse_map(s: &str) -> Vec<Map> {
    s.lines()
        .skip(1)
        .map(|l| {
            let mut split = l.split_whitespace().map(|n| n.parse().unwrap());
            let destination = split.next().unwrap();
            let source = split.next().unwrap();
            let length = split.next().unwrap();
            Map {
                source,
                destination,
                length,
            }
        })
        .collect()
}

pub fn part1(almanac: &Almanac) -> u64 {
    almanac
        .seeds
        .iter()
        .map(|&seed| {
            almanac.maps.iter().fold(seed, |curr, map| {
                map.iter().find_map(|m| m.get_dest(curr)).unwrap_or(curr)
            })
        })
        .min()
        .unwrap()
}

pub fn part2(almanac: &Almanac) -> u64 {
    let valid_ranges: Vec<_> = almanac
        .seeds
        .chunks_exact(2)
        .map(|pair| pair[0]..=pair[0] + pair[1])
        .collect();

    (0..)
        .find(|&location| {
            let seed = source(location, &almanac.maps);
            valid_ranges.iter().any(|r| r.contains(&seed))
        })
        .unwrap()
}

fn source(location: u64, maps: &[Vec<Map>]) -> u64 {
    maps.iter().rev().fold(location, |curr, map| {
        map.iter().find_map(|m| m.get_source(curr)).unwrap_or(curr)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "seeds: 79 14 55 13

seed-to-soil map:
50 98 2
52 50 48

soil-to-fertilizer map:
0 15 37
37 52 2
39 0 15

fertilizer-to-water map:
49 53 8
0 11 42
42 0 7
57 7 4

water-to-light map:
88 18 7
18 25 70

light-to-temperature map:
45 77 23
81 45 19
68 64 13

temperature-to-humidity map:
0 69 1
1 0 69

humidity-to-location map:
60 56 37
56 93 4";

    #[test]
    fn test_part1() {
        assert_eq!(part1(&parse(EXAMPLE)), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 46);
    }
}
