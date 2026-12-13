//! # Day 12: Unfathomable Workshop
//!
//! The final map is far too big to build (about 6×10¹² tiles wide), but it's made of copies
//! of a few blocks. A *level 0* block is a room in mundane mode; a *level k* block is a room
//! in recursive mode, its grid filled with level `k - 1` blocks.
//!
//! Every mundane room has one door in the middle of each side. Bigger blocks have a door
//! wherever a child's door meets their edge, but in these schematics only the middle one on
//! each side leads anywhere; the rest are dead ends. ([`Summary::of_block`] checks this.) So
//! any block is just four doors and the shortest distance between each pair of them, and a
//! level `k` block's distances come from a shortest-path search over its grid of level
//! `k - 1` blocks. The workshop is room `T` at level 9 (one recursive deployment, eight
//! expansions, then mundane mode), crossed from its west door to its east door.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

/// Doors, in the order the summaries store them.
const NORTH: usize = 0;
const EAST: usize = 1;
const SOUTH: usize = 2;
const WEST: usize = 3;
/// The step from a door to the block beyond it, in door order.
const STEPS: [(i64, i64); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// The door on the other side of a doorway: north meets south, east meets west.
fn facing(door: usize) -> usize {
    (door + 2) % 4
}

pub struct Room {
    name: u8,
    /// Which room goes where (by index into [`Schematic::rooms`]), `size` × `size`.
    recursive: Vec<Vec<usize>>,
    /// Walls (`#`) and floor (`.`), `size` × `size`.
    mundane: Vec<Vec<u8>>,
}

pub struct Schematic {
    rooms: Vec<Room>,
}

pub fn parse(input: &str) -> Schematic {
    let blocks: Vec<(u8, Vec<Vec<u8>>)> = input
        .split("Room \"")
        .filter(|block| !block.trim().is_empty())
        .map(|block| {
            let mut lines = block.lines().filter(|line| !line.trim().is_empty());
            let name = lines.next().unwrap().as_bytes()[0];
            (
                name,
                lines.map(|line| line.trim().as_bytes().to_vec()).collect(),
            )
        })
        .collect();
    let index = |name: u8| {
        blocks
            .iter()
            .position(|&(n, _)| n == name)
            .expect("unknown room")
    };
    let rooms = blocks
        .iter()
        .map(|(name, grid)| {
            let (recursive, mundane) = grid.split_at(grid.len() / 2);
            let recursive = recursive
                .iter()
                .map(|row| row.iter().map(|&c| index(c)).collect())
                .collect();
            Room {
                name: *name,
                recursive,
                mundane: mundane.to_vec(),
            }
        })
        .collect();
    Schematic { rooms }
}

/// Fewest steps across the workshop: room `T` at level 9, west door to east door.
pub fn part1(schematic: &Schematic) -> u64 {
    crossing(schematic, 9)
}

pub fn part2(schematic: &Schematic) -> usize {
    schematic.rooms.len()
}

/// Fewest steps from the west edge to the east edge of room `T` at `level`.
fn crossing(schematic: &Schematic, level: usize) -> u64 {
    let t = schematic
        .rooms
        .iter()
        .position(|room| room.name == b'T')
        .expect("no room T");
    let steps = summaries_at(schematic, level)[t].distance[WEST][EAST];
    assert!(steps != u64::MAX, "no way across the workshop");
    steps
}

/// Every room's summary at `level`, built up one level at a time from mundane mode.
fn summaries_at(schematic: &Schematic, level: usize) -> Vec<Summary> {
    let mut summaries: Vec<Summary> = schematic
        .rooms
        .iter()
        .map(|room| Summary::of_mundane(&room.mundane))
        .collect();
    for _ in 0..level {
        summaries = schematic
            .rooms
            .iter()
            .map(|room| Summary::of_block(&room.recursive, &summaries))
            .collect();
    }
    summaries
}

/// A block seen from outside: `distance[a][b]` is the fewest steps from door `a` to door `b`
/// without leaving the block, or `u64::MAX` if there's no way.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Summary {
    distance: [[u64; 4]; 4],
}

impl Summary {
    /// A mundane room: a breadth-first search from each door over its floor.
    fn of_mundane(tiles: &[Vec<u8>]) -> Summary {
        let size = tiles.len();
        let mid = size / 2;
        let doors = [(mid, 0), (size - 1, mid), (mid, size - 1), (0, mid)];
        let edge_floor = (0..size)
            .flat_map(|i| [(i, 0), (i, size - 1), (0, i), (size - 1, i)])
            .filter(|&(x, y)| tiles[y][x] == b'.')
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(
            edge_floor,
            doors.into_iter().collect(),
            "a mundane room's only gaps are its four doors"
        );

        let mut distance = [[u64::MAX; 4]; 4];
        for (from, &start) in doors.iter().enumerate() {
            let mut steps = vec![vec![u64::MAX; size]; size];
            steps[start.1][start.0] = 0;
            let mut queue = VecDeque::from([start]);
            while let Some((x, y)) = queue.pop_front() {
                for (dx, dy) in STEPS {
                    let (nx, ny) = (
                        x.wrapping_add_signed(dx as isize),
                        y.wrapping_add_signed(dy as isize),
                    );
                    if nx < size && ny < size && tiles[ny][nx] == b'.' && steps[ny][nx] == u64::MAX
                    {
                        steps[ny][nx] = steps[y][x] + 1;
                        queue.push_back((nx, ny));
                    }
                }
            }
            for (to, &(x, y)) in doors.iter().enumerate() {
                distance[from][to] = steps[y][x];
            }
        }
        Summary { distance }
    }

