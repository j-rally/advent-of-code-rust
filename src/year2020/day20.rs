//! # Day 20: Jurassic Jigsaw
//!
//! Every edge value (in both directions) is counted across all tiles; corners are the tiles
//! with two unmatched edges. Part 2 places a corner top-left, greedily fills the grid by
//! matching edges, strips borders, and searches all 8 image orientations for sea monsters.
use rustc_hash::FxHashMap;

type Grid = Vec<Vec<bool>>;

struct Tile {
    id: u64,
    orientations: Vec<Grid>,
}

fn rotate(g: &Grid) -> Grid {
    let n = g.len();
    (0..n)
        .map(|r| (0..n).map(|c| g[n - 1 - c][r]).collect())
        .collect()
}

fn orientations(g: &Grid) -> Vec<Grid> {
    let mut result = Vec::with_capacity(8);
    let mut cur = g.clone();
    for _ in 0..4 {
        let flipped: Grid = cur
            .iter()
            .map(|row| row.iter().rev().copied().collect())
            .collect();
        result.push(cur.clone());
        result.push(flipped);
        cur = rotate(&cur);
    }
    result
}

fn bits<I: Iterator<Item = bool>>(it: I) -> u16 {
    it.fold(0, |acc, b| acc << 1 | u16::from(b))
}

fn top(g: &Grid) -> u16 {
    bits(g[0].iter().copied())
}

fn bottom(g: &Grid) -> u16 {
    bits(g[g.len() - 1].iter().copied())
}

fn left(g: &Grid) -> u16 {
    bits(g.iter().map(|row| row[0]))
}

fn right(g: &Grid) -> u16 {
    bits(g.iter().map(|row| row[row.len() - 1]))
}

fn read_input(input: &str) -> Vec<Tile> {
    input
        .replace("\r\n", "\n")
        .trim()
        .split("\n\n")
        .map(|block| {
            let mut lines = block.lines();
            let header = lines.next().unwrap();
            let id = header
                .trim_start_matches("Tile ")
                .trim_end_matches(':')
                .parse()
                .unwrap();
            let grid: Grid = lines
                .map(|l| l.trim().bytes().map(|b| b == b'#').collect())
                .collect();
            Tile {
                id,
                orientations: orientations(&grid),
            }
        })
        .collect()
}

/// How many tiles carry each edge value; each tile contributes each edge once per direction.
fn edge_counts(tiles: &[Tile]) -> FxHashMap<u16, usize> {
    let mut counts = FxHashMap::default();
    for t in tiles {
        for o in &t.orientations {
            *counts.entry(top(o)).or_insert(0) += 1;
        }
    }
    counts
}

