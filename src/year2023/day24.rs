//! # Day 24: Never Tell Me The Odds
//!
//! Part 1 intersects every pair of 2D paths in floating point. Part 2 narrows each rock velocity
//! axis using hailstones that share a velocity, then solves for the start position exactly.
#[derive(Clone, Copy)]
pub struct Hailstone {
    px: i64,
    py: i64,
    pz: i64,
    vx: i64,
    vy: i64,
    vz: i64,
}

pub fn parse(input: &str) -> Vec<Hailstone> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let (pos, vel) = line.split_once('@').unwrap();
            let pos_parts: Vec<i64> = pos
                .split(',')
                .map(|s| s.trim().parse().unwrap())
                .collect();
            let vel_parts: Vec<i64> = vel
                .split(',')
                .map(|s| s.trim().parse().unwrap())
                .collect();

            Hailstone {
                px: pos_parts[0],
                py: pos_parts[1],
                pz: pos_parts[2],
                vx: vel_parts[0],
                vy: vel_parts[1],
                vz: vel_parts[2],
            }
        })
        .collect()
}

fn check_intersection(h1: &Hailstone, h2: &Hailstone, min: f64, max: f64) -> bool {
    // Convert to f64 for intersection calculation
    let px1 = h1.px as f64;
    let py1 = h1.py as f64;
    let vx1 = h1.vx as f64;
    let vy1 = h1.vy as f64;

    let px2 = h2.px as f64;
    let py2 = h2.py as f64;
    let vx2 = h2.vx as f64;
    let vy2 = h2.vy as f64;

    // Calculate denominator (cross product of velocity vectors)
    let denom = vx1 * vy2 - vy1 * vx2;

    // Lines are parallel if denominator is 0
    if denom.abs() < 1e-10 {
        return false;
    }

    // Calculate difference in starting positions
    let dx = px2 - px1;
    let dy = py2 - py1;

    // Calculate time parameters for both hailstones
    let t1 = (dx * vy2 - dy * vx2) / denom;
    let t2 = (dx * vy1 - dy * vx1) / denom;

    // Check if intersection is in the future for both hailstones
    if t1 < 0.0 || t2 < 0.0 {
        return false;
    }

    // Calculate intersection point
    let x = px1 + vx1 * t1;
    let y = py1 + vy1 * t1;

    // Check if within bounds
    x >= min && x <= max && y >= min && y <= max
}

pub fn part1(hailstones: &[Hailstone]) -> u32 {
    part1_with_bounds(hailstones, 200000000000000.0, 400000000000000.0)
}

fn part1_with_bounds(hailstones: &[Hailstone], min: f64, max: f64) -> u32 {
    let mut count = 0;

    // Check all pairs of hailstones
    for i in 0..hailstones.len() {
        for j in i + 1..hailstones.len() {
            if check_intersection(&hailstones[i], &hailstones[j], min, max) {
                count += 1;
            }
        }
    }

    count
}

/// Part 2: find integer rock velocity components first. For any two hailstones with the same
/// velocity on an axis, the rock's velocity on that axis minus theirs must divide the distance
/// between them, which narrows each axis to a handful of candidates. For each candidate velocity,
/// work in the rock's frame of reference where every hailstone must pass through the rock's
/// starting point, and verify that exactly with integer arithmetic.
pub fn part2(hail: &[Hailstone]) -> i64 {
    let get = |h: &Hailstone, axis: usize| -> (i128, i128) {
        match axis {
            0 => (h.px as i128, h.vx as i128),
            1 => (h.py as i128, h.vy as i128),
            _ => (h.pz as i128, h.vz as i128),
        }
    };

    let candidates = |axis: usize| -> Vec<i128> {
        (-1000..=1000)
            .filter(|&v| {
                hail.iter().enumerate().all(|(i, a)| {
                    hail[i + 1..].iter().all(|b| {
                        let ((pa, va), (pb, vb)) = (get(a, axis), get(b, axis));
                        if va != vb || v == va {
                            return true;
                        }
                        (pb - pa) % (v - va) == 0
                    })
                })
            })
            .collect()
    };

    let (cx, cy, cz) = (candidates(0), candidates(1), candidates(2));
    let (a, b) = (&hail[0], &hail[1]);

    for &vx in &cx {
        for &vy in &cy {
            // Relative velocities of hailstones a and b in the rock frame.
            let (ax, ay) = ((a.vx as i128) - vx, (a.vy as i128) - vy);
            let (bx, by) = ((b.vx as i128) - vx, (b.vy as i128) - vy);
            let cross = ax * by - ay * bx;
            if cross == 0 {
                continue;
            }
            let (dx, dy) = ((b.px - a.px) as i128, (b.py - a.py) as i128);
            let num = dx * by - dy * bx;
            if num % cross != 0 {
                continue;
            }
            let t = num / cross;
            if t < 0 {
                continue;
            }
            let x = a.px as i128 + ax * t;
            let y = a.py as i128 + ay * t;

            for &vz in &cz {
                let z = a.pz as i128 + ((a.vz as i128) - vz) * t;
                let rock = [(x, vx), (y, vy), (z, vz)];
                if hail.iter().all(|h| hits(h, &rock, &get)) {
                    return (x + y + z) as i64;
                }
            }
        }
    }
    unreachable!("no rock trajectory found")
}

/// Does the rock (position, velocity per axis) collide with hailstone `h` at a single
/// non-negative integer time?
fn hits(
    h: &Hailstone,
    rock: &[(i128, i128); 3],
    get: &impl Fn(&Hailstone, usize) -> (i128, i128),
) -> bool {
    let mut time: Option<i128> = None;
    for (axis, &(rp, rv)) in rock.iter().enumerate() {
        let (hp, hv) = get(h, axis);
        let (dp, dv) = (hp - rp, rv - hv);
        if dv == 0 {
            if dp != 0 {
                return false;
            }
            continue;
        }
        if dp % dv != 0 || dp / dv < 0 {
            return false;
        }
        match time {
            Some(t) if t != dp / dv => return false,
            _ => time = Some(dp / dv),
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "19, 13, 30 @ -2,  1, -2
18, 19, 22 @ -1, -1, -2
20, 25, 34 @ -2, -2, -4
12, 31, 28 @ -1, -2, -1
20, 19, 15 @  1, -5, -3
";

    #[test]
    fn test_part1() {
        assert_eq!(part1_with_bounds(&parse(EXAMPLE), 7.0, 27.0), 2);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(&parse(EXAMPLE)), 47);
    }
}