    /// A block filled with smaller blocks: a shortest-path search from each of its doors,
    /// where a step is either crossing a child block (door to door, using its summary) or
    /// stepping through a doorway into the neighbouring child (1 step).
    fn of_block(names: &[Vec<usize>], children: &[Summary]) -> Summary {
        let block = Block {
            names,
            children,
            size: names.len(),
        };
        let mid = block.size / 2;
        let last = block.size - 1;
        // The middle child on each side, through its outward door.
        let doors = [
            (mid, 0, NORTH),
            (last, mid, EAST),
            (mid, last, SOUTH),
            (0, mid, WEST),
        ];
        block.check_dead_ends(&doors);

        let mut distance = [[u64::MAX; 4]; 4];
        for (from, &start) in doors.iter().enumerate() {
            let steps = block.shortest_from(start);
            for (to, &door) in doors.iter().enumerate() {
                distance[from][to] = steps[block.index(door)];
            }
        }
        Summary { distance }
    }
}

/// A door of one child block, `(x, y, door)` in the parent's grid of children.
type Door = (usize, usize, usize);

/// The children of one block, for searching.
struct Block<'a> {
    names: &'a [Vec<usize>],
    children: &'a [Summary],
    size: usize,
}

impl Block<'_> {
    fn index(&self, (x, y, door): Door) -> usize {
        (y * self.size + x) * 4 + door
    }

    /// The doors one move away from `(x, y, door)`, and the steps each takes.
    fn moves(&self, (x, y, door): Door) -> impl Iterator<Item = (Door, u64)> + '_ {
        // Across this child to another of its doors.
        let across = self.children[self.names[y][x]].distance[door];
        let inside = (0..4).filter(move |&other| other != door && across[other] != u64::MAX);
        let inside = inside.map(move |other| ((x, y, other), across[other]));
        // Through the doorway into the neighbouring child, if it's inside this block.
        let (dx, dy) = STEPS[door];
        let (nx, ny) = (
            x.wrapping_add_signed(dx as isize),
            y.wrapping_add_signed(dy as isize),
        );
        let through = (nx < self.size && ny < self.size).then_some(((nx, ny, facing(door)), 1));
        inside.chain(through)
    }

    /// Dijkstra over the children's doors.
    fn shortest_from(&self, start: Door) -> Vec<u64> {
        let mut steps = vec![u64::MAX; self.size * self.size * 4];
        steps[self.index(start)] = 0;
        let mut todo = BinaryHeap::from([Reverse((0, start))]);
        while let Some(Reverse((so_far, door))) = todo.pop() {
            if so_far > steps[self.index(door)] {
                continue;
            }
            for (next, cost) in self.moves(door) {
                let i = self.index(next);
                if so_far + cost < steps[i] {
                    steps[i] = so_far + cost;
                    todo.push(Reverse((so_far + cost, next)));
                }
            }
        }
        steps
    }

    /// Checks that a door on the block's edge other than the middle four can't reach any
    /// other edge door, so a path that goes in there can only come back out the same way.
    fn check_dead_ends(&self, middle: &[Door; 4]) {
        let last = self.size - 1;
        let edge: Vec<Door> = (0..self.size)
            .flat_map(|i| {
                [
                    (i, 0, NORTH),
                    (last, i, EAST),
                    (i, last, SOUTH),
                    (0, i, WEST),
                ]
            })
            .collect();
        // Group the children's doors into connected parts, and count the edge doors in each.
        let mut part = vec![usize::MAX; self.size * self.size * 4];
        let mut edge_doors = Vec::new();
        for &start in &edge {
            if part[self.index(start)] != usize::MAX {
                continue;
            }
            let id = edge_doors.len();
            edge_doors.push(0);
            part[self.index(start)] = id;
            let mut stack = vec![start];
            while let Some(door) = stack.pop() {
                for (next, _) in self.moves(door) {
                    if part[self.index(next)] == usize::MAX {
                        part[self.index(next)] = id;
                        stack.push(next);
                    }
                }
            }
        }
        for &door in &edge {
            edge_doors[part[self.index(door)]] += 1;
        }
        for &door in edge.iter().filter(|door| !middle.contains(door)) {
            assert_eq!(
                edge_doors[part[self.index(door)]],
                1,
                "an off-middle door leads somewhere: {door:?}"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 19472200);
    }

    /// The puzzle's 25×25 map, with no recursive expansion: room `T` at level 1.
    #[test]
    fn one_level() {
        assert_eq!(crossing(&parse(EXAMPLE), 1), 40);
    }

    #[test]
    #[ignore = "fill in the expected example answer"]
    fn part2_example() {
        assert_eq!(part2(&parse(EXAMPLE)), 0);
    }
}
