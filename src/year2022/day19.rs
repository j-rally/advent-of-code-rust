//! # Day 19: Not Enough Minerals
//!
//! DFS that branches on which robot to build next (skipping idle minutes), caps
//! each robot type at the most that resource can be spent per minute, and prunes
//! with an optimistic geode bound.

use rayon::prelude::*;

struct Blueprint {
    id: u32,
    ore: u32,
    clay: u32,
    obs: (u32, u32),
    geode: (u32, u32),
}

fn read_input(input: &str) -> Vec<Blueprint> {
    input
        .split("Blueprint")
        .filter(|b| !b.trim().is_empty())
        .map(|b| {
            let n: Vec<u32> = b
                .split(|c: char| !c.is_ascii_digit())
                .filter(|s| !s.is_empty())
                .map(|s| s.parse().unwrap())
                .collect();
            Blueprint {
                id: n[0],
                ore: n[1],
                clay: n[2],
                obs: (n[3], n[4]),
                geode: (n[5], n[6]),
            }
        })
        .collect()
}

#[derive(Clone, Copy)]
struct State {
    time: u32,
    robots: [u32; 4],
    res: [u32; 4],
}

fn dfs(bp: &Blueprint, s: State, max_ore: u32, best: &mut u32) {
    let t = s.time;
    let geodes_now = s.res[3] + s.robots[3] * t;
    *best = (*best).max(geodes_now);
    if t <= 1 || geodes_now + t * (t - 1) / 2 <= *best {
        return;
    }
    // costs as [ore, clay, obsidian] for robots ore, clay, obsidian, geode
    let costs = [
        [bp.ore, 0, 0],
        [bp.clay, 0, 0],
        [bp.obs.0, bp.obs.1, 0],
        [bp.geode.0, 0, bp.geode.1],
    ];
    let caps = [max_ore, bp.obs.1, bp.geode.1, u32::MAX];
    for kind in (0..4).rev() {
        if s.robots[kind] >= caps[kind] {
            continue;
        }
        // Minutes to wait until affordable.
        let mut wait = 0;
        let mut possible = true;
        for r in 0..3 {
            let need = costs[kind][r];
            if need > s.res[r] {
                if s.robots[r] == 0 {
                    possible = false;
                    break;
                }
                wait = wait.max((need - s.res[r]).div_ceil(s.robots[r]));
            }
        }
        if !possible || wait + 1 >= t {
            continue;
        }
        let elapsed = wait + 1;
        let mut next = s;
        next.time = t - elapsed;
        for r in 0..4 {
            next.res[r] = s.res[r] + s.robots[r] * elapsed - if r < 3 { costs[kind][r] } else { 0 };
        }
        next.robots[kind] += 1;
        dfs(bp, next, max_ore, best);
    }
}

fn max_geodes(bp: &Blueprint, time: u32) -> u32 {
    let max_ore = bp.ore.max(bp.clay).max(bp.obs.0).max(bp.geode.0);
    let mut best = 0;
    dfs(
        bp,
        State {
            time,
            robots: [1, 0, 0, 0],
            res: [0; 4],
        },
        max_ore,
        &mut best,
    );
    best
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    read_input(input)
        .par_iter()
        .map(|bp| bp.id * max_geodes(bp, 24))
        .sum::<u32>()
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    read_input(input)
        .par_iter()
        .take(3)
        .map(|bp| max_geodes(bp, 32))
        .product::<u32>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Blueprint 1: Each ore robot costs 4 ore. Each clay robot costs 2 ore. Each obsidian robot costs 3 ore and 14 clay. Each geode robot costs 2 ore and 7 obsidian.
Blueprint 2: Each ore robot costs 2 ore. Each clay robot costs 3 ore. Each obsidian robot costs 3 ore and 8 clay. Each geode robot costs 3 ore and 12 obsidian.
";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE).to_string(), "33");
        let bps = read_input(EXAMPLE);
        assert_eq!(max_geodes(&bps[0], 32), 56);
        assert_eq!(max_geodes(&bps[1], 32), 62);
    }
}
