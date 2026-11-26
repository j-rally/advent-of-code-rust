//! # Day 22: Monkey Map
//!
//! Part 1 wraps around the flat map. Part 2 folds any cube net generically: a BFS
//! over the net assigns each face 3D right/down/normal vectors, and leaving a face
//! across an edge lands on the face whose normal points that way.

type V3 = [i32; 3];

fn neg(v: V3) -> V3 {
    [-v[0], -v[1], -v[2]]
}

struct Map {
    grid: Vec<Vec<u8>>,
    path: String,
}

fn read_input(input: &str) -> Map {
    let lines: Vec<&str> = input.lines().map(|l| l.trim_end_matches('\r')).collect();
    let split = lines.iter().position(|l| l.trim().is_empty()).unwrap();
    let width = lines[..split].iter().map(|l| l.len()).max().unwrap();
    let grid = lines[..split]
        .iter()
        .map(|l| {
            let mut row = l.as_bytes().to_vec();
            row.resize(width, b' ');
            row
        })
        .collect();
    let path = lines[split + 1..].iter().map(|l| l.trim()).collect();
    Map { grid, path }
}

enum Step {
    Move(usize),
    Left,
    Right,
}

fn steps(path: &str) -> Vec<Step> {
    let mut out = Vec::new();
    let mut n = 0;
    let mut has_num = false;
    for c in path.bytes() {
        if c.is_ascii_digit() {
            n = n * 10 + (c - b'0') as usize;
            has_num = true;
        } else {
            if has_num {
                out.push(Step::Move(n));
            }
            n = 0;
            has_num = false;
            out.push(if c == b'L' { Step::Left } else { Step::Right });
        }
    }
    if has_num {
        out.push(Step::Move(n));
    }
    out
}

const DIRS: [(i32, i32); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

/// `wrap(r, c, dir)` gives the position and facing after stepping off the map.
fn walk(map: &Map, wrap: impl Fn(i32, i32, usize) -> (i32, i32, usize)) -> i32 {
    let g = &map.grid;
    let tile = |r: i32, c: i32| {
        if r < 0 || c < 0 || r as usize >= g.len() || c as usize >= g[0].len() {
            b' '
        } else {
            g[r as usize][c as usize]
        }
    };
    let (mut r, mut c, mut d) = (
        0,
        g[0].iter().position(|&t| t == b'.').unwrap() as i32,
        0usize,
    );
    for step in steps(&map.path) {
        match step {
            Step::Left => d = (d + 3) % 4,
            Step::Right => d = (d + 1) % 4,
            Step::Move(n) => {
                for _ in 0..n {
                    let (mut nr, mut nc, mut nd) = (r + DIRS[d].0, c + DIRS[d].1, d);
                    if tile(nr, nc) == b' ' {
                        (nr, nc, nd) = wrap(r, c, d);
                    }
                    if tile(nr, nc) == b'#' {
                        break;
                    }
                    (r, c, d) = (nr, nc, nd);
                }
            }
        }
    }
    1000 * (r + 1) + 4 * (c + 1) + d as i32
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let map = read_input(input);
    let g = &map.grid;
    let wrap = |r: i32, c: i32, d: usize| {
        let (dr, dc) = DIRS[d];
        let (mut r, mut c) = (r, c);
        loop {
            let (pr, pc) = (r - dr, c - dc);
            if pr < 0 || pc < 0 || pr as usize >= g.len() || pc as usize >= g[0].len() {
                break;
            }
            if g[pr as usize][pc as usize] == b' ' {
                break;
            }
            (r, c) = (pr, pc);
        }
        (r, c, d)
    };
    walk(&map, wrap)
}

#[derive(Clone, Copy)]
struct Face {
    right: V3,
    down: V3,
    normal: V3,
}

fn cube(input: &str) -> i32 {
    let map = read_input(input);
    let g = &map.grid;
    let tiles = g.iter().flatten().filter(|&&t| t != b' ').count();
    let n = ((tiles / 6) as f64).sqrt().round() as i32;
    let (fh, fw) = (g.len() as i32 / n, g[0].len() as i32 / n);
    let is_face = |fr: i32, fc: i32| {
        fr >= 0 && fc >= 0 && fr < fh && fc < fw && g[(fr * n) as usize][(fc * n) as usize] != b' '
    };
    let mut faces: Vec<Vec<Option<Face>>> = vec![vec![None; fw as usize]; fh as usize];
    let start_fc = (0..fw).find(|&fc| is_face(0, fc)).unwrap();
    faces[0][start_fc as usize] = Some(Face {
        right: [1, 0, 0],
        down: [0, 1, 0],
        normal: [0, 0, 1],
    });
    let mut stack = vec![(0, start_fc)];
    while let Some((fr, fc)) = stack.pop() {
        let f = faces[fr as usize][fc as usize].unwrap();
        let next = [
            (
                0,
                1,
                Face {
                    right: neg(f.normal),
                    down: f.down,
                    normal: f.right,
                },
            ),
            (
                1,
                0,
                Face {
                    right: f.right,
                    down: neg(f.normal),
                    normal: f.down,
                },
            ),
            (
                0,
                -1,
                Face {
                    right: f.normal,
                    down: f.down,
                    normal: neg(f.right),
                },
            ),
            (
                -1,
                0,
                Face {
                    right: f.right,
                    down: f.normal,
                    normal: neg(f.down),
                },
            ),
        ];
        for (dr, dc, face) in next {
            let (nr, nc) = (fr + dr, fc + dc);
            if is_face(nr, nc) && faces[nr as usize][nc as usize].is_none() {
                faces[nr as usize][nc as usize] = Some(face);
                stack.push((nr, nc));
            }
        }
    }
    let all: Vec<(i32, i32, Face)> = (0..fh)
        .flat_map(|fr| (0..fw).map(move |fc| (fr, fc)))
        .filter_map(|(fr, fc)| faces[fr as usize][fc as usize].map(|f| (fr, fc, f)))
        .collect();

    let wrap = |r: i32, c: i32, d: usize| {
        let (fr, fc) = (r / n, c / n);
        let (lr, lc) = (r % n, c % n);
        let f = faces[fr as usize][fc as usize].unwrap();
        let (exit, edge, k) = match d {
            0 => (f.right, f.down, lr),
            1 => (f.down, f.right, lc),
            2 => (neg(f.right), f.down, lr),
            _ => (neg(f.down), f.right, lc),
        };
        let &(gr, gc, gf) = all.iter().find(|(_, _, g)| g.normal == exit).unwrap();
        let travel = neg(f.normal);
        let along = |v: V3| if v == edge { k } else { n - 1 - k };
        let (nd, lr, lc) = if gf.right == travel {
            (0, along(gf.down), 0)
        } else if gf.down == travel {
            (1, 0, along(gf.right))
        } else if neg(gf.right) == travel {
            (2, along(gf.down), n - 1)
        } else {
            (3, n - 1, along(gf.right))
        };
        (gr * n + lr, gc * n + lc, nd)
    };
    walk(&map, wrap)
}

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    cube(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "        ...#
        .#..
        #...
        ....
...#.......#
........#...
..#....#....
..........#.
        ...#....
        .....#..
        .#......
        ......#.

10R5L5R10L4R5L5
";

    #[test]
    fn example() {
        assert_eq!(part1(EXAMPLE).to_string(), "6032");
        assert_eq!(part2(EXAMPLE).to_string(), "5031");
    }
}
