//! # Day 6: Obscured Airfield
//!
//! The lights form a square grid. The corners are the only lights with exactly two connections,
//! so breadth-first searches from the corners give the middle light (part 1) and every light's
//! grid coordinates (part 2).

use crate::util::point::Point;
use rustc_hash::FxHashMap;
use std::collections::VecDeque;

/// One light and the lights it's wired to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Light {
    pub id: u32,
    /// Indices into the parsed `Vec<Light>`, not IDs, so the search can follow them directly.
    pub connections: Vec<usize>,
}

/// Each line is `id-other,other,…`. A connection is listed on only one of its two lights' lines,
/// so every one is added in both directions.
pub fn parse(input: &str) -> Vec<Light> {
    let mut lights: Vec<Light> = Vec::new();
    let mut index: FxHashMap<u32, usize> = FxHashMap::default();
    // The light's position in `lights`, adding it the first time its ID appears.
    let mut index_of = |id: u32, lights: &mut Vec<Light>| {
        *index.entry(id).or_insert_with(|| {
            lights.push(Light {
                id,
                connections: Vec::new(),
            });
            lights.len() - 1
        })
    };

    for line in input.lines().filter(|l| !l.is_empty()) {
        let (id, others) = line.split_once('-').unwrap();
        let a = index_of(id.parse().unwrap(), &mut lights);
        for other in others.split(',') {
            let b = index_of(other.parse().unwrap(), &mut lights);
            lights[a].connections.push(b);
            lights[b].connections.push(a);
        }
    }

    // In case a connection is listed on both of its lights' lines.
    for light in &mut lights {
        light.connections.sort_unstable();
        light.connections.dedup();
    }
    lights
}

/// The ID of the light in the middle of the grid: the one furthest from its nearest corner.
/// Searching from all four corners at once gives each light that nearest-corner distance.
pub fn part1(lights: &[Light]) -> u32 {
    let distance = distances(lights, &corners(lights));
    let middle = (0..lights.len()).max_by_key(|&i| distance[i]).unwrap();
    lights[middle].id
}

/// Where lights 1, 2 and 3 have to go to orient the grid.
const PLACEMENTS: [(u32, Point); 3] = [
    (1, Point::new(47, 30)),
    (2, Point::new(29, 59)),
    (3, Point::new(56, 35)),
];

/// The coordinates of light 2026 once the grid is oriented, as `x,y`.
pub fn part2(lights: &[Light]) -> String {
    let p = locate(lights, &PLACEMENTS, 2026);
    format!("{},{}", p.x, p.y)
}

/// The eight ways to lay a square grid down: four rotations, each optionally mirrored.
const ORIENTATIONS: [fn(Point) -> Point; 8] = [
    |p| Point::new(p.x, p.y),
    |p| Point::new(-p.y, p.x),
    |p| Point::new(-p.x, -p.y),
    |p| Point::new(p.y, -p.x),
    |p| Point::new(-p.x, p.y),
    |p| Point::new(p.y, p.x),
    |p| Point::new(p.x, -p.y),
    |p| Point::new(-p.y, -p.x),
];

/// Where light `id` ends up once the grid is turned and shifted so each light in `placements`
/// sits at its coordinates. Connected lights are 1 apart, so only the orientation and the shift
/// are unknown. For each orientation, the shift that puts the first light in place is tried, and
/// the right orientation is the one that also puts the others in place. Three lights are used
/// because two can't tell a layout from its mirror image.
fn locate(lights: &[Light], placements: &[(u32, Point)], id: u32) -> Point {
    let coordinates = grid_coordinates(lights);
    let at = |id: u32| coordinates[lights.iter().position(|l| l.id == id).unwrap()];

    for orient in ORIENTATIONS {
        let (first, target) = placements[0];
        let shift = target - orient(at(first));
        if placements
            .iter()
            .all(|&(id, target)| orient(at(id)) + shift == target)
        {
            return orient(at(id)) + shift;
        }
    }
    panic!("no orientation puts every light at its coordinates");
}

/// A position for every light (by index), with some corner `A` at `(0, 0)` and a corner `B`
/// along the same edge at `(side, 0)`. Which way round that is doesn't matter, because
/// [`locate`] tries every orientation.
///
/// With `x` across and `y` down, a light is `x + y` steps from `A` and `(side - x) + y` steps
/// from `B`. Subtracting the two gives `x`, and then `y` follows.
fn grid_coordinates(lights: &[Light]) -> Vec<Point> {
    let side = lights.len().isqrt() as i64 - 1;
    let corners = corners(lights);
    let a = corners[0];
    let from_a = distances(lights, &[a]);
    // The corner across the grid is 2 * side away; the two along A's edges are `side` away.
    let b = *corners.iter().find(|&&c| from_a[c] as i64 == side).unwrap();
    let from_b = distances(lights, &[b]);

    (0..lights.len())
        .map(|i| {
            let (to_a, to_b) = (from_a[i] as i64, from_b[i] as i64);
            let x = (to_a - to_b + side) / 2;
            Point::new(x, to_a - x)
        })
        .collect()
}

/// The corner lights, by index: the only ones with exactly two connections.
fn corners(lights: &[Light]) -> Vec<usize> {
    (0..lights.len())
        .filter(|&i| lights[i].connections.len() == 2)
        .collect()
}

/// Steps from each light (by index) to the nearest of `sources`. All the sources start in the
/// queue at distance 0, so the search spreads from them together and each light is reached first
/// from whichever source is closest.
fn distances(lights: &[Light], sources: &[usize]) -> Vec<u32> {
    let mut distance = vec![u32::MAX; lights.len()];
    let mut queue = VecDeque::new();
    for &i in sources {
        distance[i] = 0;
        queue.push_back(i);
    }

    while let Some(i) = queue.pop_front() {
        for &next in &lights[i].connections {
            if distance[next] == u32::MAX {
                distance[next] = distance[i] + 1;
                queue.push_back(next);
            }
        }
    }
    distance
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"#;

    #[test]
    fn part1_example() {
        assert_eq!(part1(&parse(EXAMPLE)), 6);
    }

    /// The puzzle's part 2 example: with 1, 2 and 3 placed like this, 7 lands on `12,22`.
    #[test]
    fn locate_example() {
        let placements = [
            (1, Point::new(11, 20)),
            (2, Point::new(10, 22)),
            (3, Point::new(12, 20)),
        ];
        let lights = parse(EXAMPLE);
        assert_eq!(locate(&lights, &placements, 7), Point::new(12, 22));
        // The placed lights themselves end up where they were put.
        for (id, target) in placements {
            assert_eq!(locate(&lights, &placements, id), target);
        }
    }

    /// The example unfolds into
    ///
    /// ```text
    /// 4--9--2
    /// |  |  |
    /// 1--6--5
    /// |  |  |
    /// 3--8--7
    /// ```
    ///
    /// so 6 has four connections, the edge lights three, and the corners two.
    #[test]
    fn connections_go_both_ways() {
        let lights = parse(EXAMPLE);
        let neighbours = |id: u32| {
            let light = lights.iter().find(|l| l.id == id).unwrap();
            let mut ids: Vec<u32> = light.connections.iter().map(|&i| lights[i].id).collect();
            ids.sort_unstable();
            ids
        };
        assert_eq!(neighbours(6), [1, 5, 8, 9]);
        assert_eq!(neighbours(9), [2, 4, 6]);
        assert_eq!(neighbours(4), [1, 9]);
        assert_eq!(neighbours(2), [5, 9]);
    }
}
