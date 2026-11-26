//! # Day 20: A Regular Map
//!
//! Walk the regex with a stack of branch start positions, recording the shortest known door
//! count to every room. Both parts are then queries over the distance map.
use rustc_hash::FxHashMap;

fn distances(input: &str) -> FxHashMap<(i32, i32), u32> {
    let mut dist = FxHashMap::default();
    let mut pos = (0, 0);
    let mut stack = Vec::new();
    dist.insert(pos, 0);
    for b in input.trim().bytes() {
        let (dx, dy) = match b {
            b'N' => (0, -1),
            b'S' => (0, 1),
            b'E' => (1, 0),
            b'W' => (-1, 0),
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
        pos = (pos.0 + dx, pos.1 + dy);
        let entry = dist.entry(pos).or_insert(d);
        *entry = (*entry).min(d);
    }
    dist
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> u32 {
    *distances(input).values().max().unwrap()
}

pub fn part2(input: &str) -> usize {
    distances(input).values().filter(|&&d| d >= 1000).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(part1("^WNE$"), 3);
        assert_eq!(part1("^ENWWW(NEEE|SSE(EE|N))$"), 10);
        assert_eq!(part1("^ENNWSWW(NEWS|)SSSEEN(WNSE|)EE(SWEN|)NNN$"), 18);
        assert_eq!(
            part1("^ESSWWN(E|NNENN(EESS(WNSE|)SSS|WWWSSSSE(SW|NNNE)))$"),
            23
        );
        assert_eq!(
            part1("^WSSEESWWWNW(S|NENNEEEENN(ESSSSW(NWSW|SSEN)|WSWWN(E|WWS(E|SS))))$"),
            31
        );
    }
}
