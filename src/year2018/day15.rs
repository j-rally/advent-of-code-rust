//! # Day 15: Beverage Bandits
//!
//! Direct simulation. Each move uses one BFS from the unit to pick the nearest in-range
//! square (reading-order ties) and a second BFS back from that square to pick the first step.
//! Part 2 tries increasing elf attack powers, aborting each battle on the first elf death.
use std::collections::VecDeque;

#[derive(Clone, Copy)]
struct Unit {
    pos: usize,
    hp: i32,
    elf: bool,
}

/// The map as a flat array, so index order is reading order.
#[derive(Clone)]
pub struct Cave {
    walls: Vec<bool>,
    width: usize,
    units: Vec<Unit>,
}

const NONE: usize = usize::MAX;

pub fn parse(input: &str) -> Cave {
    let lines: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    let width = lines[0].len();
    let mut walls = Vec::with_capacity(width * lines.len());
    let mut units = Vec::new();
    for line in &lines {
        for b in line.bytes() {
            if b == b'G' || b == b'E' {
                units.push(Unit {
                    pos: walls.len(),
                    hp: 200,
                    elf: b == b'E',
                });
            }
            walls.push(b == b'#');
        }
    }
    Cave {
        walls,
        width,
        units,
    }
}

/// Breadth first distances from `start` over open squares.
fn bfs(cave: &Cave, occupied: &[usize], start: usize, dist: &mut [u32]) {
    dist.fill(u32::MAX);
    dist[start] = 0;
    let mut queue = VecDeque::from([start]);
    while let Some(p) = queue.pop_front() {
        for n in [p - cave.width, p - 1, p + 1, p + cave.width] {
            if !cave.walls[n] && occupied[n] == NONE && dist[n] == u32::MAX {
                dist[n] = dist[p] + 1;
                queue.push_back(n);
            }
        }
    }
}

/// Runs the battle. Returns `None` if `stop_on_elf_death` and an elf died, otherwise the
/// outcome and whether the elves won.
fn battle(cave: &Cave, elf_power: i32, stop_on_elf_death: bool) -> Option<(i32, bool)> {
    let mut cave = cave.clone();
    let size = cave.walls.len();
    let w = cave.width;
    let mut occupied = vec![NONE; size];
    for (i, u) in cave.units.iter().enumerate() {
        occupied[u.pos] = i;
    }
    let mut dist = vec![0u32; size];
    let mut back = vec![0u32; size];
    let mut rounds = 0;
    loop {
        let mut order: Vec<usize> = (0..cave.units.len())
            .filter(|&i| cave.units[i].hp > 0)
            .collect();
        order.sort_unstable_by_key(|&i| cave.units[i].pos);
        for &i in &order {
            if cave.units[i].hp <= 0 {
                continue;
            }
            let elf = cave.units[i].elf;
            let enemy = |occ: usize, units: &[Unit]| occ != NONE && units[occ].elf != elf;
            if !cave.units.iter().any(|u| u.hp > 0 && u.elf != elf) {
                let hp: i32 = cave.units.iter().filter(|u| u.hp > 0).map(|u| u.hp).sum();
                return Some((rounds * hp, elf));
            }
            let pos = cave.units[i].pos;
            let adjacent = |p: usize| [p - w, p - 1, p + 1, p + w];

            // Move if not already next to an enemy.
            if !adjacent(pos)
                .iter()
                .any(|&n| enemy(occupied[n], &cave.units))
            {
                bfs(&cave, &occupied, pos, &mut dist);
                let target = (0..size)
                    .filter(|&p| {
                        dist[p] != u32::MAX
                            && adjacent(p).iter().any(|&n| enemy(occupied[n], &cave.units))
                    })
                    .min_by_key(|&p| (dist[p], p));
                if let Some(target) = target {
                    bfs(&cave, &occupied, target, &mut back);
                    let step = adjacent(pos)
                        .into_iter()
                        .filter(|&n| back[n] != u32::MAX && !cave.walls[n] && occupied[n] == NONE)
                        .min_by_key(|&n| (back[n], n))
                        .unwrap();
                    occupied[pos] = NONE;
                    occupied[step] = i;
                    cave.units[i].pos = step;
                }
            }

            // Attack the weakest adjacent enemy.
            let pos = cave.units[i].pos;
            let victim = adjacent(pos)
                .into_iter()
                .filter(|&n| enemy(occupied[n], &cave.units))
                .map(|n| occupied[n])
                .min_by_key(|&j| (cave.units[j].hp, cave.units[j].pos));
            if let Some(j) = victim {
                let power = if elf { elf_power } else { 3 };
                cave.units[j].hp -= power;
                if cave.units[j].hp <= 0 {
                    occupied[cave.units[j].pos] = NONE;
                    if cave.units[j].elf && stop_on_elf_death {
                        return None;
                    }
                }
            }
        }
        rounds += 1;
    }
}

pub fn part1(cave: &Cave) -> i32 {
    battle(cave, 3, false).unwrap().0
}

pub fn part2(cave: &Cave) -> i32 {
    (4..)
        .find_map(|power| battle(cave, power, true).filter(|&(_, elves)| elves))
        .unwrap()
        .0
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLES: [(&str, i32, Option<i32>); 6] = [
        (
            "#######\n#.G...#\n#...EG#\n#.#.#G#\n#..G#E#\n#.....#\n#######\n",
            27730,
            Some(4988),
        ),
        (
            "#######\n#G..#E#\n#E#E.E#\n#G.##.#\n#...#E#\n#...E.#\n#######\n",
            36334,
            None,
        ),
        (
            "#######\n#E..EG#\n#.#G.E#\n#E.##E#\n#G..#.#\n#..E#.#\n#######\n",
            39514,
            Some(31284),
        ),
        (
            "#######\n#E.G#.#\n#.#G..#\n#G.#.G#\n#G..#.#\n#...E.#\n#######\n",
            27755,
            Some(3478),
        ),
        (
            "#######\n#.E...#\n#.#..G#\n#.###.#\n#E#G#G#\n#...#G#\n#######\n",
            28944,
            Some(6474),
        ),
        (
            "#########\n#G......#\n#.E.#...#\n#..##..G#\n#...##..#\n#...#...#\n#.G...G.#\n#.....G.#\n#########\n",
            18740,
            Some(1140),
        ),
    ];

    #[test]
    fn examples() {
        for (input, p1, p2) in EXAMPLES {
            let cave = parse(input);
            assert_eq!(part1(&cave), p1);
            if let Some(p2) = p2 {
                assert_eq!(part2(&cave), p2);
            }
        }
    }

    #[test]
    fn movement() {
        // The elf picks the in-range square at (4,2) and takes the reading-order first
        // step, which is to the right.
        let mut cave = parse("#######\n#.E...#\n#.....#\n#...G.#\n#######\n");
        let mut occupied = vec![NONE; cave.walls.len()];
        for (i, u) in cave.units.iter().enumerate() {
            occupied[u.pos] = i;
        }
        let mut dist = vec![0; cave.walls.len()];
        bfs(&cave, &occupied, 2 * 7 + 4, &mut dist);
        let pos = cave.units[0].pos;
        let step = [pos - 7, pos - 1, pos + 1, pos + 7]
            .into_iter()
            .filter(|&n| dist[n] != u32::MAX)
            .min_by_key(|&n| (dist[n], n))
            .unwrap();
        cave.units[0].pos = step;
        assert_eq!(cave.units[0].pos, 7 + 3);
    }
}
