//! # Day 9: Peaceful Parlor
//!
//! Every tile keeps a list of shapes it could still be: one for an undamaged trace, all six for
//! a damaged one, none for an obstruction. Two neighbouring tiles must agree on whether they
//! connect, and edges and obstructions never connect. So a shape is crossed off when some
//! neighbour has no shape left that agrees with it. Crossing shapes off can leave a neighbour's
//! shapes without a partner, so the whole board is checked again until nothing changes. Tiles
//! left with one shape are known.

use crate::util::grid::Grid;
use crate::util::point::{DOWN, LEFT, Point, RIGHT, UP};

/// The sides of a tile, as bits so a shape's connections fit in one number.
const N: u8 = 1;
const E: u8 = 2;
const S: u8 = 4;
const W: u8 = 8;

/// Each side: the step to the neighbour there, the side itself, and the neighbour's side that
/// faces back.
const SIDES: [(Point, u8, u8); 4] = [(UP, N, S), (RIGHT, E, W), (DOWN, S, N), (LEFT, W, E)];

/// A trace shape: how it's drawn, which sides it connects on, and its base print time.
struct Shape {
    symbol: u8,
    sides: u8,
    time: u64,
}

impl Shape {
    fn connects(&self, side: u8) -> bool {
        self.sides & side != 0
    }
}

const SHAPES: [Shape; 6] = [
    Shape {
        symbol: b'|',
        sides: N | S,
        time: 2,
    },
    Shape {
        symbol: b'-',
        sides: E | W,
        time: 3,
    },
    Shape {
        symbol: b'F',
        sides: E | S,
        time: 5,
    },
    Shape {
        symbol: b'7',
        sides: S | W,
        time: 7,
    },
    Shape {
        symbol: b'L',
        sides: N | E,
        time: 11,
    },
    Shape {
        symbol: b'J',
        sides: N | W,
        time: 13,
    },
];

/// The shapes a tile could still be: bit `i` set means [`SHAPES`]`[i]` is still possible.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Options(u8);

impl Options {
    const NONE: Options = Options(0);
    const ALL: Options = Options(0b11_1111);

    fn from_tile(tile: u8) -> Options {
        match tile {
            b'#' => Options::NONE,
            b'.' => Options::ALL,
            _ => Options(1 << SHAPES.iter().position(|s| s.symbol == tile).unwrap()),
        }
    }

    fn shapes(self) -> impl Iterator<Item = &'static Shape> {
        SHAPES
            .iter()
            .enumerate()
            .filter(move |&(i, _)| self.0 & (1 << i) != 0)
            .map(|(_, s)| s)
    }

    /// The shape, if exactly one is left.
    fn known(self) -> Option<&'static Shape> {
        let mut shapes = self.shapes();
        shapes.next().filter(|_| shapes.next().is_none())
    }

    /// Only the shapes for which `keep` is true.
    fn filter(self, keep: impl Fn(&Shape) -> bool) -> Options {
        let bits = SHAPES
            .iter()
            .enumerate()
            .filter(|&(i, s)| self.0 & (1 << i) != 0 && keep(s));
        Options(bits.fold(0, |acc, (i, _)| acc | 1 << i))
    }
}

pub fn parse(input: &str) -> Grid<u8> {
    Grid::parse(input)
}

/// Total print time of every trace whose shape is known, given or deduced. A tile's time is its
/// shape's base time times `1 + row + 1000 * column`.
pub fn part1(board: &Grid<u8>) -> u64 {
    deduce(board)
        .enumerate()
        .filter_map(|(p, options)| options.known().map(|shape| (p, shape)))
        .map(|(p, shape)| shape.time * (1 + p.y as u64 + 1000 * p.x as u64))
        .sum()
}

/// Total print time once every damaged trace is filled in so that all the traces form one
/// closed loop. See [`Circuit`].
pub fn part2(board: &Grid<u8>) -> u64 {
    let mut circuit = Circuit::new(board);
    circuit.solve();
    board
        .points()
        .filter_map(|p| circuit.shape(p).map(|shape| (p, shape)))
        .map(|(p, shape)| shape.time * (1 + p.y as u64 + 1000 * p.x as u64))
        .sum()
}

