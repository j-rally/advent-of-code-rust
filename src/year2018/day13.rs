//! # Day 13: Mine Cart Madness
//!
//! Straightforward tick simulation: carts move in reading order and a position-indexed
//! occupancy grid detects collisions as soon as a cart moves.

#[derive(Clone, Copy)]
struct Cart {
    pos: usize,
    dx: i32,
    dy: i32,
    turns: u8,
    alive: bool,
}

struct Track {
    grid: Vec<u8>,
    width: usize,
    carts: Vec<Cart>,
}

fn read_input(input: &str) -> Track {
    let lines: Vec<&str> = input
        .lines()
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.trim().is_empty())
        .collect();
    let width = lines.iter().map(|l| l.len()).max().unwrap();
    let mut grid = vec![b' '; width * lines.len()];
    let mut carts = Vec::new();
    for (y, line) in lines.iter().enumerate() {
        for (x, b) in line.bytes().enumerate() {
            let pos = y * width + x;
            let (tile, dir) = match b {
                b'^' => (b'|', Some((0, -1))),
                b'v' => (b'|', Some((0, 1))),
                b'<' => (b'-', Some((-1, 0))),
                b'>' => (b'-', Some((1, 0))),
                other => (other, None),
            };
            grid[pos] = tile;
            if let Some((dx, dy)) = dir {
                carts.push(Cart {
                    pos,
                    dx,
                    dy,
                    turns: 0,
                    alive: true,
                });
            }
        }
    }
    Track { grid, width, carts }
}

/// Runs the simulation, returning the first crash site and the last surviving cart.
fn simulate(input: &str, stop_at_first: bool) -> String {
    let Track {
        grid,
        width,
        mut carts,
    } = read_input(input);
    let mut occupied = vec![usize::MAX; grid.len()];
    for (i, c) in carts.iter().enumerate() {
        occupied[c.pos] = i;
    }
    let fmt = |pos: usize| format!("{},{}", pos % width, pos / width);
    loop {
        let mut order: Vec<usize> = (0..carts.len()).filter(|&i| carts[i].alive).collect();
        if order.len() <= 1 {
            return fmt(carts[order[0]].pos);
        }
        order.sort_unstable_by_key(|&i| carts[i].pos);
        for i in order {
            if !carts[i].alive {
                continue;
            }
            let cart = &mut carts[i];
            occupied[cart.pos] = usize::MAX;
            let next = (cart.pos as i64 + cart.dx as i64 + cart.dy as i64 * width as i64) as usize;
            cart.pos = next;
            let (dx, dy) = (cart.dx, cart.dy);
            (cart.dx, cart.dy) = match grid[next] {
                b'/' => (-dy, -dx),
                b'\\' => (dy, dx),
                b'+' => {
                    cart.turns = (cart.turns + 1) % 3;
                    match cart.turns {
                        1 => (dy, -dx),
                        2 => (dx, dy),
                        _ => (-dy, dx),
                    }
                }
                _ => (dx, dy),
            };
            let other = occupied[next];
            if other != usize::MAX {
                if stop_at_first {
                    return fmt(next);
                }
                carts[i].alive = false;
                carts[other].alive = false;
                occupied[next] = usize::MAX;
            } else {
                occupied[next] = i;
            }
        }
    }
}

/// Passes the raw input through; each part parses what it needs.
pub fn parse(input: &str) -> &str {
    input
}

pub fn part1(input: &str) -> String {
    simulate(input, true)
}

pub fn part2(input: &str) -> String {
    simulate(input, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = r"/->-\
|   |  /----\
| /-+--+-\  |
| | |  | v  |
\-+-/  \-+--/
  \------/
";

    const EXAMPLE2: &str = r"/>-<\
|   |
| /<+-\
| | | v
\>+</ |
  |   ^
  \<->/
";

    #[test]
    fn examples() {
        assert_eq!(part1(EXAMPLE1), "7,3");
        assert_eq!(part2(EXAMPLE2), "6,4");
    }
}
