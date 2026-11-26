//! # Day 20: A Regular Map
//!
//! Walk the regex with a stack of branch start positions, recording the shortest known door
//! count to every room. Both parts are then queries over the distance map.
use crate::util::point::{ORIGIN, Point};
use rustc_hash::FxHashMap;

/// Maps every reachable room to the fewest doors needed to reach it.
pub fn parse(input: &str) -> FxHashMap<Point, u32> {
    let mut dist = FxHashMap::default();
    let mut pos = ORIGIN;
    let mut stack = Vec::new();
    dist.insert(pos, 0);
    for b in input.trim().bytes() {
        let step = match b {
            b'N' | b'S' | b'E' | b'W' => Point::from_direction(b).unwrap(),
            b'(' => {
                stack.push(pos);
                continue;
            }
            b'|' => {
                pos = *stack.last().unwrap();
                continue;
            }
            b')' => {
                pos = stack.pop().unwrap();
                continue;
            }
            _ => continue,
        };
        let d = dist[&pos] + 1;
        pos += step;
        let entry = dist.entry(pos).or_insert(d);
        *entry = (*entry).min(d);
    }
    dist
}

pub fn part1(dist: &FxHashMap<Point, u32>) -> u32 {
    *dist.values().max().unwrap()
}

pub fn part2(dist: &FxHashMap<Point, u32>) -> usize {
    dist.values().filter(|&&d| d >= 1000).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1(&parse("^WNE$")), 3);
        assert_eq!(part1(&parse("^ENWWW(NEEE|SSE(EE|N))$")), 10);
        assert_eq!(
            part1(&parse("^ENNWSWW(NEWS|)SSSEEN(WNSE|)EE(SWEN|)NNN$")),
            18
        );
        assert_eq!(
            part1(&parse(
                "^ESSWWN(E|NNENN(EESS(WNSE|)SSS|WWWSSSSE(SW|NNNE)))$"
            )),
            23
        );
        assert_eq!(
            part1(&parse(
                "^WSSEESWWWNW(S|NENNEEEENN(ESSSSW(NWSW|SSEN)|WSWWN(E|WWS(E|SS))))$"
            )),
            31
        );
    }
}