/// The shapes each tile could still be, once every tile agrees with all its neighbours.
fn deduce(board: &Grid<u8>) -> Grid<Options> {
    let mut options = board.map(|&tile| Options::from_tile(tile));
    // Check every tile, and when one loses shapes, check its neighbours again: they may have
    // lost their partner.
    let mut todo: Vec<Point> = board.points().collect();
    while let Some(p) = todo.pop() {
        let narrowed = narrow(&options, p);
        if narrowed != options[p] {
            options[p] = narrowed;
            todo.extend(
                SIDES
                    .iter()
                    .map(|&(step, _, _)| p + step)
                    .filter(|&q| options.contains(q)),
            );
        }
    }
    options
}

/// Whether two neighbouring tiles are wired together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Link {
    Unknown,
    On,
    Off,
}

/// Part 2 reasons about the links between neighbouring tiles rather than tile shapes. Two
/// rules settle every link on the board:
///
/// - **Two links each.** Every trace has exactly two links on. Once two are on, its others are
///   off; once only two could still be on, both are.
/// - **No early loops.** If two neighbours are already joined by a chain of links that are on,
///   linking them directly would close a loop. That's only allowed if the loop would include
///   every trace, so otherwise the link is off. Which tiles are already joined is tracked with
///   union–find.
struct Circuit<'a> {
    board: &'a Grid<u8>,
    /// For each tile, its link on each side, in [`SIDES`] order. A link is stored on both of its
    /// tiles, and they're always set together.
    links: Grid<[Link; 4]>,
    /// Union–find over tiles (by index) joined by links that are on.
    parent: Vec<usize>,
    size: Vec<usize>,
    traces: usize,
}

impl<'a> Circuit<'a> {
    fn new(board: &'a Grid<u8>) -> Self {
        let mut circuit = Circuit {
            board,
            links: board.same_size_with([Link::Unknown; 4]),
            parent: (0..board.cells.len()).collect(),
            size: vec![1; board.cells.len()],
            traces: board.cells.iter().filter(|&&tile| tile != b'#').count(),
        };
        for p in board.points().filter(|&p| board[p] != b'#') {
            let shape = Options::from_tile(board[p]).known();
            for (i, &(step, side, _)) in SIDES.iter().enumerate() {
                if !circuit.is_trace(p + step) {
                    circuit.set(p, i, Link::Off);
                } else if let Some(shape) = shape {
                    let link = if shape.connects(side) {
                        Link::On
                    } else {
                        Link::Off
                    };
                    circuit.set(p, i, link);
                }
            }
        }
        circuit
    }

    fn is_trace(&self, p: Point) -> bool {
        self.board.get(p).is_some_and(|&tile| tile != b'#')
    }

    /// Applies both rules to every trace until a pass changes nothing.
    fn solve(&mut self) {
        let traces: Vec<Point> = self.board.points().filter(|&p| self.is_trace(p)).collect();
        let mut changed = true;
        while changed {
            changed = false;
            for &p in &traces {
                let links = self.links[p];
                let on = links.iter().filter(|&&l| l == Link::On).count();
                let unknown = links.iter().filter(|&&l| l == Link::Unknown).count();
                for i in (0..4).filter(|&i| links[i] == Link::Unknown) {
                    let link = if on == 2 {
                        Link::Off
                    } else if on + unknown == 2 {
                        Link::On
                    } else if self.closes_early(p, p + SIDES[i].0) {
                        Link::Off
                    } else {
                        continue;
                    };
                    self.set(p, i, link);
                    changed = true;
                }
            }
        }
    }

    /// Whether linking `a` and `b` would close a loop that leaves some trace out.
    fn closes_early(&mut self, a: Point, b: Point) -> bool {
        let (a, b) = (
            self.find(self.board.index_of(a)),
            self.find(self.board.index_of(b)),
        );
        a == b && self.size[a] < self.traces
    }

    /// Sets the link on side `i` of `p`, and the same link seen from the neighbour.
    fn set(&mut self, p: Point, i: usize, link: Link) {
        let (step, _, _) = SIDES[i];
        self.links[p][i] = link;
        if let Some(theirs) = self.links.get_mut(p + step) {
            theirs[(i + 2) % 4] = link;
        }
        if link == Link::On {
            let (a, b) = (
                self.find(self.board.index_of(p)),
                self.find(self.board.index_of(p + step)),
            );
            if a != b {
                self.parent[a] = b;
                self.size[b] += self.size[a];
            }
        }
    }

    fn find(&mut self, mut i: usize) -> usize {
        while self.parent[i] != i {
            self.parent[i] = self.parent[self.parent[i]];
            i = self.parent[i];
        }
        i
    }