fn unmatched(tile: &Tile, counts: &FxHashMap<u16, usize>) -> usize {
    let g = &tile.orientations[0];
    [top(g), bottom(g), left(g), right(g)]
        .iter()
        .filter(|e| counts[e] == 1)
        .count()
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> impl std::fmt::Display + use<> {
    let tiles = read_input(input);
    let counts = edge_counts(&tiles);
    tiles
        .iter()
        .filter(|t| unmatched(t, &counts) == 2)
        .map(|t| t.id)
        .product::<u64>()
}

fn assemble(tiles: &[Tile]) -> Grid {
    let counts = edge_counts(tiles);
    let n = (tiles.len() as f64).sqrt().round() as usize;
    let mut used = vec![false; tiles.len()];
    let mut placed: Vec<&Grid> = Vec::with_capacity(tiles.len());

    let corner = tiles
        .iter()
        .position(|t| unmatched(t, &counts) == 2)
        .unwrap();
    used[corner] = true;
    placed.push(
        tiles[corner]
            .orientations
            .iter()
            .find(|o| counts[&top(o)] == 1 && counts[&left(o)] == 1)
            .unwrap(),
    );

    for pos in 1..n * n {
        let (r, c) = (pos / n, pos % n);
        let want_left = (c > 0).then(|| right(placed[pos - 1]));
        let want_top = (r > 0).then(|| bottom(placed[pos - n]));
        let (index, grid) = tiles
            .iter()
            .enumerate()
            .filter(|&(i, _)| !used[i])
            .flat_map(|(i, t)| t.orientations.iter().map(move |o| (i, o)))
            .find(|(_, o)| {
                want_left.is_none_or(|e| left(o) == e) && want_top.is_none_or(|e| top(o) == e)
            })
            .unwrap();
        used[index] = true;
        placed.push(grid);
    }

    let inner = placed[0].len() - 2;
    let mut image = vec![vec![false; n * inner]; n * inner];
    for (pos, g) in placed.iter().enumerate() {
        let (r, c) = (pos / n, pos % n);
        for i in 0..inner {
            for j in 0..inner {
                image[r * inner + i][c * inner + j] = g[i + 1][j + 1];
            }
        }
    }
    image
}

const MONSTER: [&str; 3] = [
    "                  # ",
    "#    ##    ##    ###",
    " #  #  #  #  #  #   ",
];

pub fn part2(input: &str) -> impl std::fmt::Display + use<> {
    let tiles = read_input(input);
    let image = assemble(&tiles);
    let monster: Vec<(usize, usize)> = MONSTER
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.bytes()
                .enumerate()
                .filter(|&(_, b)| b == b'#')
                .map(move |(x, _)| (y, x))
        })
        .collect();
    let (mh, mw) = (MONSTER.len(), MONSTER[0].len());
    let total = image.iter().flatten().filter(|&&b| b).count();

    for img in orientations(&image) {
        let size = img.len();
        let mut marked = vec![vec![false; size]; size];
        let mut found = false;
        for y in 0..=size - mh {
            for x in 0..=size - mw {
                if monster.iter().all(|&(dy, dx)| img[y + dy][x + dx]) {
                    found = true;
                    for &(dy, dx) in &monster {
                        marked[y + dy][x + dx] = true;
                    }
                }
            }
        }
        if found {
            return total - marked.iter().flatten().filter(|&&b| b).count();
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "Tile 2311:
..##.#..#.
##..#.....
#...##..#.
####.#...#
##.##.###.
##...#.###
.#.#.#..##
..#....#..
###...#.#.
..###..###

Tile 1951:
#.##...##.
#.####...#
.....#..##
#...######
.##.#....#
.###.#####
###.##.##.
.###....#.
..#.#..#.#
#...##.#..

Tile 1171:
####...##.
#..##.#..#
##.#..#.#.
.###.####.
..###.####
.##....##.
.#...####.
#.##.####.
####..#...
.....##...

Tile 1427:
###.##.#..
.#..#.##..
.#.##.#..#
#.#.#.##.#
....#...##
...##..##.
...#.#####
.#.####.#.
..#..###.#
..##.#..#.

Tile 1489:
##.#.#....
..##...#..
.##..##...
..#...#...
#####...#.
#..#.#.#.#
...#.#.#..
##.#...##.
..##.##.##
###.##.#..

Tile 2473:
#....####.
#..#.##...
#.##..#...
######.#.#
.#...#.#.#
.#########
.###.#..#.
########.#
##...##.#.
..###.#.#.

Tile 2971:
..#.#....#
#...###...
#.#.###...
##.##..#..
.#####..##
.#..####.#
#..#.#..#.
..####.###
..#.#.###.
...#.#.#.#

Tile 2729:
...#.#.#.#
####.#....
..#.#.....
....#..#.#
.##..##.#.
.#.####...
####.#.#..
##.####...
##..#.##..
#.##...##.

Tile 3079:
#.#.#####.
.#..######
..#.......
######....
####.#..#.
.#...#.##.
#.#####.##
..#.###...
..#.......
..#.###...
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE).to_string(), "20899048083289");
        assert_eq!(part2(EXAMPLE).to_string(), "273");
        assert_eq!(part2(&EXAMPLE.replace('\n', "\r\n")).to_string(), "273");
    }
}