    /// The shape at `p`, if exactly two of its links are on.
    fn shape(&self, p: Point) -> Option<&'static Shape> {
        let sides = SIDES
            .iter()
            .zip(self.links[p])
            .filter(|&(_, link)| link == Link::On)
            .fold(0, |acc, (&(_, side, _), _)| acc | side);
        SHAPES.iter().find(|shape| shape.sides == sides)
    }
}

/// The shapes at `p` that every neighbour can still agree with: for each side, a neighbour
/// that connects back if the shape connects there, and one that doesn't if it doesn't.
fn narrow(options: &Grid<Options>, p: Point) -> Options {
    options[p].filter(|shape| {
        SIDES.iter().all(|&(step, side, facing)| {
            if shape.connects(side) {
                can_connect(options, p + step, facing)
            } else {
                can_avoid(options, p + step, facing)
            }
        })
    })
}

/// Whether the tile at `p` could still connect on `side`. Off the board and obstructions can't.
fn can_connect(options: &Grid<Options>, p: Point, side: u8) -> bool {
    options
        .get(p)
        .is_some_and(|o| o.shapes().any(|s| s.connects(side)))
}

/// Whether the tile at `p` could still not connect on `side`. Off the board and obstructions
/// never connect, so they always can.
fn can_avoid(options: &Grid<Options>, p: Point, side: u8) -> bool {
    match options.get(p) {
        Some(&o) if o != Options::NONE => o.shapes().any(|s| !s.connects(side)),
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"...#..
......
F...F.
L..7..
......
...#..
"#;

    const SMALL: &str = "F-7\n|#|\nL-J\n";

    const LARGER: &str = r#"..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"#;

    #[test]
    fn part1_examples() {
        assert_eq!(part1(&parse(EXAMPLE)), 290521);
        assert_eq!(part1(&parse(SMALL)), 50104);
        assert_eq!(part1(&parse(LARGER)), 1853455);
    }

    #[test]
    fn part2_examples() {
        assert_eq!(part2(&parse(EXAMPLE)), 662985);
        assert_eq!(part2(&parse(LARGER)), 2663193);
    }

    /// Draws the repaired board, with `.` for any tile the circuit couldn't settle.
    fn repaired(board: &str) -> String {
        let board = parse(board);
        let mut circuit = Circuit::new(&board);
        circuit.solve();
        let mut out = String::new();
        for y in 0..board.height {
            for x in 0..board.width {
                let p = Point::new(x, y);
                out.push(match circuit.shape(p) {
                    Some(shape) => shape.symbol as char,
                    None if board[p] == b'#' => '#',
                    None => '.',
                });
            }
            out.push('\n');
        }
        out
    }

    /// A 2×4 board of damaged traces could be two small loops (`F7F7` / `LJLJ`), but only one
    /// loop through everything counts, so the middle links must be off.
    #[test]
    fn no_early_loops() {
        assert_eq!(repaired("....\n....\n"), "F--7\nL--J\n");
    }

    /// The repaired boards the puzzle shows.
    #[test]
    fn repaired_boards() {
        assert_eq!(
            repaired(EXAMPLE),
            "F-7#F7\nL7|FJ|\nFJLJFJ\nL7F7L7\nFJ|L7|\nL-J#LJ\n"
        );
        assert_eq!(
            repaired(LARGER),
            "F7F-7F7F-7\n|||FJ||L7|\n||||FJL-J|\n|LJLJF---J\nL--7#L---7\nF--JF-7F7|\n|F7#L7||||\n|||F7|LJLJ\n|||||L---7\nLJLJL----J\n"
        );
    }

    /// The boards the puzzle shows after deducing, with `.` where a tile can't be pinned down.
    #[test]
    fn deduced_boards() {
        let draw = |board: &str| {
            let options = deduce(&parse(board));
            let mut out = String::new();
            for y in 0..options.height {
                for x in 0..options.width {
                    let tile = options[Point::new(x, y)];
                    out.push(match tile.known() {
                        Some(shape) => shape.symbol as char,
                        None if tile == Options::NONE => '#',
                        None => '.',
                    });
                }
                out.push('\n');
            }
            out
        };
        assert_eq!(
            draw(EXAMPLE),
            "F-7#F7\nL.....\nF..JF.\nL..7..\nF.....\nL-J#LJ\n"
        );
        assert_eq!(
            draw(LARGER),
            "F7F-.....7\n|||F..|L..\n..||FJL-..\n...LJF-..J\nL..7#L..-7\nF..JF-.F7|\n|F7#L..|||\n|||F...JLJ\n||||..---7\nLJLJL----J\n"
        );
    }
}
